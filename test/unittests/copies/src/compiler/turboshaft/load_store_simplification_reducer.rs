// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/load-store-simplification-reducer.h

use crate::lib::optional::optional;
use crate::src::base::template_meta_programming::list::{List1GraphEmitter, List1_3};
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerOpInterfaceInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
    AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
    AssemblerOpInterfaceLoadStoreSimplificationReducerGraphVisitor, EmitProjectionReducer,
};
use crate::src::compiler::turboshaft::index::{ConstOrV, OpIndex, OptionalOpIndex, OptionalV, V, Word32, Word64};
use crate::src::compiler::turboshaft::instruction_selection_normalization_reducer::InstructionSelectionNormalizationReducer;
use crate::src::compiler::turboshaft::load_store_simplification_reducer::LoadStoreSimplificationReducer;
use crate::src::compiler::turboshaft::operations::{
    AtomicWord32PairOpKind, ConstantOp, ConstantOpKind, LoadOpKind, OPERATION_T_OPCODE, Operation,
};
use crate::src::compiler::turboshaft::representations::{MemoryRepresentation, RegisterRepresentation};
use crate::src::compiler::turboshaft::uniform_reducer_adapter::UniformReducerAdapter;
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::sandbox::trusted_pointer_tag::TrustedPointerTag;
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::{
    AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
    AssemblerLoadStoreSimplificationReducer, AssemblerLoadStoreSimplificationReducer_2,
};

impl
    LoadStoreSimplificationReducer<
        EmitProjectionReducer<AssemblerOpInterfaceLoadStoreSimplificationReducerGraphVisitor>,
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
        Self::simplify_load_store::<AssemblerLoadStoreSimplificationReducer, List1GraphEmitter, (), ()>(
            this,
            &raw mut base,
            &raw mut index,
            &raw mut kind,
            &raw mut offset,
            &raw mut element_size_log2,
            !kind.tagged_base_bit(),
        );
        UniformReducerAdapter::<AssemblerOpInterfaceLoadStoreSimplificationReducerGraphVisitor>::reduce_load_3::<
            AssemblerLoadStoreSimplificationReducer,
        >(
            this as *mut UniformReducerAdapter<AssemblerOpInterfaceLoadStoreSimplificationReducerGraphVisitor>,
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
        Self::simplify_load_store::<AssemblerLoadStoreSimplificationReducer, List1GraphEmitter, (), ()>(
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
            let const_base = Operation::cast::<ConstantOp>(AssemblerLoadStoreSimplificationReducer::get(
                Self::asm::<AssemblerLoadStoreSimplificationReducer>(this),
                base,
            ));
            if ConstantOp::is_integral(const_base) || matches!((*const_base).kind, ConstantOpKind::Smi) {
                // It never makes sense to have a WriteBarrier for a store to a raw
                // address. We should thus be in unreachable code.
                // The instruction selector / register allocator don't handle this very
                // well, so it's easier to emit an Unreachable rather than emitting a
                // weird store that will never be executed.
                AssemblerOpInterfaceLoadStoreSimplificationReducerGraphVisitor::unreachable_2(rt::base_after::<
                    AssemblerData,
                    _,
                    _,
                >(
                    Self::asm::<AssemblerLoadStoreSimplificationReducer>(this),
                ));
                return OpIndex::invalid();
            }
        }
        UniformReducerAdapter::<AssemblerOpInterfaceLoadStoreSimplificationReducerGraphVisitor>::reduce_store_3::<
            AssemblerLoadStoreSimplificationReducer,
        >(
            this as *mut UniformReducerAdapter<AssemblerOpInterfaceLoadStoreSimplificationReducerGraphVisitor>,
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
        base: V<Word64>,
        mut index: OptionalV<Word64>,
        value_low: OptionalV<Word32>,
        value_high: OptionalV<Word32>,
        expected_low: OptionalV<Word32>,
        expected_high: OptionalV<Word32>,
        kind: AtomicWord32PairOpKind,
        mut offset: i32,
    ) -> OpIndex {
        if matches!(kind, AtomicWord32PairOpKind::Store | AtomicWord32PairOpKind::Load) {
            if !index.base.base.valid() {
                index = OptionalV::from_v(
                    AssemblerOpInterfaceLoadStoreSimplificationReducerGraphVisitor::int_ptr_constant(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLoadStoreSimplificationReducer>(
                            this,
                        )),
                        offset as isize,
                    ),
                );
                offset = 0;
            } else if offset != 0 {
                index =
                    OptionalV::from_v(AssemblerOpInterfaceLoadStoreSimplificationReducerGraphVisitor::word_ptr_add(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLoadStoreSimplificationReducer>(
                            this,
                        )),
                        ConstOrV::<Word64, usize>::from_v(index.value()),
                        ConstOrV::new(offset as usize),
                    ));
                offset = 0;
            }
        }
        UniformReducerAdapter::<AssemblerOpInterfaceLoadStoreSimplificationReducerGraphVisitor>::reduce_atomic_word32_pair_2::<V<Word64>, OptionalV<Word64>, OptionalV<Word32>, AssemblerLoadStoreSimplificationReducer>(this as *mut UniformReducerAdapter<AssemblerOpInterfaceLoadStoreSimplificationReducerGraphVisitor>, base, index, value_low, value_high, expected_low, expected_high, kind, offset)
    }
}

