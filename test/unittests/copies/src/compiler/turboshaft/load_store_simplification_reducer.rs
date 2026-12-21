// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/load-store-simplification-reducer.h

use crate::lib::optional::optional_2;
use crate::src::base::template_meta_programming::list::{List1, List1_3};
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerOpInterfaceInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
    AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
    AssemblerOpInterfaceLoadStoreSimplificationReducerGraphVisitor, EmitProjectionReducer,
};
use crate::src::compiler::turboshaft::index::{ConstOrV, OpIndex, OptionalOpIndex, OptionalV, V, Word32, Word64};
use crate::src::compiler::turboshaft::instruction_selection_normalization_reducer::InstructionSelectionNormalizationReducer;
use crate::src::compiler::turboshaft::load_store_simplification_reducer::LoadStoreSimplificationReducer;
use crate::src::compiler::turboshaft::operation_matcher::OperationMatcher;
use crate::src::compiler::turboshaft::operations::{
    AtomicWord32PairOpKind, ConstantOp, ConstantOpKind, LoadOpKind, OPERATION_T_OPCODE,
};
use crate::src::compiler::turboshaft::representations::{MemoryRepresentation, RegisterRepresentation};
use crate::src::compiler::turboshaft::uniform_reducer_adapter::UniformReducerAdapter;
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::sandbox::trusted_pointer_tag::TrustedPointerTag;
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::{
    AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
    AssemblerLoadStoreSimplificationReducer, AssemblerLoadStoreSimplificationReducer_2,
};
use rt::{Place as _, Ptr, Text as _};

