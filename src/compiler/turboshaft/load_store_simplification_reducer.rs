// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/load-store-simplification-reducer.h

use crate::include::v8_internal::HEAP_OBJECT_TAG;
use crate::lib::optional::optional_2;
use crate::src::base::template_meta_programming::list::{
    List1AssemblerOpInterface, List1GraphVisitor, List1ReducerBase, List1WasmJSLoweringReducer,
};
use crate::src::compiler::turboshaft::copying_phase;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerBlockInstrumentationReducer, AssemblerData, AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer,
    AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer, AssemblerMaglevAssertTypesReducer,
    AssemblerOpInterface, AssemblerOpInterfaceBlockInstrumentationReducer,
    AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer,
    AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
    AssemblerOpInterfaceMaglevAssertTypesReducer, BitcastHeapObjectToWordPtr, Destroy, EmitProjectionReducer,
    GraphEmitter, ReduceIfReachableConstant, ReduceIfReachableShift, ReduceIfReachableWordBinop, ReducerBase,
    StackBottom,
};
use crate::src::compiler::turboshaft::copying_phase::ReduceAtomicWord32Pair;
use crate::src::compiler::turboshaft::duplication_optimization_reducer::DuplicationOptimizationReducer;
use crate::src::compiler::turboshaft::index::{ConstOrV, OpIndex, OptionalOpIndex, OptionalV, V, Word32, Word64};
use crate::src::compiler::turboshaft::instruction_selection_normalization_reducer::InstructionSelectionNormalizationReducer;
use crate::src::compiler::turboshaft::operation_matcher::OperationMatcher;
use crate::src::compiler::turboshaft::operations::{
    AtomicWord32PairOpKind, ConstantOp, ConstantOpKind, LoadOpKind, OPERATION_T_OPCODE,
};
use crate::src::compiler::turboshaft::representations::{MemoryRepresentation, RegisterRepresentation};
use crate::src::compiler::turboshaft::required_optimization_reducer::{Construct_7, Destroy_2};
use crate::src::compiler::turboshaft::uniform_reducer_adapter::{
    ReduceAtomicWord32PairWithBase, ReduceLoadWithBase, ReduceStoreWithBase, UniformReducerAdapter,
};
use crate::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducer;
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::objects::heap_object::HeapObject;
use crate::src::sandbox::trusted_pointer_tag::TrustedPointerTag;
#[cfg(feature = "unittests")]
use crate::src::compiler::turboshaft::assembler::AssemblerOpInterfaceLoadStoreSimplificationReducerGraphVisitor;
use rt::{Place as _, Ptr, Text as _};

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

rt::derives!([Next: Copy] LoadStoreSimplificationReducer<Next>, base: Next);

pub type LoadStoreSimplificationReducerDeadCodeEliminationReducer = LoadStoreSimplificationReducer<
    DuplicationOptimizationReducer<
        InstructionSelectionNormalizationReducer<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer>,
            >,
        >,
    >,
>;

