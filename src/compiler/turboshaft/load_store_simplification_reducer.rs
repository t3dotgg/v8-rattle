// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/load-store-simplification-reducer.h

use crate::include::v8_internal::HEAP_OBJECT_TAG;
use crate::lib::optional::optional;
use crate::src::base::template_meta_programming::list::{
    List1, List1GraphVisitor, List1ReducerBase, List1WasmJSLoweringReducer,
};
use crate::src::compiler::turboshaft::index;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerBlockInstrumentationReducer, AssemblerData, AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer,
    AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer, AssemblerMaglevAssertTypesReducer,
    AssemblerOpInterface, AssemblerOpInterfaceBlockInstrumentationReducer,
    AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer,
    AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
    AssemblerOpInterfaceMaglevAssertTypesReducer, BitcastHeapObjectToWordPtr, EmitProjectionReducer, GraphEmitter,
    OutputGraph, ReduceIfReachableShift, ReduceIfReachableWordBinop, ReduceLoad, ReduceStore, ReducerBase, Resolve,
    StackBottom, Word32Constant,
};
use crate::src::compiler::turboshaft::block_instrumentation_reducer::BlockInstrumentationReducer;
use crate::src::compiler::turboshaft::branch_elimination_reducer::{Construct, Destroy};
use crate::src::compiler::turboshaft::copying_phase::ReduceAtomicWord32Pair;
use crate::src::compiler::turboshaft::duplication_optimization_reducer::DuplicationOptimizationReducer;
use crate::src::compiler::turboshaft::fast_api_call_lowering_reducer::IntPtrConstant;
use crate::src::compiler::turboshaft::index::{ConstOrV, OpIndex, OptionalOpIndex, OptionalV, V, Word32, Word64};
use crate::src::compiler::turboshaft::instruction_selection_normalization_reducer::InstructionSelectionNormalizationReducer;
use crate::src::compiler::turboshaft::operation_matcher::OperationMatcher;
use crate::src::compiler::turboshaft::operations::{
    AtomicWord32PairOp, AtomicWord32PairOpKind, ConstantOp, ConstantOpKind, LoadOp, LoadOpKind, OPERATION_T_OPCODE,
    Operation, UnreachableOp,
};
use crate::src::compiler::turboshaft::representations::{MemoryRepresentation, RegisterRepresentation};
use crate::src::compiler::turboshaft::uniform_reducer_adapter::{
    ReduceAtomicWord32PairWithBase, ReduceLoadWithBase, ReduceStoreWithBase, UniformReducerAdapter,
};
use crate::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducer;
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::objects::heap_object::HeapObject;
use crate::src::sandbox::trusted_pointer_tag::TrustedPointerTag;
#[cfg(feature = "unittests")]
use crate::src::compiler::turboshaft::assembler::{
    AssemblerOpInterfaceInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
    AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer,
    AssemblerOpInterfaceLoadStoreSimplificationReducerGraphVisitor,
};
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::turboshaft::assembler;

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

pub type LoadStoreSimplificationReducerDeadCodeEliminationReducer = LoadStoreSimplificationReducer<
    DuplicationOptimizationReducer<
        InstructionSelectionNormalizationReducer<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer>,
            >,
        >,
    >,
>;

