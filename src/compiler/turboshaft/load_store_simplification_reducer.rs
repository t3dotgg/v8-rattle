// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/load-store-simplification-reducer.h

use crate::include::v8_internal::HEAP_OBJECT_TAG;
use crate::lib::optional::optional;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerBlockInstrumentationReducer, AssemblerData, AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer,
    AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer, AssemblerMaglevAssertTypesReducer,
    AssemblerOpInterface, Construct, Destroy, EmitProjectionReducer,
    EmitProjectionReducerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
    GraphEmitterBlockInstrumentationReducer, GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer,
    GraphEmitterLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
    GraphEmitterMaglevAssertTypesReducer, OutputGraph, ReducerBase,
};
use crate::src::compiler::turboshaft::duplication_optimization_reducer::{
    DuplicationOptimizationReducerDeadCodeEliminationReducer, DuplicationOptimizationReducerMaglevAssertTypesReducer,
};
use crate::src::compiler::turboshaft::index::{
    Any, ConstOrVWord32, ConstOrVWord64, OpIndex, OptionalOpIndex, OptionalV, V, WordWithBits,
};
use crate::src::compiler::turboshaft::instruction_selection_normalization_reducer::InstructionSelectionNormalizationReducer;
use crate::src::compiler::turboshaft::operation_matcher::OperationMatcher;
use crate::src::compiler::turboshaft::operations::{
    AtomicWord32PairOp, AtomicWord32PairOpKind, ConstantOp, ConstantOpKind, LoadOp, LoadOpKind, OPERATION_T_OPCODE,
    Operation, OperationT,
};
use crate::src::compiler::turboshaft::representations::{MemoryRepresentation, RegisterRepresentation};
use crate::src::compiler::turboshaft::uniform_reducer_adapter::{
    UniformReducerAdapter, UniformReducerAdapterLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
};
use crate::src::compiler::turboshaft::value_numbering_reducer::{
    ValueNumberingReducerBlockInstrumentationReducer, ValueNumberingReducerDeadCodeEliminationReducer,
    ValueNumberingReducerMaglevAssertTypesReducer,
};
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::objects::heap_object::HeapObject;
use crate::src::sandbox::trusted_pointer_tag::TrustedPointerTag;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadStoreSimplificationConfiguration {
    pub _empty: u8,
}

impl LoadStoreSimplificationConfiguration {
    /// We don't want to encode INT32_MIN in the offset because instruction
    /// selection might not be able to put this into an immediate operand.
    pub const MIN_OFFSET: i32 = i32::MIN + 1;

    pub const MAX_OFFSET: i32 = i32::MAX;

    /// Turboshaft's loads and stores follow the pattern of
    /// *(base + index * element_size_log2 + displacement), but architectures
    /// typically support only a limited `element_size_log2`.
    pub const MAX_ELEMENT_SIZE_LOG2: i32 = 3;
}

/// This reducer simplifies Turboshaft's "complex" loads and stores into
/// simplified ones that are supported on the given target architecture.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadStoreSimplificationReducer<Next> {
    pub base: Next,
    pub matcher: OperationMatcher,
}

impl<Next: Copy> LoadStoreSimplificationReducer<Next> {
    #[inline]
    pub unsafe fn construct<T: Copy, U: Copy, V: Copy>(this: *mut Self)
    where
        Next: Construct<V, (), (), (), (), ()>,
        T: OutputGraph,
    {
        <Next as Construct<V, (), (), (), (), ()>>::construct(this as *mut Next);
        (*this).matcher = OperationMatcher::new(<T as OutputGraph>::output_graph(Self::asm::<T>(this)));
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        Next: Destroy,
    {
        <Next as Destroy>::destroy(this as *mut Next);
    }

    #[inline]
    pub unsafe fn asm<T: Copy>(this: *mut Self) -> *mut T {
        (this as *mut u8).sub(size_of::<AssemblerData>()) as *mut T
    }

    #[inline]
    pub unsafe fn can_encode_offset(this: *const Self, offset: i32, tagged_base: bool) -> bool {
        // If the base is tagged we also need to subtract the HEAP_OBJECT_TAG
        // eventually.
        let min = LoadStoreSimplificationConfiguration::MIN_OFFSET + if tagged_base { HEAP_OBJECT_TAG } else { 0 };
        min <= offset && offset <= LoadStoreSimplificationConfiguration::MAX_OFFSET
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy> Construct<T, U, V, (), (), ()> for LoadStoreSimplificationReducer<Next>
where
    Next: Construct<V, (), (), (), (), ()>,
    T: OutputGraph,
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { LoadStoreSimplificationReducer::<Next>::construct::<T, U, V>(this) }
}

impl<Next: Copy> Destroy for LoadStoreSimplificationReducer<Next>
where
    Next: Destroy,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { LoadStoreSimplificationReducer::<Next>::destroy(this) }
}

impl LoadStoreSimplificationReducer<DuplicationOptimizationReducerDeadCodeEliminationReducer> {
    #[inline]
    pub unsafe fn reduce_load(
        this: *mut Self,
        mut base: OpIndex,
        mut index: OptionalOpIndex,
        mut kind: LoadOpKind,
        loaded_rep: MemoryRepresentation,
        result_rep: RegisterRepresentation,
        mut offset: i32,
        mut element_size_log2: u8,
    ) -> OpIndex {
        Self::simplify_load_store(
            this,
            &raw mut base,
            &raw mut index,
            &raw mut kind,
            &raw mut offset,
            &raw mut element_size_log2,
            !kind.tagged_base_bit(),
        );
        UniformReducerAdapter::<ValueNumberingReducerDeadCodeEliminationReducer>::reduce_load::<
            EmitProjectionReducer<ValueNumberingReducerDeadCodeEliminationReducer>,
            AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer,
            GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer,
            ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>,
            0,
            ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>,
            { OperationT::<LoadOp>::OPCODE as u8 },
            (),
            (),
            (),
            { OperationT::<LoadOp>::OPCODE as u8 },
        >(
            this as *mut UniformReducerAdapter<ValueNumberingReducerDeadCodeEliminationReducer>,
            base,
            index,
            kind,
            loaded_rep,
            result_rep,
            offset,
            element_size_log2,
        )
    }