impl LoadStoreSimplificationReducerDeadCodeEliminationReducer {
    #[inline]
    pub unsafe fn construct(&self) {
        DuplicationOptimizationReducer::<
            InstructionSelectionNormalizationReducer<
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer>,
                >,
            >,
        >::construct(self);
        self.m().matcher = OperationMatcher::new(
            self.asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>().output_graph(),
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
        self.simplify_load_store::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer, List1GraphVisitor>(
            base.p(),
            index.p(),
            kind.p(),
            offset.p(),
            element_size_log2.p(),
            !kind.tagged_base_bit(),
        );
        UniformReducerAdapter::<
            ValueNumberingReducer<AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer>,
        >::reduce_load(self, base, index, kind, loaded_rep, result_rep, offset, element_size_log2)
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
        self.simplify_load_store::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer, List1GraphVisitor>(
            base.p(),
            index.p(),
            kind.p(),
            offset.p(),
            element_size_log2.p(),
            matches!(write_barrier, WriteBarrierKind::NoWriteBarrier) && !kind.tagged_base_bit(),
        );
        if !matches!(write_barrier, WriteBarrierKind::NoWriteBarrier)
            && !index.has_value()
            && self
                .asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>()
                .get(base)
                .is::<{ OPERATION_T_OPCODE as u8 }>()
        {
            let const_base = (*self.asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>().get(base))
                .cast::<ConstantOp>();
            if const_base.is_integral() || matches!(const_base.kind, ConstantOpKind::Smi) {
                // It never makes sense to have a WriteBarrier for a store to a raw
                // address. We should thus be in unreachable code.
                // The instruction selector / register allocator don't handle this very
                // well, so it's easier to emit an Unreachable rather than emitting a
                // weird store that will never be executed.
                rt::base_after!(
                    self.asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(),
                    AssemblerData,
                    AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer
                )
                .unreachable();
                return OpIndex::invalid();
            }
        }
        UniformReducerAdapter::<
            ValueNumberingReducer<AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer>,
        >::reduce_store(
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
                        self.asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer
                    )
                    .int_ptr_constant(offset as isize),
                );
                offset = 0;
            } else if offset != 0 {
                index = OptionalV::from_v(
                    rt::base_after!(
                        self.asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer
                    )
                    .word_ptr_add(
                        ConstOrV::from_v(index.value()),
                        ConstOrV::<Word64, usize, optional_2<usize>>::new(offset as usize),
                    ),
                );
                offset = 0;
            }
        }
        UniformReducerAdapter::<
            ValueNumberingReducer<AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer>,
        >::reduce_atomic_word32_pair::<V<Word64>, OptionalV<Word64>, OptionalV<Word32>>(
            self,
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
}

impl<T: Copy, U: Copy>
    LoadStoreSimplificationReducer<
        DuplicationOptimizationReducer<
            InstructionSelectionNormalizationReducer<
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
                >,
            >,
        >,
    >
{
    #[inline]
    pub unsafe fn destroy(&self) {
        DuplicationOptimizationReducer::<
            InstructionSelectionNormalizationReducer<
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
                >,
            >,
        >::destroy(self);
    }
}

pub type LoadStoreSimplificationReducerMaglevAssertTypesReducer = LoadStoreSimplificationReducer<
    DuplicationOptimizationReducer<
        InstructionSelectionNormalizationReducer<
            EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMaglevAssertTypesReducer>>,
        >,
    >,
>;