impl<Next: Copy> LoadStoreSimplificationReducer<Next> {
    #[inline]
    pub unsafe fn construct<T: Copy, U: Copy, V: Copy>(this: *mut Self)
    where
        Next: Construct<V, (), (), (), (), (), (), (), (), ()>,
        T: OutputGraph,
    {
        <Next as Construct<V, (), (), (), (), (), (), (), (), ()>>::construct(this as *mut Next);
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

    #[inline]
    pub unsafe fn simplify_load_store<T: Copy, U: Copy, V: Copy, W: Copy>(
        this: *mut Self,
        base: *mut OpIndex,
        index: *mut OptionalOpIndex,
        kind: *mut LoadOpKind,
        offset: *mut i32,
        element_size_log2: *mut u8,
        allow_base_index_hoisting: bool,
    ) where
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: ReduceIfReachableShift<Word64, index::V<Word64>>
            + Resolve<Word64, usize, (), (), (), (), ()>
            + Word32Constant
            + BitcastHeapObjectToWordPtr<V, W, (), ()>
            + IntPtrConstant
            + ReduceIfReachableWordBinop<Word64, index::V<Word64>>,
    {
        if *element_size_log2 as i32 > LoadStoreSimplificationConfiguration::MAX_ELEMENT_SIZE_LOG2 {
            // DCHECK(index.valid());
            *index = OptionalOpIndex::from_op_index(
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::word_ptr_shift_left(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)),
                    ConstOrV::<Word64, usize>::from_op_index((*index).value()),
                    ConstOrV::new(*element_size_log2 as u32),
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
                *base = <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>> as BitcastHeapObjectToWordPtr<V, W, (), ()>>::bitcast_heap_object_to_word_ptr(rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)), index::V::<HeapObject>::from_op_index(*base)).base;
            }
            *offset = 0;
            // If an index is present, the element_size_log2 is changed to zero.
            // So any load follows the form *(base + offset). To simplify
            // instruction selection, both static and dynamic offsets are stored in
            // the index input.
            // As tagged loads result in modifying the offset by -1, those loads are
            // converted into raw loads (above).
            if !(*index).has_value() || (*this).matcher.match_integral_zero(index::V::from_op_index((*index).value())) {
                *index = OptionalOpIndex::from_op_index(<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>> as IntPtrConstant>::int_ptr_constant(rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)), displacement).base);
                *element_size_log2 = 0;
            } else {
                if *element_size_log2 != 0 {
                    *index = OptionalOpIndex::from_op_index(
                        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::word_ptr_shift_left(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)),
                            ConstOrV::<Word64, usize>::from_op_index((*index).value()),
                            ConstOrV::new(*element_size_log2 as u32),
                        )
                        .base,
                    );
                    *element_size_log2 = 0;
                }
                if displacement != 0 {
                    *index = OptionalOpIndex::from_op_index(
                        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::word_ptr_add(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)),
                            ConstOrV::<Word64, usize>::from_op_index((*index).value()),
                            ConstOrV::new(displacement as usize),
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

pub type LoadStoreSimplificationReducerMaglevAssertTypesReducer = LoadStoreSimplificationReducer<
    DuplicationOptimizationReducer<
        InstructionSelectionNormalizationReducer<
            EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMaglevAssertTypesReducer>>,
        >,
    >,
>;

impl<Next: Copy, T: Copy, U: Copy, V: Copy> Construct<T, U, V, (), (), (), (), (), (), ()>
    for LoadStoreSimplificationReducer<Next>
where
    Next: Construct<V, (), (), (), (), (), (), (), (), ()>,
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

impl LoadStoreSimplificationReducerDeadCodeEliminationReducer {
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
            AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer,
            List1GraphVisitor,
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
        UniformReducerAdapter::reduce_load::<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer>,
            >,
            AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer,
            GraphEmitter<StackBottom<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer, List1GraphVisitor>>,
            GraphEmitter<StackBottom<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer, List1GraphVisitor>>,
            ReducerBase<
                GraphEmitter<
                    StackBottom<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer, List1GraphVisitor>,
                >,
            >,
            AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer,
            LoadOp,
            (),
        >(
            this as *mut UniformReducerAdapter<
                ValueNumberingReducer<AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer>,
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
            AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer,
            List1GraphVisitor,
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
                AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer::get(
                    Self::asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(this),
                    base,
                ),
            )
        {
            let const_base =
                Operation::cast::<ConstantOp>(AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer::get(
                    Self::asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(this),
                    base,
                ));
            if ConstantOp::is_integral(const_base) || matches!((*const_base).kind, ConstantOpKind::Smi) {
                // It never makes sense to have a WriteBarrier for a store to a raw
                // address. We should thus be in unreachable code.
                // The instruction selector / register allocator don't handle this very
                // well, so it's easier to emit an Unreachable rather than emitting a
                // weird store that will never be executed.
                AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer::unreachable_dead_code_elimination_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(this)));
                return OpIndex::invalid();
            }
        }
        UniformReducerAdapter::reduce_store::<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer>,
            >,
            AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer,
            (),
            (),
            (),
            AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer,
            GraphEmitter<StackBottom<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer, List1GraphVisitor>>,
            GraphEmitter<StackBottom<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer, List1GraphVisitor>>,
            (),
            (),
            ReducerBase<
                GraphEmitter<
                    StackBottom<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer, List1GraphVisitor>,
                >,
            >,
        >(
            this as *mut UniformReducerAdapter<
                ValueNumberingReducer<AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer>,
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
                    AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer::int_ptr_constant(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer,
                        >(this)),
                        offset as isize,
                    ),
                );
                offset = 0;
            } else if offset != 0 {
                index = OptionalV::from_v(
                    AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer::word_ptr_add(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer,
                        >(this)),
                        ConstOrV::<Word64, usize>::from_v(index.value()),
                        ConstOrV::new(offset as usize),
                    ),
                );
                offset = 0;
            }
        }
        UniformReducerAdapter::reduce_atomic_word32_pair::<
            _,
            _,
            _,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer>,
            >,
            AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer,
            AtomicWord32PairOp,
            AtomicWord32PairOp,
            AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer,
            GraphEmitter<StackBottom<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer, List1GraphVisitor>>,
            (),
            (),
            ReducerBase<
                GraphEmitter<
                    StackBottom<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer, List1GraphVisitor>,
                >,
            >,
            AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer,
            (),
        >(
            this as *mut UniformReducerAdapter<
                ValueNumberingReducer<AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer>,
            >,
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

impl LoadStoreSimplificationReducerMaglevAssertTypesReducer {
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
        Self::simplify_load_store::<AssemblerMaglevAssertTypesReducer, List1WasmJSLoweringReducer, (), ()>(
            this,
            &raw mut base,
            &raw mut index,
            &raw mut kind,
            &raw mut offset,
            &raw mut element_size_log2,
            !kind.tagged_base_bit(),
        );
        UniformReducerAdapter::reduce_load::<
            EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMaglevAssertTypesReducer>>,
            AssemblerMaglevAssertTypesReducer,
            GraphEmitter<StackBottom<AssemblerMaglevAssertTypesReducer, List1WasmJSLoweringReducer>>,
            GraphEmitter<StackBottom<AssemblerMaglevAssertTypesReducer, List1WasmJSLoweringReducer>>,
            ReducerBase<GraphEmitter<StackBottom<AssemblerMaglevAssertTypesReducer, List1WasmJSLoweringReducer>>>,
            AssemblerMaglevAssertTypesReducer,
            LoadOp,
            (),
        >(
            this as *mut UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceMaglevAssertTypesReducer>>,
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
        Self::simplify_load_store::<AssemblerMaglevAssertTypesReducer, List1WasmJSLoweringReducer, (), ()>(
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
            let const_base = Operation::cast::<ConstantOp>(AssemblerMaglevAssertTypesReducer::get(
                Self::asm::<AssemblerMaglevAssertTypesReducer>(this),
                base,
            ));
            if ConstantOp::is_integral(const_base) || matches!((*const_base).kind, ConstantOpKind::Smi) {
                // It never makes sense to have a WriteBarrier for a store to a raw
                // address. We should thus be in unreachable code.
                // The instruction selector / register allocator don't handle this very
                // well, so it's easier to emit an Unreachable rather than emitting a
                // weird store that will never be executed.
                AssemblerOpInterfaceMaglevAssertTypesReducer::unreachable_maglev_assert_types_reducer(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMaglevAssertTypesReducer>(this)),
                );
                return OpIndex::invalid();
            }
        }
        UniformReducerAdapter::reduce_store::<
            EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMaglevAssertTypesReducer>>,
            AssemblerMaglevAssertTypesReducer,
            (),
            (),
            (),
            AssemblerMaglevAssertTypesReducer,
            GraphEmitter<StackBottom<AssemblerMaglevAssertTypesReducer, List1WasmJSLoweringReducer>>,
            GraphEmitter<StackBottom<AssemblerMaglevAssertTypesReducer, List1WasmJSLoweringReducer>>,
            (),
            (),
            ReducerBase<GraphEmitter<StackBottom<AssemblerMaglevAssertTypesReducer, List1WasmJSLoweringReducer>>>,
        >(
            this as *mut UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceMaglevAssertTypesReducer>>,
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
                index = OptionalV::from_v(AssemblerOpInterfaceMaglevAssertTypesReducer::int_ptr_constant(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMaglevAssertTypesReducer>(this)),
                    offset as isize,
                ));
                offset = 0;
            } else if offset != 0 {
                index = OptionalV::from_v(AssemblerOpInterfaceMaglevAssertTypesReducer::word_ptr_add(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMaglevAssertTypesReducer>(this)),
                    ConstOrV::<Word64, usize>::from_v(index.value()),
                    ConstOrV::new(offset as usize),
                ));
                offset = 0;
            }
        }
        UniformReducerAdapter::reduce_atomic_word32_pair::<
            _,
            _,
            _,
            EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMaglevAssertTypesReducer>>,
            AssemblerMaglevAssertTypesReducer,
            AtomicWord32PairOp,
            AtomicWord32PairOp,
            AssemblerMaglevAssertTypesReducer,
            GraphEmitter<StackBottom<AssemblerMaglevAssertTypesReducer, List1WasmJSLoweringReducer>>,
            (),
            (),
            ReducerBase<GraphEmitter<StackBottom<AssemblerMaglevAssertTypesReducer, List1WasmJSLoweringReducer>>>,
            AssemblerMaglevAssertTypesReducer,
            (),
        >(
            this as *mut UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceMaglevAssertTypesReducer>>,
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

impl
    LoadStoreSimplificationReducer<
        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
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
            AssemblerBlockInstrumentationReducer,
            List1,
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
            BlockInstrumentationReducer,
        >(
            this,
            &raw mut base,
            &raw mut index,
            &raw mut kind,
            &raw mut offset,
            &raw mut element_size_log2,
            !kind.tagged_base_bit(),
        );
        UniformReducerAdapter::reduce_load::<
            EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            AssemblerBlockInstrumentationReducer,
            GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>,
            GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>,
            ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>,
            AssemblerBlockInstrumentationReducer,
            LoadOp,
            (),
        >(
            this as *mut UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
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
            AssemblerBlockInstrumentationReducer,
            List1,
            LoadStoreSimplificationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            >,
            BlockInstrumentationReducer,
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
            && Operation::is::<{ OPERATION_T_OPCODE as u8 }>(AssemblerBlockInstrumentationReducer::get(
                Self::asm::<AssemblerBlockInstrumentationReducer>(this),
                base,
            ))
        {
            let const_base = Operation::cast::<ConstantOp>(AssemblerBlockInstrumentationReducer::get(
                Self::asm::<AssemblerBlockInstrumentationReducer>(this),
                base,
            ));
            if ConstantOp::is_integral(const_base) || matches!((*const_base).kind, ConstantOpKind::Smi) {
                // It never makes sense to have a WriteBarrier for a store to a raw
                // address. We should thus be in unreachable code.
                // The instruction selector / register allocator don't handle this very
                // well, so it's easier to emit an Unreachable rather than emitting a
                // weird store that will never be executed.
                AssemblerOpInterfaceBlockInstrumentationReducer::unreachable::<
                    LoadStoreSimplificationReducer<
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
                    >,
                    BlockInstrumentationReducer,
                    _,
                    _,
                    _,
                    _,
                    _,
                >(rt::base_after::<AssemblerData, _, _>(Self::asm::<
                    AssemblerBlockInstrumentationReducer,
                >(this)));
                return OpIndex::invalid();
            }
        }
        UniformReducerAdapter::reduce_store::<
            EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            AssemblerBlockInstrumentationReducer,
            (),
            (),
            (),
            AssemblerBlockInstrumentationReducer,
            GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>,
            GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>,
            (),
            (),
            ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>,
        >(
            this as *mut UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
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
                    AssemblerOpInterfaceBlockInstrumentationReducer::int_ptr_constant_load_store_simplification_reducer(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerBlockInstrumentationReducer>(this)),
                        offset as isize,
                    ),
                );
                offset = 0;
            } else if offset != 0 {
                index = OptionalV::from_v(AssemblerOpInterfaceBlockInstrumentationReducer::word_ptr_add(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerBlockInstrumentationReducer>(this)),
                    ConstOrV::<Word64, usize>::from_v(index.value()),
                    ConstOrV::new(offset as usize),
                ));
                offset = 0;
            }
        }
        UniformReducerAdapter::reduce_atomic_word32_pair::<
            _,
            _,
            _,
            EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
            AssemblerBlockInstrumentationReducer,
            AtomicWord32PairOp,
            AtomicWord32PairOp,
            AssemblerBlockInstrumentationReducer,
            GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>,
            (),
            (),
            ReducerBase<GraphEmitter<StackBottom<AssemblerBlockInstrumentationReducer, List1>>>,
            AssemblerBlockInstrumentationReducer,
            (),
        >(
            this as *mut UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceBlockInstrumentationReducer>>,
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
            AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
            List1ReducerBase,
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
        UniformReducerAdapter::reduce_load::<
            EmitProjectionReducer<
                AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
            >,
            (),
            (),
            (),
            (),
            AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
            LoadOp,
            (),
        >(
            this as *mut UniformReducerAdapter<
                AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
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
            AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
            List1ReducerBase,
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
                AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer::get(
                    Self::asm::<AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>(this),
                    base,
                ),
            )
        {
            let const_base = Operation::cast::<ConstantOp>(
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
                AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer::unreachable::<
                    AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
                    EmitProjectionReducer<
                        AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
                    >,
                    AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
                    UnreachableOp,
                    (),
                    (),
                    (),
                >(rt::base_after::<AssemblerData, _, _>(Self::asm::<
                    AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
                >(this)));
                return OpIndex::invalid();
            }
        }
        UniformReducerAdapter::reduce_store::<
            EmitProjectionReducer<
                AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
            >,
            AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            this as *mut UniformReducerAdapter<
                AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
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
                index = OptionalV::from_v(AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer::int_ptr_constant(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>(this)), offset as isize));
                offset = 0;
            } else if offset != 0 {
                index = OptionalV::from_v(AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer::word_ptr_add(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>(this)), ConstOrV::<Word64, usize>::from_v(index.value()), ConstOrV::new(offset as usize)));
                offset = 0;
            }
        }
        UniformReducerAdapter::reduce_atomic_word32_pair::<
            _,
            _,
            _,
            EmitProjectionReducer<
                AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
            >,
            AssemblerLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
            AtomicWord32PairOp,
            AtomicWord32PairOp,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
        >(
            this as *mut UniformReducerAdapter<
                AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
            >,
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

rt::forward!(LoadStoreSimplificationReducerDeadCodeEliminationReducer as ReduceLoadWithBase: reduce_load(this: *mut Self, base: OpIndex, index: OptionalOpIndex, kind: LoadOpKind, loaded_rep: MemoryRepresentation, result_rep: RegisterRepresentation, offset: i32, element_size_log2: u8) -> OpIndex = Self::reduce_load);
rt::forward!(LoadStoreSimplificationReducerMaglevAssertTypesReducer as ReduceLoadWithBase: reduce_load(this: *mut Self, base: OpIndex, index: OptionalOpIndex, kind: LoadOpKind, loaded_rep: MemoryRepresentation, result_rep: RegisterRepresentation, offset: i32, element_size_log2: u8) -> OpIndex = Self::reduce_load);
#[cfg(feature = "unittests")]
rt::forward!(LoadStoreSimplificationReducer<EmitProjectionReducer<AssemblerOpInterfaceLoadStoreSimplificationReducerGraphVisitor>> as ReduceLoad<(), ()>: reduce_load(this: *mut Self, base: OpIndex, index: OptionalOpIndex, kind: LoadOpKind, loaded_rep: MemoryRepresentation, result_rep: RegisterRepresentation, offset: i32, element_size_log2: u8) -> OpIndex = Self::reduce_load);
#[cfg(feature = "unittests")]
rt::forward!(LoadStoreSimplificationReducer<EmitProjectionReducer<AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer>> as ReduceLoad<(), ()>: reduce_load(this: *mut Self, base: OpIndex, index: OptionalOpIndex, kind: LoadOpKind, loaded_rep: MemoryRepresentation, result_rep: RegisterRepresentation, offset: i32, element_size_log2: u8) -> OpIndex = Self::reduce_load);
rt::forward!(LoadStoreSimplificationReducer<InstructionSelectionNormalizationReducer<EmitProjectionReducer<AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>>> as ReduceLoad<(), ()>: reduce_load(this: *mut Self, base: OpIndex, index: OptionalOpIndex, kind: LoadOpKind, loaded_rep: MemoryRepresentation, result_rep: RegisterRepresentation, offset: i32, element_size_log2: u8) -> OpIndex = Self::reduce_load);
#[cfg(feature = "unittests")]
rt::forward!(LoadStoreSimplificationReducer<InstructionSelectionNormalizationReducer<EmitProjectionReducer<AssemblerOpInterfaceInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>>> as ReduceLoad<(), ()>: reduce_load(this: *mut Self, base: OpIndex, index: OptionalOpIndex, kind: LoadOpKind, loaded_rep: MemoryRepresentation, result_rep: RegisterRepresentation, offset: i32, element_size_log2: u8) -> OpIndex = Self::reduce_load);
rt::forward!(LoadStoreSimplificationReducerDeadCodeEliminationReducer as ReduceStoreWithBase: reduce_store(this: *mut Self, base: OpIndex, index: OptionalOpIndex, value: OpIndex, kind: LoadOpKind, stored_rep: MemoryRepresentation, write_barrier: WriteBarrierKind, memory_order: optional<u8>, offset: i32, element_size_log2: u8, maybe_initializing_or_transitioning: bool, maybe_trusted_pointer_tag: TrustedPointerTag) -> OpIndex = Self::reduce_store);
rt::forward!(LoadStoreSimplificationReducerMaglevAssertTypesReducer as ReduceStoreWithBase: reduce_store(this: *mut Self, base: OpIndex, index: OptionalOpIndex, value: OpIndex, kind: LoadOpKind, stored_rep: MemoryRepresentation, write_barrier: WriteBarrierKind, memory_order: optional<u8>, offset: i32, element_size_log2: u8, maybe_initializing_or_transitioning: bool, maybe_trusted_pointer_tag: TrustedPointerTag) -> OpIndex = Self::reduce_store);
#[cfg(feature = "unittests")]
rt::forward!(LoadStoreSimplificationReducer<EmitProjectionReducer<AssemblerOpInterfaceLoadStoreSimplificationReducerGraphVisitor>> as ReduceStore<OpIndex, (), ()>: reduce_store(this: *mut Self, base: OpIndex, index: OptionalOpIndex, value: OpIndex, kind: LoadOpKind, stored_rep: MemoryRepresentation, write_barrier: WriteBarrierKind, memory_order: optional<u8>, offset: i32, element_size_log2: u8, maybe_initializing_or_transitioning: bool, maybe_trusted_pointer_tag: TrustedPointerTag) -> OpIndex = Self::reduce_store);
#[cfg(feature = "unittests")]
rt::forward!(LoadStoreSimplificationReducer<EmitProjectionReducer<AssemblerOpInterfaceLoadStoreSimplificationReducerEmitProjectionReducer>> as assembler::ReduceStoreWithBase: reduce_store(this: *mut Self, base: OpIndex, index: OptionalOpIndex, value: OpIndex, kind: LoadOpKind, stored_rep: MemoryRepresentation, write_barrier: WriteBarrierKind, memory_order: optional<u8>, offset: i32, element_size_log2: u8, maybe_initializing_or_transitioning: bool, maybe_trusted_pointer_tag: TrustedPointerTag) -> OpIndex = Self::reduce_store);
rt::forward!(LoadStoreSimplificationReducer<InstructionSelectionNormalizationReducer<EmitProjectionReducer<AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>>> as ReduceStore<OpIndex, (), ()>: reduce_store(this: *mut Self, base: OpIndex, index: OptionalOpIndex, value: OpIndex, kind: LoadOpKind, stored_rep: MemoryRepresentation, write_barrier: WriteBarrierKind, memory_order: optional<u8>, offset: i32, element_size_log2: u8, maybe_initializing_or_transitioning: bool, maybe_trusted_pointer_tag: TrustedPointerTag) -> OpIndex = Self::reduce_store);
#[cfg(feature = "unittests")]
rt::forward!(LoadStoreSimplificationReducer<InstructionSelectionNormalizationReducer<EmitProjectionReducer<AssemblerOpInterfaceInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>>> as assembler::ReduceStoreWithBase: reduce_store(this: *mut Self, base: OpIndex, index: OptionalOpIndex, value: OpIndex, kind: LoadOpKind, stored_rep: MemoryRepresentation, write_barrier: WriteBarrierKind, memory_order: optional<u8>, offset: i32, element_size_log2: u8, maybe_initializing_or_transitioning: bool, maybe_trusted_pointer_tag: TrustedPointerTag) -> OpIndex = Self::reduce_store);
rt::forward!(LoadStoreSimplificationReducerDeadCodeEliminationReducer as ReduceAtomicWord32PairWithBase: reduce_atomic_word32_pair(this: *mut Self, base: V<Word64>, index: OptionalV<Word64>, value_low: OptionalV<Word32>, value_high: OptionalV<Word32>, expected_low: OptionalV<Word32>, expected_high: OptionalV<Word32>, kind: AtomicWord32PairOpKind, offset: i32) -> OpIndex = Self::reduce_atomic_word32_pair);
rt::forward!(LoadStoreSimplificationReducerMaglevAssertTypesReducer as ReduceAtomicWord32PairWithBase: reduce_atomic_word32_pair(this: *mut Self, base: V<Word64>, index: OptionalV<Word64>, value_low: OptionalV<Word32>, value_high: OptionalV<Word32>, expected_low: OptionalV<Word32>, expected_high: OptionalV<Word32>, kind: AtomicWord32PairOpKind, offset: i32) -> OpIndex = Self::reduce_atomic_word32_pair);
#[cfg(feature = "unittests")]
rt::forward!(LoadStoreSimplificationReducer<EmitProjectionReducer<AssemblerOpInterfaceLoadStoreSimplificationReducerGraphVisitor>> as ReduceAtomicWord32Pair: reduce_atomic_word32_pair(this: *mut Self, base: V<Word64>, index: OptionalV<Word64>, value_low: OptionalV<Word32>, value_high: OptionalV<Word32>, expected_low: OptionalV<Word32>, expected_high: OptionalV<Word32>, kind: AtomicWord32PairOpKind, offset: i32) -> OpIndex = Self::reduce_atomic_word32_pair);
rt::forward!(LoadStoreSimplificationReducer<InstructionSelectionNormalizationReducer<EmitProjectionReducer<AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer>>> as ReduceAtomicWord32Pair: reduce_atomic_word32_pair(this: *mut Self, base: V<Word64>, index: OptionalV<Word64>, value_low: OptionalV<Word32>, value_high: OptionalV<Word32>, expected_low: OptionalV<Word32>, expected_high: OptionalV<Word32>, kind: AtomicWord32PairOpKind, offset: i32) -> OpIndex = Self::reduce_atomic_word32_pair);