impl
    LoadStoreSimplificationReducer<
        EmitProjectionReducer<AssemblerOpInterfaceLoadStoreSimplificationReducerGraphVisitor>,
    >
{
    #[inline]
    pub unsafe fn construct(&self) {
        EmitProjectionReducer::<AssemblerOpInterfaceLoadStoreSimplificationReducerGraphVisitor>::construct(self);
        self.m().matcher = OperationMatcher::new(self.asm::<AssemblerLoadStoreSimplificationReducer>().output_graph());
    }

    #[inline]
    pub unsafe fn reduce_load(
        &self,
        mut base: OpIndex,
        mut index: OptionalOpIndex,
        mut kind: LoadOpKind,
        loaded_rep: MemoryRepresentation,
        result_rep: RegisterRepresentation,
        mut offset: i32,
        mut element_size_log2: u8,
    ) -> OpIndex {
        self.simplify_load_store::<AssemblerLoadStoreSimplificationReducer, List1>(
            base.p(),
            index.p(),
            kind.p(),
            offset.p(),
            element_size_log2.p(),
            !kind.tagged_base_bit(),
        );
        UniformReducerAdapter::<AssemblerOpInterfaceLoadStoreSimplificationReducerGraphVisitor>::reduce_load_2(
            self,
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
        &self,
        mut base: OpIndex,
        mut index: OptionalOpIndex,
        value: OpIndex,
        mut kind: LoadOpKind,
        stored_rep: MemoryRepresentation,
        write_barrier: WriteBarrierKind,
        memory_order: optional_2<u8>,
        mut offset: i32,
        mut element_size_log2: u8,
        maybe_initializing_or_transitioning: bool,
        maybe_trusted_pointer_tag: TrustedPointerTag,
    ) -> OpIndex {
        self.simplify_load_store::<AssemblerLoadStoreSimplificationReducer, List1>(
            base.p(),
            index.p(),
            kind.p(),
            offset.p(),
            element_size_log2.p(),
            matches!(write_barrier, WriteBarrierKind::NoWriteBarrier) && !kind.tagged_base_bit(),
        );
        if !matches!(write_barrier, WriteBarrierKind::NoWriteBarrier)
            && !index.has_value()
            && self.asm::<AssemblerLoadStoreSimplificationReducer>().get(base).is::<{ OPERATION_T_OPCODE as u8 }>()
        {
            let const_base = (*self.asm::<AssemblerLoadStoreSimplificationReducer>().get(base)).cast::<ConstantOp>();
            if const_base.is_integral() || matches!(const_base.kind, ConstantOpKind::Smi) {
                // It never makes sense to have a WriteBarrier for a store to a raw
                // address. We should thus be in unreachable code.
                // The instruction selector / register allocator don't handle this very
                // well, so it's easier to emit an Unreachable rather than emitting a
                // weird store that will never be executed.
                rt::base_after!(
                    self.asm::<AssemblerLoadStoreSimplificationReducer>(),
                    AssemblerData,
                    AssemblerOpInterfaceLoadStoreSimplificationReducerGraphVisitor
                )
                .unreachable();
                return OpIndex::invalid();
            }
        }
        UniformReducerAdapter::<AssemblerOpInterfaceLoadStoreSimplificationReducerGraphVisitor>::reduce_store_2(
            self,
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
        &self,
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
            if !index.valid() {
                index = OptionalV::from_v(
                    rt::base_after!(
                        self.asm::<AssemblerLoadStoreSimplificationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceLoadStoreSimplificationReducerGraphVisitor
                    )
                    .int_ptr_constant(offset as isize),
                );
                offset = 0;
            } else if offset != 0 {
                index = OptionalV::from_v(
                    rt::base_after!(
                        self.asm::<AssemblerLoadStoreSimplificationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceLoadStoreSimplificationReducerGraphVisitor
                    )
                    .word_ptr_add(
                        ConstOrV::from_v(index.value()),
                        ConstOrV::<Word64, usize, optional_2<usize>>::new(offset as usize),
                    ),
                );
                offset = 0;
            }
        }
        UniformReducerAdapter::<AssemblerOpInterfaceLoadStoreSimplificationReducerGraphVisitor>::reduce_atomic_word32_pair_2::<V<Word64>, OptionalV<Word64>, OptionalV<Word32>>(self, base, index, value_low, value_high, expected_low, expected_high, kind, offset)
    }
}

impl
    LoadStoreSimplificationReducer<
        EmitProjectionReducer<AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer>,
    >
{
    #[inline]
    pub unsafe fn construct(&self) {
        EmitProjectionReducer::<AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer>::construct(
            self,
        );
        self.m().matcher =
            OperationMatcher::new(self.asm::<AssemblerLoadStoreSimplificationReducer_2>().output_graph());
    }

    #[inline]
    pub unsafe fn reduce_load(
        &self,
        mut base: OpIndex,
        mut index: OptionalOpIndex,
        mut kind: LoadOpKind,
        loaded_rep: MemoryRepresentation,
        result_rep: RegisterRepresentation,
        mut offset: i32,
        mut element_size_log2: u8,
    ) -> OpIndex {
        self.simplify_load_store::<AssemblerLoadStoreSimplificationReducer_2, List1_3>(
            base.p(),
            index.p(),
            kind.p(),
            offset.p(),
            element_size_log2.p(),
            !kind.tagged_base_bit(),
        );
        UniformReducerAdapter::<AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer>::reduce_load_2(
            self,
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
        &self,
        mut base: OpIndex,
        mut index: OptionalOpIndex,
        value: OpIndex,
        mut kind: LoadOpKind,
        stored_rep: MemoryRepresentation,
        write_barrier: WriteBarrierKind,
        memory_order: optional_2<u8>,
        mut offset: i32,
        mut element_size_log2: u8,
        maybe_initializing_or_transitioning: bool,
        maybe_trusted_pointer_tag: TrustedPointerTag,
    ) -> OpIndex {
        self.simplify_load_store::<AssemblerLoadStoreSimplificationReducer_2, List1_3>(
            base.p(),
            index.p(),
            kind.p(),
            offset.p(),
            element_size_log2.p(),
            matches!(write_barrier, WriteBarrierKind::NoWriteBarrier) && !kind.tagged_base_bit(),
        );
        if !matches!(write_barrier, WriteBarrierKind::NoWriteBarrier)
            && !index.has_value()
            && self.asm::<AssemblerLoadStoreSimplificationReducer_2>().get(base).is::<{ OPERATION_T_OPCODE as u8 }>()
        {
            let const_base = (*self.asm::<AssemblerLoadStoreSimplificationReducer_2>().get(base)).cast::<ConstantOp>();
            if const_base.is_integral() || matches!(const_base.kind, ConstantOpKind::Smi) {
                // It never makes sense to have a WriteBarrier for a store to a raw
                // address. We should thus be in unreachable code.
                // The instruction selector / register allocator don't handle this very
                // well, so it's easier to emit an Unreachable rather than emitting a
                // weird store that will never be executed.
                rt::base_after!(
                    self.asm::<AssemblerLoadStoreSimplificationReducer_2>(),
                    AssemblerData,
                    AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer
                )
                .unreachable();
                return OpIndex::invalid();
            }
        }
        UniformReducerAdapter::<AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer>::reduce_store_2(
            self,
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
    pub unsafe fn construct(&self) {
        InstructionSelectionNormalizationReducer::<
            EmitProjectionReducer<
                AssemblerOpInterfaceInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
            >,
        >::construct(self);
        self.m().matcher = OperationMatcher::new(
            self.asm::<AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>()
                .output_graph(),
        );
    }

    #[inline]
    pub unsafe fn reduce_load(
        &self,
        mut base: OpIndex,
        mut index: OptionalOpIndex,
        mut kind: LoadOpKind,
        loaded_rep: MemoryRepresentation,
        result_rep: RegisterRepresentation,
        mut offset: i32,
        mut element_size_log2: u8,
    ) -> OpIndex {
        self.simplify_load_store::<AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer, List1>(base.p(), index.p(), kind.p(), offset.p(), element_size_log2.p(), !kind.tagged_base_bit());
        UniformReducerAdapter::<
            AssemblerOpInterfaceInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
        >::reduce_load_2(self, base, index, kind, loaded_rep, result_rep, offset, element_size_log2)
    }

    #[inline]
    pub unsafe fn reduce_store(
        &self,
        mut base: OpIndex,
        mut index: OptionalOpIndex,
        value: OpIndex,
        mut kind: LoadOpKind,
        stored_rep: MemoryRepresentation,
        write_barrier: WriteBarrierKind,
        memory_order: optional_2<u8>,
        mut offset: i32,
        mut element_size_log2: u8,
        maybe_initializing_or_transitioning: bool,
        maybe_trusted_pointer_tag: TrustedPointerTag,
    ) -> OpIndex {
        self.simplify_load_store::<AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer, List1>(base.p(), index.p(), kind.p(), offset.p(), element_size_log2.p(), matches!(write_barrier, WriteBarrierKind::NoWriteBarrier) && !kind.tagged_base_bit());
        if !matches!(write_barrier, WriteBarrierKind::NoWriteBarrier)
            && !index.has_value()
            && self
                .asm::<AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>()
                .get(base)
                .is::<{ OPERATION_T_OPCODE as u8 }>()
        {
            let const_base = (*self
                .asm::<AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>()
                .get(base))
            .cast::<ConstantOp>();
            if const_base.is_integral() || matches!(const_base.kind, ConstantOpKind::Smi) {
                // It never makes sense to have a WriteBarrier for a store to a raw
                // address. We should thus be in unreachable code.
                // The instruction selector / register allocator don't handle this very
                // well, so it's easier to emit an Unreachable rather than emitting a
                // weird store that will never be executed.
                rt::base_after!(
                    self.asm::<AssemblerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>(),
                    AssemblerData,
                    AssemblerOpInterfaceInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer
                )
                .unreachable();
                return OpIndex::invalid();
            }
        }
        UniformReducerAdapter::<
            AssemblerOpInterfaceInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
        >::reduce_store_2(
            self,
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