impl LoadStoreSimplificationReducerMaglevAssertTypesReducer {
    #[inline]
    pub unsafe fn construct(&self) {
        DuplicationOptimizationReducer::<
            InstructionSelectionNormalizationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMaglevAssertTypesReducer>>,
            >,
        >::construct(self);
        self.m().matcher = OperationMatcher::new(self.asm::<AssemblerMaglevAssertTypesReducer>().output_graph());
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
        self.simplify_load_store::<AssemblerMaglevAssertTypesReducer, List1WasmJSLoweringReducer>(
            base.p(),
            index.p(),
            kind.p(),
            offset.p(),
            element_size_log2.p(),
            !kind.tagged_base_bit(),
        );
        UniformReducerAdapter::<ValueNumberingReducer<AssemblerOpInterfaceMaglevAssertTypesReducer>>::reduce_load(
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
        self.simplify_load_store::<AssemblerMaglevAssertTypesReducer, List1WasmJSLoweringReducer>(
            base.p(),
            index.p(),
            kind.p(),
            offset.p(),
            element_size_log2.p(),
            matches!(write_barrier, WriteBarrierKind::NoWriteBarrier) && !kind.tagged_base_bit(),
        );
        if !matches!(write_barrier, WriteBarrierKind::NoWriteBarrier)
            && !index.has_value()
            && self.asm::<AssemblerMaglevAssertTypesReducer>().get(base).is::<{ OPERATION_T_OPCODE as u8 }>()
        {
            let const_base = (*self.asm::<AssemblerMaglevAssertTypesReducer>().get(base)).cast::<ConstantOp>();
            if const_base.is_integral() || matches!(const_base.kind, ConstantOpKind::Smi) {
                // It never makes sense to have a WriteBarrier for a store to a raw
                // address. We should thus be in unreachable code.
                // The instruction selector / register allocator don't handle this very
                // well, so it's easier to emit an Unreachable rather than emitting a
                // weird store that will never be executed.
                rt::base_after!(
                    self.asm::<AssemblerMaglevAssertTypesReducer>(),
                    AssemblerData,
                    AssemblerOpInterfaceMaglevAssertTypesReducer
                )
                .unreachable();
                return OpIndex::invalid();
            }
        }
        UniformReducerAdapter::<ValueNumberingReducer<AssemblerOpInterfaceMaglevAssertTypesReducer>>::reduce_store(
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
                        self.asm::<AssemblerMaglevAssertTypesReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMaglevAssertTypesReducer
                    )
                    .int_ptr_constant(offset as isize),
                );
                offset = 0;
            } else if offset != 0 {
                index = OptionalV::from_v(
                    rt::base_after!(
                        self.asm::<AssemblerMaglevAssertTypesReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMaglevAssertTypesReducer
                    )
                    .word_ptr_add(
                        ConstOrV::from_v(index.value()),
                        ConstOrV::<Word64, usize, optional_2<usize>>::new(offset as usize),
                    ),
                );
                offset = 0;
            }
        }
        UniformReducerAdapter::<ValueNumberingReducer<AssemblerOpInterfaceMaglevAssertTypesReducer>>::reduce_atomic_word32_pair::<V<Word64>, OptionalV<Word64>, OptionalV<Word32>>(self, base, index, value_low, value_high, expected_low, expected_high, kind, offset)
    }
}

impl<T: Copy> LoadStoreSimplificationReducer<EmitProjectionReducer<T>> {
    #[inline]
    pub unsafe fn destroy(&self)
    where
        UniformReducerAdapter<T>: Destroy,
    {
        EmitProjectionReducer::<T>::destroy(self);
    }
}

impl
    LoadStoreSimplificationReducer<
        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
    >
{
    #[inline]
    pub unsafe fn construct(&self) {
        EmitProjectionReducer::<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>::construct(
            self,
        );
        self.m().matcher = OperationMatcher::new(self.asm::<AssemblerBlockInstrumentationReducer>().output_graph());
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
        self.simplify_load_store::<AssemblerBlockInstrumentationReducer, List1AssemblerOpInterface>(
            base.p(),
            index.p(),
            kind.p(),
            offset.p(),
            element_size_log2.p(),
            !kind.tagged_base_bit(),
        );
        UniformReducerAdapter::<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>::reduce_load(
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
        self.simplify_load_store::<AssemblerBlockInstrumentationReducer, List1AssemblerOpInterface>(
            base.p(),
            index.p(),
            kind.p(),
            offset.p(),
            element_size_log2.p(),
            matches!(write_barrier, WriteBarrierKind::NoWriteBarrier) && !kind.tagged_base_bit(),
        );
        if !matches!(write_barrier, WriteBarrierKind::NoWriteBarrier)
            && !index.has_value()
            && self.asm::<AssemblerBlockInstrumentationReducer>().get(base).is::<{ OPERATION_T_OPCODE as u8 }>()
        {
            let const_base = (*self.asm::<AssemblerBlockInstrumentationReducer>().get(base)).cast::<ConstantOp>();
            if const_base.is_integral() || matches!(const_base.kind, ConstantOpKind::Smi) {
                // It never makes sense to have a WriteBarrier for a store to a raw
                // address. We should thus be in unreachable code.
                // The instruction selector / register allocator don't handle this very
                // well, so it's easier to emit an Unreachable rather than emitting a
                // weird store that will never be executed.
                rt::base_after!(
                    self.asm::<AssemblerBlockInstrumentationReducer>(),
                    AssemblerData,
                    AssemblerOpInterfaceBlockInstrumentationReducer
                )
                .unreachable();
                return OpIndex::invalid();
            }
        }
        UniformReducerAdapter::<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>::reduce_store(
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
                        self.asm::<AssemblerBlockInstrumentationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceBlockInstrumentationReducer
                    )
                    .int_ptr_constant(offset as isize),
                );
                offset = 0;
            } else if offset != 0 {
                index = OptionalV::from_v(
                    rt::base_after!(
                        self.asm::<AssemblerBlockInstrumentationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceBlockInstrumentationReducer
                    )
                    .word_ptr_add(
                        ConstOrV::from_v(index.value()),
                        ConstOrV::<Word64, usize, optional_2<usize>>::new(offset as usize),
                    ),
                );
                offset = 0;
            }
        }
        UniformReducerAdapter::<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>::reduce_atomic_word32_pair::<V<Word64>, OptionalV<Word64>, OptionalV<Word32>>(self, base, index, value_low, value_high, expected_low, expected_high, kind, offset)
    }
}