    #[inline]
    pub unsafe fn reduce_store(
        this: *mut Self,
        mut base: OpIndex,
        mut index: OptionalOpIndex,
        value: OpIndex,
        mut kind: LoadOpKind,
        stored_rep: MemoryRepresentation,
        write_barrier: WriteBarrierKind,
        memory_order: optional<u8>,
        mut offset: i32,
        mut element_size_log2: u8,
        maybe_initializing_or_transitioning: bool,
        maybe_trusted_pointer_tag: TrustedPointerTag,
    ) -> OpIndex {
        Self::simplify_load_store(
            this,
            &raw mut base,
            &raw mut index,
            &raw mut kind,
            &raw mut offset,
            &raw mut element_size_log2,
            matches!(write_barrier, WriteBarrierKind::NoWriteBarrier) && !kind.tagged_base_bit(),
        );
        if !matches!(write_barrier, WriteBarrierKind::NoWriteBarrier)
            && !index.has_value()
            && Operation::is::<{ OPERATION_T_OPCODE as u8 }>(
                AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer::get(
                    Self::asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(this),
                    base,
                ),
            )
        {
            let const_base =
                Operation::cast_const::<ConstantOp>(AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer::get(
                    Self::asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(this),
                    base,
                ));
            if ConstantOp::is_integral(const_base) || matches!((*const_base).kind, ConstantOpKind::Smi) {
                // It never makes sense to have a WriteBarrier for a store to a raw
                // address. We should thus be in unreachable code.
                // The instruction selector / register allocator don't handle this very
                // well, so it's easier to emit an Unreachable rather than emitting a
                // weird store that will never be executed.
                AssemblerOpInterface::<ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>>::unreachable(&raw mut (*Self::asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>>);
                return OpIndex::invalid();
            }
        }
        UniformReducerAdapter::<ValueNumberingReducerDeadCodeEliminationReducer>::reduce_store::<
            EmitProjectionReducer<ValueNumberingReducerDeadCodeEliminationReducer>,
            AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer,
            GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer,
            ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>,
            ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>,
            (),
            (),
            (),
        >(
            this as *mut UniformReducerAdapter<ValueNumberingReducerDeadCodeEliminationReducer>,
            base,
            index,
            value,
            kind,
            stored_rep,
            write_barrier,
            memory_order,
            offset,
            element_size_log2,
            maybe_initializing_or_transitioning,
            maybe_trusted_pointer_tag,
        )
    }

    #[inline]
    pub unsafe fn reduce_atomic_word32_pair(
        this: *mut Self,
        base: V<WordWithBits<64>>,
        mut index: OptionalV<WordWithBits<64>>,
        value_low: OptionalV<WordWithBits<32>>,
        value_high: OptionalV<WordWithBits<32>>,
        expected_low: OptionalV<WordWithBits<32>>,
        expected_high: OptionalV<WordWithBits<32>>,
        kind: AtomicWord32PairOpKind,
        mut offset: i32,
    ) -> OpIndex {
        if matches!(kind, AtomicWord32PairOpKind::Store | AtomicWord32PairOpKind::Load) {
            if !index.base.base.valid() {
                index = OptionalV::<WordWithBits<64>>::from_v(AssemblerOpInterface::<
                    ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>,
                >::int_ptr_constant_dead_code_elimination_reducer(
                    &raw mut (*Self::asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(this))
                        .base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>,
                        >,
                    offset as isize,
                ));
                offset = 0;
            } else if offset != 0 {
                index = OptionalV::<WordWithBits<64>>::from_v(AssemblerOpInterface::<
                    ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>,
                >::word_ptr_add_dead_code_elimination_reducer(
                    &raw mut (*Self::asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(this))
                        .base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>,
                        >,
                    ConstOrVWord64::from_v(index.value()),
                    ConstOrVWord64::new(offset as usize),
                ));
                offset = 0;
            }
        }
        UniformReducerAdapter::<ValueNumberingReducerDeadCodeEliminationReducer>::reduce_atomic_word32_pair::<
            V<WordWithBits<64>>,
            OptionalV<WordWithBits<64>>,
            OptionalV<WordWithBits<32>>,
            EmitProjectionReducer<ValueNumberingReducerDeadCodeEliminationReducer>,
            AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer,
            GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer,
            ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>,
            ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>,
            (),
            (),
            (),
            { OperationT::<AtomicWord32PairOp>::OPCODE as u8 },
            { OperationT::<AtomicWord32PairOp>::OPCODE as u8 },
        >(
            this as *mut UniformReducerAdapter<ValueNumberingReducerDeadCodeEliminationReducer>,
            base,
            index,
            value_low,
            value_high,
            expected_low,
            expected_high,
            kind,
            offset,
        )
    }

    #[inline]
    pub unsafe fn simplify_load_store(
        this: *mut Self,
        base: *mut OpIndex,
        index: *mut OptionalOpIndex,
        kind: *mut LoadOpKind,
        offset: *mut i32,
        element_size_log2: *mut u8,
        allow_base_index_hoisting: bool,
    ) {
        if *element_size_log2 as i32 > LoadStoreSimplificationConfiguration::MAX_ELEMENT_SIZE_LOG2 {
            *index = OptionalOpIndex::from_op_index(AssemblerOpInterface::<ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>>::word_ptr_shift_left_assembler(&raw mut (*Self::asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>>, ConstOrVWord64::from_op_index((*index).value()), ConstOrVWord32::new(*element_size_log2 as u32)).base);
            *element_size_log2 = 0;
        }
        if !Self::can_encode_offset(this, *offset, (*kind).tagged_base_bit()) {
            let mut displacement = *offset as isize;
            if (*kind).tagged_base_bit() {
                (*kind).set_tagged_base(false);
                displacement = displacement.wrapping_sub(HEAP_OBJECT_TAG as isize);
                *base = AssemblerOpInterface::<
                    ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>,
                >::bitcast_heap_object_to_word_ptr(
                    &raw mut (*Self::asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(this))
                        .base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>,
                        >,
                    V::<HeapObject>::from_op_index(*base),
                )
                .base;
            }
            *offset = 0;
            // If an index is present, the element_size_log2 is changed to zero.
            // So any load follows the form *(base + offset). To simplify
            // instruction selection, both static and dynamic offsets are stored in
            // the index input.
            // As tagged loads result in modifying the offset by -1, those loads are
            // converted into raw loads (above).
            if !(*index).has_value() || (*this).matcher.match_integral_zero(V::<Any>::from_op_index((*index).value())) {
                *index =
                    OptionalOpIndex::from_op_index(
                        AssemblerOpInterface::<
                            ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>,
                        >::int_ptr_constant_dead_code_elimination_reducer(
                            &raw mut (*Self::asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(this))
                                .base_reducer_stack
                                as *mut AssemblerOpInterface<
                                    ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>,
                                >,
                            displacement,
                        )
                        .base,
                    );
                *element_size_log2 = 0;
            } else {
                if *element_size_log2 != 0 {
                    *index = OptionalOpIndex::from_op_index(
                        AssemblerOpInterface::<
                            ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>,
                        >::word_ptr_shift_left_assembler(
                            &raw mut (*Self::asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(this))
                                .base_reducer_stack
                                as *mut AssemblerOpInterface<
                                    ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>,
                                >,
                            ConstOrVWord64::from_op_index((*index).value()),
                            ConstOrVWord32::new(*element_size_log2 as u32),
                        )
                        .base,
                    );
                    *element_size_log2 = 0;
                }
                if displacement != 0 {
                    *index = OptionalOpIndex::from_op_index(
                        AssemblerOpInterface::<
                            ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>,
                        >::word_ptr_add_dead_code_elimination_reducer(
                            &raw mut (*Self::asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(this))
                                .base_reducer_stack
                                as *mut AssemblerOpInterface<
                                    ReducerBase<GraphEmitterDeadCodeEliminationReducerStackCheckLoweringReducer>,
                                >,
                            ConstOrVWord64::from_op_index((*index).value()),
                            ConstOrVWord64::new(displacement as usize),
                        )
                        .base,
                    );
                }
            }
        }
    }
}

impl LoadStoreSimplificationReducer<DuplicationOptimizationReducerMaglevAssertTypesReducer> {
    #[inline]
    pub unsafe fn reduce_load(
        this: *mut Self,
        mut base: OpIndex,
        mut index: OptionalOpIndex,
        mut kind: LoadOpKind,
        loaded_rep: MemoryRepresentation,
        result_rep: RegisterRepresentation,
        mut offset: i32,
        mut element_size_log2: u8,
    ) -> OpIndex {
        Self::simplify_load_store(
            this,
            &raw mut base,
            &raw mut index,
            &raw mut kind,
            &raw mut offset,
            &raw mut element_size_log2,
            !kind.tagged_base_bit(),
        );
        UniformReducerAdapter::<ValueNumberingReducerMaglevAssertTypesReducer>::reduce_load::<
            EmitProjectionReducer<ValueNumberingReducerMaglevAssertTypesReducer>,
            AssemblerMaglevAssertTypesReducer,
            GraphEmitterMaglevAssertTypesReducer,
            ReducerBase<GraphEmitterMaglevAssertTypesReducer>,
            0,
            ReducerBase<GraphEmitterMaglevAssertTypesReducer>,
            { OperationT::<LoadOp>::OPCODE as u8 },
            (),
            (),
            (),
            { OperationT::<LoadOp>::OPCODE as u8 },
        >(
            this as *mut UniformReducerAdapter<ValueNumberingReducerMaglevAssertTypesReducer>,
            base,
            index,
            kind,
            loaded_rep,
            result_rep,
            offset,
            element_size_log2,
        )
    }

    #[inline]
    pub unsafe fn reduce_store(
        this: *mut Self,
        mut base: OpIndex,
        mut index: OptionalOpIndex,
        value: OpIndex,
        mut kind: LoadOpKind,
        stored_rep: MemoryRepresentation,
        write_barrier: WriteBarrierKind,
        memory_order: optional<u8>,
        mut offset: i32,
        mut element_size_log2: u8,
        maybe_initializing_or_transitioning: bool,
        maybe_trusted_pointer_tag: TrustedPointerTag,
    ) -> OpIndex {
        Self::simplify_load_store(
            this,
            &raw mut base,
            &raw mut index,
            &raw mut kind,
            &raw mut offset,
            &raw mut element_size_log2,
            matches!(write_barrier, WriteBarrierKind::NoWriteBarrier) && !kind.tagged_base_bit(),
        );
        if !matches!(write_barrier, WriteBarrierKind::NoWriteBarrier)
            && !index.has_value()
            && Operation::is::<{ OPERATION_T_OPCODE as u8 }>(AssemblerMaglevAssertTypesReducer::get(
                Self::asm::<AssemblerMaglevAssertTypesReducer>(this),
                base,
            ))
        {
            let const_base = Operation::cast_const::<ConstantOp>(AssemblerMaglevAssertTypesReducer::get(
                Self::asm::<AssemblerMaglevAssertTypesReducer>(this),
                base,
            ));
            if ConstantOp::is_integral(const_base) || matches!((*const_base).kind, ConstantOpKind::Smi) {
                // It never makes sense to have a WriteBarrier for a store to a raw
                // address. We should thus be in unreachable code.
                // The instruction selector / register allocator don't handle this very
                // well, so it's easier to emit an Unreachable rather than emitting a
                // weird store that will never be executed.
                AssemblerOpInterface::<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>::unreachable(
                    &raw mut (*Self::asm::<AssemblerMaglevAssertTypesReducer>(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>,
                );
                return OpIndex::invalid();
            }
        }
        UniformReducerAdapter::<ValueNumberingReducerMaglevAssertTypesReducer>::reduce_store::<
            EmitProjectionReducer<ValueNumberingReducerMaglevAssertTypesReducer>,
            AssemblerMaglevAssertTypesReducer,
            GraphEmitterMaglevAssertTypesReducer,
            ReducerBase<GraphEmitterMaglevAssertTypesReducer>,
            ReducerBase<GraphEmitterMaglevAssertTypesReducer>,
            (),
            (),
            (),
        >(
            this as *mut UniformReducerAdapter<ValueNumberingReducerMaglevAssertTypesReducer>,
            base,
            index,
            value,
            kind,
            stored_rep,
            write_barrier,
            memory_order,
            offset,
            element_size_log2,
            maybe_initializing_or_transitioning,
            maybe_trusted_pointer_tag,
        )
    }

    #[inline]
    pub unsafe fn reduce_atomic_word32_pair(
        this: *mut Self,
        base: V<WordWithBits<64>>,
        mut index: OptionalV<WordWithBits<64>>,
        value_low: OptionalV<WordWithBits<32>>,
        value_high: OptionalV<WordWithBits<32>>,
        expected_low: OptionalV<WordWithBits<32>>,
        expected_high: OptionalV<WordWithBits<32>>,
        kind: AtomicWord32PairOpKind,
        mut offset: i32,
    ) -> OpIndex {
        if matches!(kind, AtomicWord32PairOpKind::Store | AtomicWord32PairOpKind::Load) {
            if !index.base.base.valid() {
                index = OptionalV::<WordWithBits<64>>::from_v(AssemblerOpInterface::<
                    ReducerBase<GraphEmitterMaglevAssertTypesReducer>,
                >::int_ptr_constant(
                    &raw mut (*Self::asm::<AssemblerMaglevAssertTypesReducer>(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>,
                    offset as isize,
                ));
                offset = 0;
            } else if offset != 0 {
                index = OptionalV::<WordWithBits<64>>::from_v(AssemblerOpInterface::<
                    ReducerBase<GraphEmitterMaglevAssertTypesReducer>,
                >::word_ptr_add_maglev_assert_types_reducer(
                    &raw mut (*Self::asm::<AssemblerMaglevAssertTypesReducer>(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>,
                    ConstOrVWord64::from_v(index.value()),
                    ConstOrVWord64::new(offset as usize),
                ));
                offset = 0;
            }
        }
        UniformReducerAdapter::<ValueNumberingReducerMaglevAssertTypesReducer>::reduce_atomic_word32_pair::<
            V<WordWithBits<64>>,
            OptionalV<WordWithBits<64>>,
            OptionalV<WordWithBits<32>>,
            EmitProjectionReducer<ValueNumberingReducerMaglevAssertTypesReducer>,
            AssemblerMaglevAssertTypesReducer,
            GraphEmitterMaglevAssertTypesReducer,
            ReducerBase<GraphEmitterMaglevAssertTypesReducer>,
            ReducerBase<GraphEmitterMaglevAssertTypesReducer>,
            (),
            (),
            (),
            { OperationT::<AtomicWord32PairOp>::OPCODE as u8 },
            { OperationT::<AtomicWord32PairOp>::OPCODE as u8 },
        >(
            this as *mut UniformReducerAdapter<ValueNumberingReducerMaglevAssertTypesReducer>,
            base,
            index,
            value_low,
            value_high,
            expected_low,
            expected_high,
            kind,
            offset,
        )
    }

    #[inline]
    pub unsafe fn simplify_load_store(
        this: *mut Self,
        base: *mut OpIndex,
        index: *mut OptionalOpIndex,
        kind: *mut LoadOpKind,
        offset: *mut i32,
        element_size_log2: *mut u8,
        allow_base_index_hoisting: bool,
    ) {
        if *element_size_log2 as i32 > LoadStoreSimplificationConfiguration::MAX_ELEMENT_SIZE_LOG2 {
            *index = OptionalOpIndex::from_op_index(
                AssemblerOpInterface::<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>::word_ptr_shift_left(
                    &raw mut (*Self::asm::<AssemblerMaglevAssertTypesReducer>(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>,
                    ConstOrVWord64::from_op_index((*index).value()),
                    ConstOrVWord32::new(*element_size_log2 as u32),
                )
                .base,
            );
            *element_size_log2 = 0;
        }
        if !Self::can_encode_offset(this, *offset, (*kind).tagged_base_bit()) {
            let mut displacement = *offset as isize;
            if (*kind).tagged_base_bit() {
                (*kind).set_tagged_base(false);
                displacement = displacement.wrapping_sub(HEAP_OBJECT_TAG as isize);
                *base = AssemblerOpInterface::<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>::bitcast_heap_object_to_word_ptr(&raw mut (*Self::asm::<AssemblerMaglevAssertTypesReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>, V::<HeapObject>::from_op_index(*base)).base;
            }
            *offset = 0;
            // If an index is present, the element_size_log2 is changed to zero.
            // So any load follows the form *(base + offset). To simplify
            // instruction selection, both static and dynamic offsets are stored in
            // the index input.
            // As tagged loads result in modifying the offset by -1, those loads are
            // converted into raw loads (above).
            if !(*index).has_value() || (*this).matcher.match_integral_zero(V::<Any>::from_op_index((*index).value())) {
                *index = OptionalOpIndex::from_op_index(
                    AssemblerOpInterface::<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>::int_ptr_constant(
                        &raw mut (*Self::asm::<AssemblerMaglevAssertTypesReducer>(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>,
                        displacement,
                    )
                    .base,
                );
                *element_size_log2 = 0;
            } else {
                if *element_size_log2 != 0 {
                    *index = OptionalOpIndex::from_op_index(
                        AssemblerOpInterface::<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>::word_ptr_shift_left(
                            &raw mut (*Self::asm::<AssemblerMaglevAssertTypesReducer>(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>,
                            ConstOrVWord64::from_op_index((*index).value()),
                            ConstOrVWord32::new(*element_size_log2 as u32),
                        )
                        .base,
                    );
                    *element_size_log2 = 0;
                }
                if displacement != 0 {
                    *index = OptionalOpIndex::from_op_index(AssemblerOpInterface::<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>::word_ptr_add_maglev_assert_types_reducer(&raw mut (*Self::asm::<AssemblerMaglevAssertTypesReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMaglevAssertTypesReducer>>, ConstOrVWord64::from_op_index((*index).value()), ConstOrVWord64::new(displacement as usize)).base);
                }
            }
        }
    }
}

impl LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>> {
    #[inline]
    pub unsafe fn reduce_load(
        this: *mut Self,
        mut base: OpIndex,
        mut index: OptionalOpIndex,
        mut kind: LoadOpKind,
        loaded_rep: MemoryRepresentation,
        result_rep: RegisterRepresentation,
        mut offset: i32,
        mut element_size_log2: u8,
    ) -> OpIndex {
        Self::simplify_load_store(
            this,
            &raw mut base,
            &raw mut index,
            &raw mut kind,
            &raw mut offset,
            &raw mut element_size_log2,
            !kind.tagged_base_bit(),
        );
        UniformReducerAdapter::<ValueNumberingReducerBlockInstrumentationReducer>::reduce_load::<
            EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>,
            AssemblerBlockInstrumentationReducer,
            GraphEmitterBlockInstrumentationReducer,
            ReducerBase<GraphEmitterBlockInstrumentationReducer>,
            0,
            ReducerBase<GraphEmitterBlockInstrumentationReducer>,
            { OperationT::<LoadOp>::OPCODE as u8 },
            (),
            (),
            (),
            { OperationT::<LoadOp>::OPCODE as u8 },
        >(
            this as *mut UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>,
            base,
            index,
            kind,
            loaded_rep,
            result_rep,
            offset,
            element_size_log2,
        )
    }

    #[inline]
    pub unsafe fn reduce_store(
        this: *mut Self,
        mut base: OpIndex,
        mut index: OptionalOpIndex,
        value: OpIndex,
        mut kind: LoadOpKind,
        stored_rep: MemoryRepresentation,
        write_barrier: WriteBarrierKind,
        memory_order: optional<u8>,
        mut offset: i32,
        mut element_size_log2: u8,
        maybe_initializing_or_transitioning: bool,
        maybe_trusted_pointer_tag: TrustedPointerTag,
    ) -> OpIndex {
        Self::simplify_load_store(
            this,
            &raw mut base,
            &raw mut index,
            &raw mut kind,
            &raw mut offset,
            &raw mut element_size_log2,
            matches!(write_barrier, WriteBarrierKind::NoWriteBarrier) && !kind.tagged_base_bit(),
        );
        if !matches!(write_barrier, WriteBarrierKind::NoWriteBarrier)
            && !index.has_value()
            && Operation::is::<{ OPERATION_T_OPCODE as u8 }>(AssemblerBlockInstrumentationReducer::get(
                Self::asm::<AssemblerBlockInstrumentationReducer>(this),
                base,
            ))
        {
            let const_base = Operation::cast_const::<ConstantOp>(AssemblerBlockInstrumentationReducer::get(
                Self::asm::<AssemblerBlockInstrumentationReducer>(this),
                base,
            ));
            if ConstantOp::is_integral(const_base) || matches!((*const_base).kind, ConstantOpKind::Smi) {
                // It never makes sense to have a WriteBarrier for a store to a raw
                // address. We should thus be in unreachable code.
                // The instruction selector / register allocator don't handle this very
                // well, so it's easier to emit an Unreachable rather than emitting a
                // weird store that will never be executed.
                AssemblerOpInterface::<ReducerBase<GraphEmitterBlockInstrumentationReducer>>::unreachable(
                    &raw mut (*Self::asm::<AssemblerBlockInstrumentationReducer>(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBlockInstrumentationReducer>>,
                );
                return OpIndex::invalid();
            }
        }
        UniformReducerAdapter::<ValueNumberingReducerBlockInstrumentationReducer>::reduce_store::<
            EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>,
            AssemblerBlockInstrumentationReducer,
            GraphEmitterBlockInstrumentationReducer,
            ReducerBase<GraphEmitterBlockInstrumentationReducer>,
            ReducerBase<GraphEmitterBlockInstrumentationReducer>,
            (),
            (),
            (),
        >(
            this as *mut UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>,
            base,
            index,
            value,
            kind,
            stored_rep,
            write_barrier,
            memory_order,
            offset,
            element_size_log2,
            maybe_initializing_or_transitioning,
            maybe_trusted_pointer_tag,
        )
    }

    #[inline]
    pub unsafe fn reduce_atomic_word32_pair(
        this: *mut Self,
        base: V<WordWithBits<64>>,
        mut index: OptionalV<WordWithBits<64>>,
        value_low: OptionalV<WordWithBits<32>>,
        value_high: OptionalV<WordWithBits<32>>,
        expected_low: OptionalV<WordWithBits<32>>,
        expected_high: OptionalV<WordWithBits<32>>,
        kind: AtomicWord32PairOpKind,
        mut offset: i32,
    ) -> OpIndex {
        if matches!(kind, AtomicWord32PairOpKind::Store | AtomicWord32PairOpKind::Load) {
            if !index.base.base.valid() {
                index = OptionalV::<WordWithBits<64>>::from_v(AssemblerOpInterface::<
                    ReducerBase<GraphEmitterBlockInstrumentationReducer>,
                >::int_ptr_constant(
                    &raw mut (*Self::asm::<AssemblerBlockInstrumentationReducer>(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBlockInstrumentationReducer>>,
                    offset as isize,
                ));
                offset = 0;
            } else if offset != 0 {
                index = OptionalV::<WordWithBits<64>>::from_v(AssemblerOpInterface::<
                    ReducerBase<GraphEmitterBlockInstrumentationReducer>,
                >::word_ptr_add(
                    &raw mut (*Self::asm::<AssemblerBlockInstrumentationReducer>(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBlockInstrumentationReducer>>,
                    ConstOrVWord64::from_v(index.value()),
                    ConstOrVWord64::new(offset as usize),
                ));
                offset = 0;
            }
        }
        UniformReducerAdapter::<ValueNumberingReducerBlockInstrumentationReducer>::reduce_atomic_word32_pair::<
            V<WordWithBits<64>>,
            OptionalV<WordWithBits<64>>,
            OptionalV<WordWithBits<32>>,
            EmitProjectionReducer<ValueNumberingReducerBlockInstrumentationReducer>,
            AssemblerBlockInstrumentationReducer,
            GraphEmitterBlockInstrumentationReducer,
            ReducerBase<GraphEmitterBlockInstrumentationReducer>,
            ReducerBase<GraphEmitterBlockInstrumentationReducer>,
            (),
            (),
            (),
            { OperationT::<AtomicWord32PairOp>::OPCODE as u8 },
            { OperationT::<AtomicWord32PairOp>::OPCODE as u8 },
        >(
            this as *mut UniformReducerAdapter<ValueNumberingReducerBlockInstrumentationReducer>,
            base,
            index,
            value_low,
            value_high,
            expected_low,
            expected_high,
            kind,
            offset,
        )
    }

    #[inline]
    pub unsafe fn simplify_load_store(
        this: *mut Self,
        base: *mut OpIndex,
        index: *mut OptionalOpIndex,
        kind: *mut LoadOpKind,
        offset: *mut i32,
        element_size_log2: *mut u8,
        allow_base_index_hoisting: bool,
    ) {
        if *element_size_log2 as i32 > LoadStoreSimplificationConfiguration::MAX_ELEMENT_SIZE_LOG2 {
            *index = OptionalOpIndex::from_op_index(
                AssemblerOpInterface::<ReducerBase<GraphEmitterBlockInstrumentationReducer>>::word_ptr_shift_left(
                    &raw mut (*Self::asm::<AssemblerBlockInstrumentationReducer>(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBlockInstrumentationReducer>>,
                    ConstOrVWord64::from_op_index((*index).value()),
                    ConstOrVWord32::new(*element_size_log2 as u32),
                )
                .base,
            );
            *element_size_log2 = 0;
        }
        if !Self::can_encode_offset(this, *offset, (*kind).tagged_base_bit()) {
            let mut displacement = *offset as isize;
            if (*kind).tagged_base_bit() {
                (*kind).set_tagged_base(false);
                displacement = displacement.wrapping_sub(HEAP_OBJECT_TAG as isize);
                *base = AssemblerOpInterface::<ReducerBase<GraphEmitterBlockInstrumentationReducer>>::bitcast_heap_object_to_word_ptr(&raw mut (*Self::asm::<AssemblerBlockInstrumentationReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBlockInstrumentationReducer>>, V::<HeapObject>::from_op_index(*base)).base;
            }
            *offset = 0;
            // If an index is present, the element_size_log2 is changed to zero.
            // So any load follows the form *(base + offset). To simplify
            // instruction selection, both static and dynamic offsets are stored in
            // the index input.
            // As tagged loads result in modifying the offset by -1, those loads are
            // converted into raw loads (above).
            if !(*index).has_value() || (*this).matcher.match_integral_zero(V::<Any>::from_op_index((*index).value())) {
                *index = OptionalOpIndex::from_op_index(
                    AssemblerOpInterface::<ReducerBase<GraphEmitterBlockInstrumentationReducer>>::int_ptr_constant(
                        &raw mut (*Self::asm::<AssemblerBlockInstrumentationReducer>(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBlockInstrumentationReducer>>,
                        displacement,
                    )
                    .base,
                );
                *element_size_log2 = 0;
            } else {
                if *element_size_log2 != 0 {
                    *index = OptionalOpIndex::from_op_index(AssemblerOpInterface::<ReducerBase<GraphEmitterBlockInstrumentationReducer>>::word_ptr_shift_left(&raw mut (*Self::asm::<AssemblerBlockInstrumentationReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBlockInstrumentationReducer>>, ConstOrVWord64::from_op_index((*index).value()), ConstOrVWord32::new(*element_size_log2 as u32)).base);
                    *element_size_log2 = 0;
                }
                if displacement != 0 {
                    *index = OptionalOpIndex::from_op_index(
                        AssemblerOpInterface::<ReducerBase<GraphEmitterBlockInstrumentationReducer>>::word_ptr_add(
                            &raw mut (*Self::asm::<AssemblerBlockInstrumentationReducer>(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBlockInstrumentationReducer>>,
                            ConstOrVWord64::from_op_index((*index).value()),
                            ConstOrVWord64::new(displacement as usize),
                        )
                        .base,
                    );
                }
            }
        }
    }
}

impl
    LoadStoreSimplificationReducer<
        InstructionSelectionNormalizationReducer<
            EmitProjectionReducerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
        >,
    >
{
    #[inline]
    pub unsafe fn reduce_load(
        this: *mut Self,
        mut base: OpIndex,
        mut index: OptionalOpIndex,
        mut kind: LoadOpKind,
        loaded_rep: MemoryRepresentation,
        result_rep: RegisterRepresentation,
        mut offset: i32,
        mut element_size_log2: u8,
    ) -> OpIndex {
        Self::simplify_load_store(
            this,
            &raw mut base,
            &raw mut index,
            &raw mut kind,
            &raw mut offset,
            &raw mut element_size_log2,
            !kind.tagged_base_bit(),
        );
        UniformReducerAdapterLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer::reduce_load::<
            EmitProjectionReducerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
            (),
            (),
            (),
            { OperationT::<LoadOp>::OPCODE as u8 },
            (),
            { OperationT::<LoadOp>::OPCODE as u8 },
            (),
            (),
            (),
            { OperationT::<LoadOp>::OPCODE as u8 },
        >(
            this as *mut UniformReducerAdapterLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
            base,
            index,
            kind,
            loaded_rep,
            result_rep,
            offset,
            element_size_log2,
        )
    }

    #[inline]
    pub unsafe fn reduce_store(
        this: *mut Self,
        mut base: OpIndex,
        mut index: OptionalOpIndex,
        value: OpIndex,
        mut kind: LoadOpKind,
        stored_rep: MemoryRepresentation,
        write_barrier: WriteBarrierKind,
        memory_order: optional<u8>,
        mut offset: i32,
        mut element_size_log2: u8,
        maybe_initializing_or_transitioning: bool,
        maybe_trusted_pointer_tag: TrustedPointerTag,
    ) -> OpIndex {
        Self::simplify_load_store(
            this,
            &raw mut base,
            &raw mut index,
            &raw mut kind,
            &raw mut offset,
            &raw mut element_size_log2,
            matches!(write_barrier, WriteBarrierKind::NoWriteBarrier) && !kind.tagged_base_bit(),
        );
        if !matches!(write_barrier, WriteBarrierKind::NoWriteBarrier)
            && !index.has_value()
            && Operation::is::<{ OPERATION_T_OPCODE as u8 }>(
                AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer::get(
                    Self::asm::<AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>(this),
                    base,
                ),
            )
        {
            let const_base = Operation::cast_const::<ConstantOp>(
                AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer::get(
                    Self::asm::<AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>(this),
                    base,
                ),
            );
            if ConstantOp::is_integral(const_base) || matches!((*const_base).kind, ConstantOpKind::Smi) {
                // It never makes sense to have a WriteBarrier for a store to a raw
                // address. We should thus be in unreachable code.
                // The instruction selector / register allocator don't handle this very
                // well, so it's easier to emit an Unreachable rather than emitting a
                // weird store that will never be executed.
                AssemblerOpInterface::<
                    ReducerBase<GraphEmitterLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>,
                >::unreachable(
                    &raw mut (*Self::asm::<
                        AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
                    >(this))
                    .base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<
                                GraphEmitterLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
                            >,
                        >,
                );
                return OpIndex::invalid();
            }
        }
        UniformReducerAdapterLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer::reduce_store::<
            EmitProjectionReducerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            this as *mut UniformReducerAdapterLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
            base,
            index,
            value,
            kind,
            stored_rep,
            write_barrier,
            memory_order,
            offset,
            element_size_log2,
            maybe_initializing_or_transitioning,
            maybe_trusted_pointer_tag,
        )
    }

    #[inline]
    pub unsafe fn reduce_atomic_word32_pair(
        this: *mut Self,
        base: V<WordWithBits<64>>,
        mut index: OptionalV<WordWithBits<64>>,
        value_low: OptionalV<WordWithBits<32>>,
        value_high: OptionalV<WordWithBits<32>>,
        expected_low: OptionalV<WordWithBits<32>>,
        expected_high: OptionalV<WordWithBits<32>>,
        kind: AtomicWord32PairOpKind,
        mut offset: i32,
    ) -> OpIndex {
        if matches!(kind, AtomicWord32PairOpKind::Store | AtomicWord32PairOpKind::Load) {
            if !index.base.base.valid() {
                index = OptionalV::<WordWithBits<64>>::from_v(AssemblerOpInterface::<
                    ReducerBase<GraphEmitterLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>,
                >::int_ptr_constant(
                    &raw mut (*Self::asm::<
                        AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
                    >(this))
                    .base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<
                                GraphEmitterLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
                            >,
                        >,
                    offset as isize,
                ));
                offset = 0;
            } else if offset != 0 {
                index = OptionalV::<WordWithBits<64>>::from_v(AssemblerOpInterface::<
                    ReducerBase<GraphEmitterLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>,
                >::word_ptr_add(
                    &raw mut (*Self::asm::<
                        AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
                    >(this))
                    .base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<
                                GraphEmitterLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
                            >,
                        >,
                    ConstOrVWord64::from_v(index.value()),
                    ConstOrVWord64::new(offset as usize),
                ));
                offset = 0;
            }
        }
        UniformReducerAdapterLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer::reduce_atomic_word32_pair::<V<WordWithBits<64>>, OptionalV<WordWithBits<64>>, OptionalV<WordWithBits<32>>, EmitProjectionReducerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer, (), (), (), (), (), (), (), 0, 0>(this as *mut UniformReducerAdapterLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer, base, index, value_low, value_high, expected_low, expected_high, kind, offset)
    }

    #[inline]
    pub unsafe fn simplify_load_store(
        this: *mut Self,
        base: *mut OpIndex,
        index: *mut OptionalOpIndex,
        kind: *mut LoadOpKind,
        offset: *mut i32,
        element_size_log2: *mut u8,
        allow_base_index_hoisting: bool,
    ) {
        if *element_size_log2 as i32 > LoadStoreSimplificationConfiguration::MAX_ELEMENT_SIZE_LOG2 {
            *index = OptionalOpIndex::from_op_index(
                AssemblerOpInterface::<
                    ReducerBase<GraphEmitterLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>,
                >::word_ptr_shift_left(
                    &raw mut (*Self::asm::<
                        AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
                    >(this))
                    .base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<
                                GraphEmitterLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
                            >,
                        >,
                    ConstOrVWord64::from_op_index((*index).value()),
                    ConstOrVWord32::new(*element_size_log2 as u32),
                )
                .base,
            );
            *element_size_log2 = 0;
        }
        if !Self::can_encode_offset(this, *offset, (*kind).tagged_base_bit()) {
            let mut displacement = *offset as isize;
            if (*kind).tagged_base_bit() {
                (*kind).set_tagged_base(false);
                displacement = displacement.wrapping_sub(HEAP_OBJECT_TAG as isize);
                *base = AssemblerOpInterface::<
                    ReducerBase<GraphEmitterLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>,
                >::bitcast_heap_object_to_word_ptr(
                    &raw mut (*Self::asm::<
                        AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
                    >(this))
                    .base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<
                                GraphEmitterLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
                            >,
                        >,
                    V::<HeapObject>::from_op_index(*base),
                )
                .base;
            }
            *offset = 0;
            // If an index is present, the element_size_log2 is changed to zero.
            // So any load follows the form *(base + offset). To simplify
            // instruction selection, both static and dynamic offsets are stored in
            // the index input.
            // As tagged loads result in modifying the offset by -1, those loads are
            // converted into raw loads (above).
            if !(*index).has_value() || (*this).matcher.match_integral_zero(V::<Any>::from_op_index((*index).value())) {
                *index = OptionalOpIndex::from_op_index(
                    AssemblerOpInterface::<
                        ReducerBase<GraphEmitterLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>,
                    >::int_ptr_constant(
                        &raw mut (*Self::asm::<
                            AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
                        >(this))
                        .base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<
                                    GraphEmitterLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
                                >,
                            >,
                        displacement,
                    )
                    .base,
                );
                *element_size_log2 = 0;
            } else {
                if *element_size_log2 != 0 {
                    *index = OptionalOpIndex::from_op_index(AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>>::word_ptr_shift_left(&raw mut (*Self::asm::<AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>>, ConstOrVWord64::from_op_index((*index).value()), ConstOrVWord32::new(*element_size_log2 as u32)).base);
                    *element_size_log2 = 0;
                }
                if displacement != 0 {
                    *index = OptionalOpIndex::from_op_index(AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>>::word_ptr_add(&raw mut (*Self::asm::<AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>>, ConstOrVWord64::from_op_index((*index).value()), ConstOrVWord64::new(displacement as usize)).base);
                }
            }
        }
    }
}

pub trait ReduceLoad: Sized {
    unsafe fn reduce_load(
        this: *mut Self,
        base: OpIndex,
        index: OptionalOpIndex,
        kind: LoadOpKind,
        loaded_rep: MemoryRepresentation,
        result_rep: RegisterRepresentation,
        offset: i32,
        element_size_log2: u8,
    ) -> OpIndex;
}

impl ReduceLoad for LoadStoreSimplificationReducer<DuplicationOptimizationReducerDeadCodeEliminationReducer> {
    #[inline(always)]
    unsafe fn reduce_load(
        this: *mut Self,
        base: OpIndex,
        index: OptionalOpIndex,
        kind: LoadOpKind,
        loaded_rep: MemoryRepresentation,
        result_rep: RegisterRepresentation,
        offset: i32,
        element_size_log2: u8,
    ) -> OpIndex {
        LoadStoreSimplificationReducer::<DuplicationOptimizationReducerDeadCodeEliminationReducer>::reduce_load(
            this,
            base,
            index,
            kind,
            loaded_rep,
            result_rep,
            offset,
            element_size_log2,
        )
    }
}

impl ReduceLoad for LoadStoreSimplificationReducer<DuplicationOptimizationReducerMaglevAssertTypesReducer> {
    #[inline(always)]
    unsafe fn reduce_load(
        this: *mut Self,
        base: OpIndex,
        index: OptionalOpIndex,
        kind: LoadOpKind,
        loaded_rep: MemoryRepresentation,
        result_rep: RegisterRepresentation,
        offset: i32,
        element_size_log2: u8,
    ) -> OpIndex {
        LoadStoreSimplificationReducer::<DuplicationOptimizationReducerMaglevAssertTypesReducer>::reduce_load(
            this,
            base,
            index,
            kind,
            loaded_rep,
            result_rep,
            offset,
            element_size_log2,
        )
    }
}

pub trait ReduceStore: Sized {
    unsafe fn reduce_store(
        this: *mut Self,
        base: OpIndex,
        index: OptionalOpIndex,
        value: OpIndex,
        kind: LoadOpKind,
        stored_rep: MemoryRepresentation,
        write_barrier: WriteBarrierKind,
        memory_order: optional<u8>,
        offset: i32,
        element_size_log2: u8,
        maybe_initializing_or_transitioning: bool,
        maybe_trusted_pointer_tag: TrustedPointerTag,
    ) -> OpIndex;
}

impl ReduceStore for LoadStoreSimplificationReducer<DuplicationOptimizationReducerDeadCodeEliminationReducer> {
    #[inline(always)]
    unsafe fn reduce_store(
        this: *mut Self,
        base: OpIndex,
        index: OptionalOpIndex,
        value: OpIndex,
        kind: LoadOpKind,
        stored_rep: MemoryRepresentation,
        write_barrier: WriteBarrierKind,
        memory_order: optional<u8>,
        offset: i32,
        element_size_log2: u8,
        maybe_initializing_or_transitioning: bool,
        maybe_trusted_pointer_tag: TrustedPointerTag,
    ) -> OpIndex {
        LoadStoreSimplificationReducer::<DuplicationOptimizationReducerDeadCodeEliminationReducer>::reduce_store(
            this,
            base,
            index,
            value,
            kind,
            stored_rep,
            write_barrier,
            memory_order,
            offset,
            element_size_log2,
            maybe_initializing_or_transitioning,
            maybe_trusted_pointer_tag,
        )
    }
}

impl ReduceStore for LoadStoreSimplificationReducer<DuplicationOptimizationReducerMaglevAssertTypesReducer> {
    #[inline(always)]
    unsafe fn reduce_store(
        this: *mut Self,
        base: OpIndex,
        index: OptionalOpIndex,
        value: OpIndex,
        kind: LoadOpKind,
        stored_rep: MemoryRepresentation,
        write_barrier: WriteBarrierKind,
        memory_order: optional<u8>,
        offset: i32,
        element_size_log2: u8,
        maybe_initializing_or_transitioning: bool,
        maybe_trusted_pointer_tag: TrustedPointerTag,
    ) -> OpIndex {
        LoadStoreSimplificationReducer::<DuplicationOptimizationReducerMaglevAssertTypesReducer>::reduce_store(
            this,
            base,
            index,
            value,
            kind,
            stored_rep,
            write_barrier,
            memory_order,
            offset,
            element_size_log2,
            maybe_initializing_or_transitioning,
            maybe_trusted_pointer_tag,
        )
    }
}

pub trait ReduceAtomicWord32Pair: Sized {
    unsafe fn reduce_atomic_word32_pair(
        this: *mut Self,
        base: V<WordWithBits<64>>,
        index: OptionalV<WordWithBits<64>>,
        value_low: OptionalV<WordWithBits<32>>,
        value_high: OptionalV<WordWithBits<32>>,
        expected_low: OptionalV<WordWithBits<32>>,
        expected_high: OptionalV<WordWithBits<32>>,
        kind: AtomicWord32PairOpKind,
        offset: i32,
    ) -> OpIndex;
}

impl ReduceAtomicWord32Pair
    for LoadStoreSimplificationReducer<DuplicationOptimizationReducerDeadCodeEliminationReducer>
{
    #[inline(always)]
    unsafe fn reduce_atomic_word32_pair(
        this: *mut Self,
        base: V<WordWithBits<64>>,
        index: OptionalV<WordWithBits<64>>,
        value_low: OptionalV<WordWithBits<32>>,
        value_high: OptionalV<WordWithBits<32>>,
        expected_low: OptionalV<WordWithBits<32>>,
        expected_high: OptionalV<WordWithBits<32>>,
        kind: AtomicWord32PairOpKind,
        offset: i32,
    ) -> OpIndex {
        LoadStoreSimplificationReducer::<DuplicationOptimizationReducerDeadCodeEliminationReducer>::reduce_atomic_word32_pair(this, base, index, value_low, value_high, expected_low, expected_high, kind, offset)
    }
}

impl ReduceAtomicWord32Pair for LoadStoreSimplificationReducer<DuplicationOptimizationReducerMaglevAssertTypesReducer> {
    #[inline(always)]
    unsafe fn reduce_atomic_word32_pair(
        this: *mut Self,
        base: V<WordWithBits<64>>,
        index: OptionalV<WordWithBits<64>>,
        value_low: OptionalV<WordWithBits<32>>,
        value_high: OptionalV<WordWithBits<32>>,
        expected_low: OptionalV<WordWithBits<32>>,
        expected_high: OptionalV<WordWithBits<32>>,
        kind: AtomicWord32PairOpKind,
        offset: i32,
    ) -> OpIndex {
        LoadStoreSimplificationReducer::<DuplicationOptimizationReducerMaglevAssertTypesReducer>::reduce_atomic_word32_pair(this, base, index, value_low, value_high, expected_low, expected_high, kind, offset)
    }
}
