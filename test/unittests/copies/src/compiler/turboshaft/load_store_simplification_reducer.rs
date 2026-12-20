// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/load-store-simplification-reducer.h

use crate::include::v8_internal::HEAP_OBJECT_TAG;
use crate::lib::optional::optional;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerOpInterface, EmitProjectionReducerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
    EmitProjectionReducerLoadStoreSimplificationReducerEmitProjectionReducer,
    EmitProjectionReducerLoadStoreSimplificationReducerGraphVisitor,
    GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
    GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer,
    GraphEmitterLoadStoreSimplificationReducerGraphVisitor, ReducerBase,
};
use crate::src::compiler::turboshaft::index::{
    Any, ConstOrVWord32, ConstOrVWord64, OpIndex, OptionalOpIndex, OptionalV, V, WordWithBits,
};
use crate::src::compiler::turboshaft::instruction_selection_normalization_reducer::InstructionSelectionNormalizationReducer;
use crate::src::compiler::turboshaft::load_store_simplification_reducer::{
    LoadStoreSimplificationConfiguration, LoadStoreSimplificationReducer,
};
use crate::src::compiler::turboshaft::operations::{
    AtomicWord32PairOpKind, ConstantOp, ConstantOpKind, LoadOp, LoadOpKind, OPERATION_T_OPCODE, Operation, OperationT,
};
use crate::src::compiler::turboshaft::representations::{MemoryRepresentation, RegisterRepresentation};
use crate::src::compiler::turboshaft::uniform_reducer_adapter::{
    UniformReducerAdapterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
    UniformReducerAdapterLoadStoreSimplificationReducerEmitProjectionReducer,
    UniformReducerAdapterLoadStoreSimplificationReducerGraphVisitor,
};
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::objects::heap_object::HeapObject;
use crate::src::sandbox::trusted_pointer_tag::TrustedPointerTag;
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::{
    AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
    AssemblerLoadStoreSimplificationReducer, AssemblerLoadStoreSimplificationReducer_2,
};