impl
    LoadStoreSimplificationReducer<
        InstructionSelectionNormalizationReducer<
            EmitProjectionReducer<
                AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
            >,
        >,
    >
{
    #[inline]
    pub unsafe fn construct(&self) {
        InstructionSelectionNormalizationReducer::<
            EmitProjectionReducer<
                AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
            >,
        >::construct(self);
        self.m().matcher = OperationMatcher::new(
            self.asm::<AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>()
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
        self.simplify_load_store::<AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer, List1ReducerBase>(base.p(), index.p(), kind.p(), offset.p(), element_size_log2.p(), !kind.tagged_base_bit());
        UniformReducerAdapter::<
            AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
        >::reduce_load(self, base, index, kind, loaded_rep, result_rep, offset, element_size_log2)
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
        self.simplify_load_store::<AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer, List1ReducerBase>(base.p(), index.p(), kind.p(), offset.p(), element_size_log2.p(), matches!(write_barrier, WriteBarrierKind::NoWriteBarrier) && !kind.tagged_base_bit());
        if !matches!(write_barrier, WriteBarrierKind::NoWriteBarrier)
            && !index.has_value()
            && self
                .asm::<AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>()
                .get(base)
                .is::<{ OPERATION_T_OPCODE as u8 }>()
        {
            let const_base = (*self
                .asm::<AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>()
                .get(base))
            .cast::<ConstantOp>();
            if const_base.is_integral() || matches!(const_base.kind, ConstantOpKind::Smi) {
                // It never makes sense to have a WriteBarrier for a store to a raw
                // address. We should thus be in unreachable code.
                // The instruction selector / register allocator don't handle this very
                // well, so it's easier to emit an Unreachable rather than emitting a
                // weird store that will never be executed.
                rt::base_after!(
                    self.asm::<AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>(),
                    AssemblerData,
                    AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer
                )
                .unreachable();
                return OpIndex::invalid();
            }
        }
        UniformReducerAdapter::<
            AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
        >::reduce_store(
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
                        self.asm::<AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer
                    )
                    .int_ptr_constant(offset as isize),
                );
                offset = 0;
            } else if offset != 0 {
                index = OptionalV::from_v(
                    rt::base_after!(
                        self.asm::<AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer
                    )
                    .word_ptr_add(
                        ConstOrV::from_v(index.value()),
                        ConstOrV::<Word64, usize, optional_2<usize>>::new(offset as usize),
                    ),
                );
                offset = 0;
            }
        }
        UniformReducerAdapter::<
            AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
        >::reduce_atomic_word32_pair::<V<Word64>, OptionalV<Word64>, OptionalV<Word32>>(
            self,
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
}

impl<T: Copy, U: Copy>
    LoadStoreSimplificationReducer<
        InstructionSelectionNormalizationReducer<
            EmitProjectionReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
        >,
    >
{
    #[inline]
    pub unsafe fn destroy(&self) {
        InstructionSelectionNormalizationReducer::<
            EmitProjectionReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
        >::destroy(self);
    }
}