impl
    LoadStoreSimplificationReducer<
        EmitProjectionReducer<AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer>,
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
        Self::simplify_load_store::<AssemblerLoadStoreSimplificationReducer_2, List1_3, (), ()>(
            this,
            &raw mut base,
            &raw mut index,
            &raw mut kind,
            &raw mut offset,
            &raw mut element_size_log2,
            !kind.tagged_base_bit(),
        );
        UniformReducerAdapter::<AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer>::reduce_load_3::<
            AssemblerLoadStoreSimplificationReducer_2,
        >(
            this as *mut UniformReducerAdapter<AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer>,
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
        Self::simplify_load_store::<AssemblerLoadStoreSimplificationReducer_2, List1_3, (), ()>(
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
            let const_base = Operation::cast::<ConstantOp>(AssemblerLoadStoreSimplificationReducer_2::get(
                Self::asm::<AssemblerLoadStoreSimplificationReducer_2>(this),
                base,
            ));
            if ConstantOp::is_integral(const_base) || matches!((*const_base).kind, ConstantOpKind::Smi) {
                // It never makes sense to have a WriteBarrier for a store to a raw
                // address. We should thus be in unreachable code.
                // The instruction selector / register allocator don't handle this very
                // well, so it's easier to emit an Unreachable rather than emitting a
                // weird store that will never be executed.
                AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer::unreachable_2(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLoadStoreSimplificationReducer_2>(this)),
                );
                return OpIndex::invalid();
            }
        }
        UniformReducerAdapter::<AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer>::reduce_store_3::<
            AssemblerLoadStoreSimplificationReducer_2,
        >(
            this as *mut UniformReducerAdapter<AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer>,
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

impl
    LoadStoreSimplificationReducer<
        InstructionSelectionNormalizationReducer<
            EmitProjectionReducer<
                AssemblerOpInterfaceInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
            >,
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
        Self::simplify_load_store::<
            AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
            List1GraphEmitter,
            (),
            (),
        >(
            this,
            &raw mut base,
            &raw mut index,
            &raw mut kind,
            &raw mut offset,
            &raw mut element_size_log2,
            !kind.tagged_base_bit(),
        );
        UniformReducerAdapter::<
            AssemblerOpInterfaceInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
        >::reduce_load_3::<AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>(
            this as *mut UniformReducerAdapter<
                AssemblerOpInterfaceInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
            >,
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
        Self::simplify_load_store::<
            AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
            List1GraphEmitter,
            (),
            (),
        >(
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
            let const_base = Operation::cast::<ConstantOp>(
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
                AssemblerOpInterfaceInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer::unreachable_2(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>(this)));
                return OpIndex::invalid();
            }
        }
        UniformReducerAdapter::<
            AssemblerOpInterfaceInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
        >::reduce_store_3::<AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>(
            this as *mut UniformReducerAdapter<
                AssemblerOpInterfaceInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
            >,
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