impl LoadStoreSimplificationReducer<EmitProjectionReducerLoadStoreSimplificationReducerGraphVisitor> {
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
        UniformReducerAdapterLoadStoreSimplificationReducerGraphVisitor::reduce_load_4::<
            { OperationT::<LoadOp>::OPCODE as u8 },
        >(
            this as *mut UniformReducerAdapterLoadStoreSimplificationReducerGraphVisitor,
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
            && Operation::is::<{ OPERATION_T_OPCODE as u8 }>(AssemblerLoadStoreSimplificationReducer::get(
                Self::asm::<AssemblerLoadStoreSimplificationReducer>(this),
                base,
            ))
        {
            let const_base = Operation::cast_const::<ConstantOp>(AssemblerLoadStoreSimplificationReducer::get(
                Self::asm::<AssemblerLoadStoreSimplificationReducer>(this),
                base,
            ));
            if ConstantOp::is_integral(const_base) || matches!((*const_base).kind, ConstantOpKind::Smi) {
                // It never makes sense to have a WriteBarrier for a store to a raw
                // address. We should thus be in unreachable code.
                // The instruction selector / register allocator don't handle this very
                // well, so it's easier to emit an Unreachable rather than emitting a
                // weird store that will never be executed.
                AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerGraphVisitor>>::unreachable(&raw mut (*Self::asm::<AssemblerLoadStoreSimplificationReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerGraphVisitor>>);
                return OpIndex::invalid();
            }
        }
        UniformReducerAdapterLoadStoreSimplificationReducerGraphVisitor::reduce_store_4(
            this as *mut UniformReducerAdapterLoadStoreSimplificationReducerGraphVisitor,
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
                    ReducerBase<GraphEmitterLoadStoreSimplificationReducerGraphVisitor>,
                >::int_ptr_constant(
                    &raw mut (*Self::asm::<AssemblerLoadStoreSimplificationReducer>(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterLoadStoreSimplificationReducerGraphVisitor>,
                        >,
                    offset as isize,
                ));
                offset = 0;
            } else if offset != 0 {
                index = OptionalV::<WordWithBits<64>>::from_v(AssemblerOpInterface::<
                    ReducerBase<GraphEmitterLoadStoreSimplificationReducerGraphVisitor>,
                >::word_ptr_add(
                    &raw mut (*Self::asm::<AssemblerLoadStoreSimplificationReducer>(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterLoadStoreSimplificationReducerGraphVisitor>,
                        >,
                    ConstOrVWord64::from_v(index.value()),
                    ConstOrVWord64::new(offset as usize),
                ));
                offset = 0;
            }
        }
        UniformReducerAdapterLoadStoreSimplificationReducerGraphVisitor::reduce_atomic_word32_pair_2::<
            V<WordWithBits<64>>,
            OptionalV<WordWithBits<64>>,
            OptionalV<WordWithBits<32>>,
        >(
            this as *mut UniformReducerAdapterLoadStoreSimplificationReducerGraphVisitor,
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
            *index = OptionalOpIndex::from_op_index(AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerGraphVisitor>>::word_ptr_shift_left(&raw mut (*Self::asm::<AssemblerLoadStoreSimplificationReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerGraphVisitor>>, ConstOrVWord64::from_op_index((*index).value()), ConstOrVWord32::new(*element_size_log2 as u32)).base);
            *element_size_log2 = 0;
        }
        if !Self::can_encode_offset(this, *offset, (*kind).tagged_base_bit()) {
            let mut displacement = *offset as isize;
            if (*kind).tagged_base_bit() {
                (*kind).set_tagged_base(false);
                displacement = displacement.wrapping_sub(HEAP_OBJECT_TAG as isize);
                *base = AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerGraphVisitor>>::bitcast_heap_object_to_word_ptr_2(&raw mut (*Self::asm::<AssemblerLoadStoreSimplificationReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerGraphVisitor>>, V::<HeapObject>::from_op_index(*base)).base;
            }
            *offset = 0;
            // If an index is present, the element_size_log2 is changed to zero.
            // So any load follows the form *(base + offset). To simplify
            // instruction selection, both static and dynamic offsets are stored in
            // the index input.
            // As tagged loads result in modifying the offset by -1, those loads are
            // converted into raw loads (above).
            if !(*index).has_value() || (*this).matcher.match_integral_zero(V::<Any>::from_op_index((*index).value())) {
                *index = OptionalOpIndex::from_op_index(AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerGraphVisitor>>::int_ptr_constant(&raw mut (*Self::asm::<AssemblerLoadStoreSimplificationReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerGraphVisitor>>, displacement).base);
                *element_size_log2 = 0;
            } else {
                if *element_size_log2 != 0 {
                    *index = OptionalOpIndex::from_op_index(AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerGraphVisitor>>::word_ptr_shift_left(&raw mut (*Self::asm::<AssemblerLoadStoreSimplificationReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerGraphVisitor>>, ConstOrVWord64::from_op_index((*index).value()), ConstOrVWord32::new(*element_size_log2 as u32)).base);
                    *element_size_log2 = 0;
                }
                if displacement != 0 {
                    *index = OptionalOpIndex::from_op_index(AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerGraphVisitor>>::word_ptr_add(&raw mut (*Self::asm::<AssemblerLoadStoreSimplificationReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerGraphVisitor>>, ConstOrVWord64::from_op_index((*index).value()), ConstOrVWord64::new(displacement as usize)).base);
                }
            }
        }
    }
}

impl LoadStoreSimplificationReducer<EmitProjectionReducerLoadStoreSimplificationReducerEmitProjectionReducer> {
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
        UniformReducerAdapterLoadStoreSimplificationReducerEmitProjectionReducer::reduce_load_4::<0>(
            this as *mut UniformReducerAdapterLoadStoreSimplificationReducerEmitProjectionReducer,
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
            && Operation::is::<{ OPERATION_T_OPCODE as u8 }>(AssemblerLoadStoreSimplificationReducer_2::get(
                Self::asm::<AssemblerLoadStoreSimplificationReducer_2>(this),
                base,
            ))
        {
            let const_base = Operation::cast_const::<ConstantOp>(AssemblerLoadStoreSimplificationReducer_2::get(
                Self::asm::<AssemblerLoadStoreSimplificationReducer_2>(this),
                base,
            ));
            if ConstantOp::is_integral(const_base) || matches!((*const_base).kind, ConstantOpKind::Smi) {
                // It never makes sense to have a WriteBarrier for a store to a raw
                // address. We should thus be in unreachable code.
                // The instruction selector / register allocator don't handle this very
                // well, so it's easier to emit an Unreachable rather than emitting a
                // weird store that will never be executed.
                AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::unreachable(&raw mut (*Self::asm::<AssemblerLoadStoreSimplificationReducer_2>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>);
                return OpIndex::invalid();
            }
        }
        UniformReducerAdapterLoadStoreSimplificationReducerEmitProjectionReducer::reduce_store_4(
            this as *mut UniformReducerAdapterLoadStoreSimplificationReducerEmitProjectionReducer,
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
            *index = OptionalOpIndex::from_op_index(AssemblerOpInterface::<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>::word_ptr_shift_left(&raw mut (*Self::asm::<AssemblerLoadStoreSimplificationReducer_2>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>>, ConstOrVWord64::from_op_index((*index).value()), ConstOrVWord32::new(*element_size_log2 as u32)).base);
            *element_size_log2 = 0;
        }
        if !Self::can_encode_offset(this, *offset, (*kind).tagged_base_bit()) {
            let mut displacement = *offset as isize;
            if (*kind).tagged_base_bit() {
                (*kind).set_tagged_base(false);
                displacement = displacement.wrapping_sub(HEAP_OBJECT_TAG as isize);
                *base = AssemblerOpInterface::<
                    ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                >::bitcast_heap_object_to_word_ptr_2(
                    &raw mut (*Self::asm::<AssemblerLoadStoreSimplificationReducer_2>(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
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
                            ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                        >::int_ptr_constant(
                            &raw mut (*Self::asm::<AssemblerLoadStoreSimplificationReducer_2>(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<
                                    ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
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
                            ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                        >::word_ptr_shift_left(
                            &raw mut (*Self::asm::<AssemblerLoadStoreSimplificationReducer_2>(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<
                                    ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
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
                            ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
                        >::word_ptr_add(
                            &raw mut (*Self::asm::<AssemblerLoadStoreSimplificationReducer_2>(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<
                                    ReducerBase<GraphEmitterLoadStoreSimplificationReducerEmitProjectionReducer>,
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

impl
    LoadStoreSimplificationReducer<
        InstructionSelectionNormalizationReducer<
            EmitProjectionReducerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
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
        UniformReducerAdapterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer::reduce_load_4::<0>(
            this as *mut UniformReducerAdapterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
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
                AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer::get(
                    Self::asm::<AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>(this),
                    base,
                ),
            )
        {
            let const_base = Operation::cast_const::<ConstantOp>(
                AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer::get(
                    Self::asm::<AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>(this),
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
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >::unreachable(
                    &raw mut (*Self::asm::<
                        AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
                    >(this))
                    .base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<
                                GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
                            >,
                        >,
                );
                return OpIndex::invalid();
            }
        }
        UniformReducerAdapterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer::reduce_store_4(
            this as *mut UniformReducerAdapterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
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
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >::word_ptr_shift_left(
                    &raw mut (*Self::asm::<
                        AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
                    >(this))
                    .base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<
                                GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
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
                    ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                >::bitcast_heap_object_to_word_ptr_2(
                    &raw mut (*Self::asm::<
                        AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
                    >(this))
                    .base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<
                                GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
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
                        ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>,
                    >::int_ptr_constant(
                        &raw mut (*Self::asm::<
                            AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
                        >(this))
                        .base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<
                                    GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
                                >,
                            >,
                        displacement,
                    )
                    .base,
                );
                *element_size_log2 = 0;
            } else {
                if *element_size_log2 != 0 {
                    *index = OptionalOpIndex::from_op_index(AssemblerOpInterface::<ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>>::word_ptr_shift_left(&raw mut (*Self::asm::<AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>>, ConstOrVWord64::from_op_index((*index).value()), ConstOrVWord32::new(*element_size_log2 as u32)).base);
                    *element_size_log2 = 0;
                }
                if displacement != 0 {
                    *index = OptionalOpIndex::from_op_index(AssemblerOpInterface::<ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>>::word_ptr_add(&raw mut (*Self::asm::<AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>>, ConstOrVWord64::from_op_index((*index).value()), ConstOrVWord64::new(displacement as usize)).base);
                }
            }
        }
    }
}