#[cfg(feature = "unittests")]
rt::forward!(LoadStoreSimplificationReducer<EmitProjectionReducer<AssemblerOpInterfaceLoadStoreSimplificationReducerGraphVisitor>> as Construct_7: construct(&self) = Self::construct);

impl<T: Copy> Destroy_2 for LoadStoreSimplificationReducer<EmitProjectionReducer<T>>
where
    UniformReducerAdapter<T>: Destroy,
{
    #[inline(always)]
    unsafe fn destroy(&self) { LoadStoreSimplificationReducer::<EmitProjectionReducer<T>>::destroy(self) }
}

rt::forward!(LoadStoreSimplificationReducer<InstructionSelectionNormalizationReducer<EmitProjectionReducer<AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>>> as Construct_7: construct(&self) = Self::construct);

impl<T: Copy, U: Copy> Destroy_2
    for LoadStoreSimplificationReducer<
        InstructionSelectionNormalizationReducer<
            EmitProjectionReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
        >,
    >
{
    #[inline(always)]
    unsafe fn destroy(&self) {
        LoadStoreSimplificationReducer::<
            InstructionSelectionNormalizationReducer<
                EmitProjectionReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
            >,
        >::destroy(self)
    }
}

impl<Next: Copy> LoadStoreSimplificationReducer<Next> {
    #[inline]
    pub unsafe fn asm<T: Copy>(&self) -> Ptr<T> { self.p().cast::<u8>().sub(size_of::<AssemblerData>()).cast() }

    #[inline]
    pub unsafe fn can_encode_offset(&self, offset: i32, tagged_base: bool) -> bool {
        // If the base is tagged we also need to subtract the HEAP_OBJECT_TAG
        // eventually.
        let min = LoadStoreSimplificationConfiguration::MIN_OFFSET + if tagged_base { HEAP_OBJECT_TAG } else { 0 };
        min <= offset && offset <= LoadStoreSimplificationConfiguration::MAX_OFFSET
    }

    #[inline]
    pub unsafe fn simplify_load_store<T: Copy, U: Copy>(
        &self,
        base: Ptr<OpIndex>,
        index: Ptr<OptionalOpIndex>,
        kind: Ptr<LoadOpKind>,
        offset: Ptr<i32>,
        element_size_log2: Ptr<u8>,
        allow_base_index_hoisting: bool,
    ) where
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: ReduceIfReachableShift<Word64, V<Word64>>
            + ReduceIfReachableConstant<usize>
            + BitcastHeapObjectToWordPtr
            + ReduceIfReachableWordBinop<Word64, V<Word64>>,
    {
        if *element_size_log2 as i32 > LoadStoreSimplificationConfiguration::MAX_ELEMENT_SIZE_LOG2 {
            // DCHECK(index.valid());
            *index.m() = OptionalOpIndex::from_op_index(
                rt::base_after!(
                    self.asm::<T>(),
                    AssemblerData,
                    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                )
                .word_ptr_shift_left(
                    ConstOrV::from_op_index(index.value()),
                    <ConstOrV<Word32, u32>>::new(*element_size_log2 as u32),
                )
                .base,
            );
            *element_size_log2.m() = 0;
        }
        if !self.can_encode_offset(*offset, kind.tagged_base_bit()) {
            let mut displacement = *offset as isize;
            if kind.tagged_base_bit() {
                kind.set_tagged_base(false);
                displacement = displacement.wrapping_sub(HEAP_OBJECT_TAG as isize);
                *base.m() = <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>> as BitcastHeapObjectToWordPtr>::bitcast_heap_object_to_word_ptr(&rt::base_after!(self.asm::<T>(), AssemblerData, AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>), V::<HeapObject>::from_op_index(*base)).base;
            }
            *offset.m() = 0;
            // If an index is present, the element_size_log2 is changed to zero.
            // So any load follows the form *(base + offset). To simplify
            // instruction selection, both static and dynamic offsets are stored in
            // the index input.
            // As tagged loads result in modifying the offset by -1, those loads are
            // converted into raw loads (above).
            if !index.has_value() || self.matcher.match_integral_zero(V::from_op_index(index.value())) {
                *index.m() = OptionalOpIndex::from_op_index(
                    rt::base_after!(
                        self.asm::<T>(),
                        AssemblerData,
                        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                    )
                    .int_ptr_constant(displacement)
                    .base,
                );
                *element_size_log2.m() = 0;
            } else {
                if *element_size_log2 != 0 {
                    *index.m() = OptionalOpIndex::from_op_index(
                        rt::base_after!(
                            self.asm::<T>(),
                            AssemblerData,
                            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                        )
                        .word_ptr_shift_left(
                            ConstOrV::from_op_index(index.value()),
                            <ConstOrV<Word32, u32>>::new(*element_size_log2 as u32),
                        )
                        .base,
                    );
                    *element_size_log2.m() = 0;
                }
                if displacement != 0 {
                    *index.m() = OptionalOpIndex::from_op_index(
                        rt::base_after!(
                            self.asm::<T>(),
                            AssemblerData,
                            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                        )
                        .word_ptr_add(
                            ConstOrV::from_op_index(index.value()),
                            ConstOrV::<Word64, usize, optional_2<usize>>::new(displacement as usize),
                        )
                        .base,
                    );
                }
            }
            // DCHECK_EQ(offset, 0);
            // DCHECK_EQ(element_size_log2, 0);
        }
    }
}

rt::forward!(LoadStoreSimplificationReducerDeadCodeEliminationReducer as ReduceLoadWithBase: reduce_load(&self, base: OpIndex, index: OptionalOpIndex, kind: LoadOpKind, loaded_rep: MemoryRepresentation, result_rep: RegisterRepresentation, offset: i32, element_size_log2: u8) -> OpIndex = Self::reduce_load);
rt::forward!(LoadStoreSimplificationReducerMaglevAssertTypesReducer as ReduceLoadWithBase: reduce_load(&self, base: OpIndex, index: OptionalOpIndex, kind: LoadOpKind, loaded_rep: MemoryRepresentation, result_rep: RegisterRepresentation, offset: i32, element_size_log2: u8) -> OpIndex = Self::reduce_load);
#[cfg(feature = "unittests")]
rt::forward!(LoadStoreSimplificationReducer<EmitProjectionReducer<AssemblerOpInterfaceLoadStoreSimplificationReducerGraphVisitor>> as copying_phase::ReduceLoadWithBase: reduce_load(&self, base: OpIndex, index: OptionalOpIndex, kind: LoadOpKind, loaded_rep: MemoryRepresentation, result_rep: RegisterRepresentation, offset: i32, element_size_log2: u8) -> OpIndex = Self::reduce_load);
rt::forward!(LoadStoreSimplificationReducer<InstructionSelectionNormalizationReducer<EmitProjectionReducer<AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>>> as copying_phase::ReduceLoadWithBase: reduce_load(&self, base: OpIndex, index: OptionalOpIndex, kind: LoadOpKind, loaded_rep: MemoryRepresentation, result_rep: RegisterRepresentation, offset: i32, element_size_log2: u8) -> OpIndex = Self::reduce_load);
rt::forward!(LoadStoreSimplificationReducerDeadCodeEliminationReducer as ReduceStoreWithBase: reduce_store(&self, base: OpIndex, index: OptionalOpIndex, value: OpIndex, kind: LoadOpKind, stored_rep: MemoryRepresentation, write_barrier: WriteBarrierKind, memory_order: optional_2<u8>, offset: i32, element_size_log2: u8, maybe_initializing_or_transitioning: bool, maybe_trusted_pointer_tag: TrustedPointerTag) -> OpIndex = Self::reduce_store);
rt::forward!(LoadStoreSimplificationReducerMaglevAssertTypesReducer as ReduceStoreWithBase: reduce_store(&self, base: OpIndex, index: OptionalOpIndex, value: OpIndex, kind: LoadOpKind, stored_rep: MemoryRepresentation, write_barrier: WriteBarrierKind, memory_order: optional_2<u8>, offset: i32, element_size_log2: u8, maybe_initializing_or_transitioning: bool, maybe_trusted_pointer_tag: TrustedPointerTag) -> OpIndex = Self::reduce_store);
#[cfg(feature = "unittests")]
rt::forward!(LoadStoreSimplificationReducer<EmitProjectionReducer<AssemblerOpInterfaceLoadStoreSimplificationReducerGraphVisitor>> as copying_phase::ReduceStoreWithBase: reduce_store(&self, base: OpIndex, index: OptionalOpIndex, value: OpIndex, kind: LoadOpKind, stored_rep: MemoryRepresentation, write_barrier: WriteBarrierKind, memory_order: optional_2<u8>, offset: i32, element_size_log2: u8, maybe_initializing_or_transitioning: bool, maybe_trusted_pointer_tag: TrustedPointerTag) -> OpIndex = Self::reduce_store);
rt::forward!(LoadStoreSimplificationReducer<InstructionSelectionNormalizationReducer<EmitProjectionReducer<AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>>> as copying_phase::ReduceStoreWithBase: reduce_store(&self, base: OpIndex, index: OptionalOpIndex, value: OpIndex, kind: LoadOpKind, stored_rep: MemoryRepresentation, write_barrier: WriteBarrierKind, memory_order: optional_2<u8>, offset: i32, element_size_log2: u8, maybe_initializing_or_transitioning: bool, maybe_trusted_pointer_tag: TrustedPointerTag) -> OpIndex = Self::reduce_store);
rt::forward!(LoadStoreSimplificationReducerDeadCodeEliminationReducer as ReduceAtomicWord32PairWithBase: reduce_atomic_word32_pair(&self, base: V<Word64>, index: OptionalV<Word64>, value_low: OptionalV<Word32>, value_high: OptionalV<Word32>, expected_low: OptionalV<Word32>, expected_high: OptionalV<Word32>, kind: AtomicWord32PairOpKind, offset: i32) -> OpIndex = Self::reduce_atomic_word32_pair);
rt::forward!(LoadStoreSimplificationReducerMaglevAssertTypesReducer as ReduceAtomicWord32PairWithBase: reduce_atomic_word32_pair(&self, base: V<Word64>, index: OptionalV<Word64>, value_low: OptionalV<Word32>, value_high: OptionalV<Word32>, expected_low: OptionalV<Word32>, expected_high: OptionalV<Word32>, kind: AtomicWord32PairOpKind, offset: i32) -> OpIndex = Self::reduce_atomic_word32_pair);
#[cfg(feature = "unittests")]
rt::forward!(LoadStoreSimplificationReducer<EmitProjectionReducer<AssemblerOpInterfaceLoadStoreSimplificationReducerGraphVisitor>> as ReduceAtomicWord32Pair: reduce_atomic_word32_pair(&self, base: V<Word64>, index: OptionalV<Word64>, value_low: OptionalV<Word32>, value_high: OptionalV<Word32>, expected_low: OptionalV<Word32>, expected_high: OptionalV<Word32>, kind: AtomicWord32PairOpKind, offset: i32) -> OpIndex = Self::reduce_atomic_word32_pair);
rt::forward!(LoadStoreSimplificationReducer<InstructionSelectionNormalizationReducer<EmitProjectionReducer<AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>>> as ReduceAtomicWord32Pair: reduce_atomic_word32_pair(&self, base: V<Word64>, index: OptionalV<Word64>, value_low: OptionalV<Word32>, value_high: OptionalV<Word32>, expected_low: OptionalV<Word32>, expected_high: OptionalV<Word32>, kind: AtomicWord32PairOpKind, offset: i32) -> OpIndex = Self::reduce_atomic_word32_pair);
