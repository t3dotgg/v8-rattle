// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/load-store-simplification-reducer.h

use crate::include::v8_internal::kHeapObjectTag;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerOpInterface, Assembler_GraphVisitor_46d9, Assembler_GraphVisitor_81c9,
    Assembler_GraphVisitor_a18e, Assembler_GraphVisitor_e513, EmitProjectionReducer, EmitProjectionReducer_1d91,
    GraphEmitter, GraphEmitter_002e, GraphEmitter_2ebf, GraphEmitter_9ba4, GraphEmitter_e6c1, ReducerBase, StackBottom,
};
use crate::src::compiler::turboshaft::duplication_optimization_reducer::{
    DuplicationOptimizationReducer, DuplicationOptimizationReducer_4b8e, DuplicationOptimizationReducer_926a,
};
use crate::src::compiler::turboshaft::index::{
    Any, ConstOrV_Word32_u32, ConstOrV_Word64_usize, OpIndex, OptionalOpIndex, OptionalV, V, WordWithBits,
};
use crate::src::compiler::turboshaft::instruction_selection_normalization_reducer::InstructionSelectionNormalizationReducer;
use crate::src::compiler::turboshaft::operation_matcher::OperationMatcher;
use crate::src::compiler::turboshaft::operations::{
    AtomicWord32PairOp_Kind, ConstantOp, LoadOp_Kind, Operation, atomic_word32_pair_op_kind, constant_op_kind, opcode_,
};
use crate::src::compiler::turboshaft::representations::{MemoryRepresentation, RegisterRepresentation};
use crate::src::compiler::turboshaft::uniform_reducer_adapter::{UniformReducerAdapter, UniformReducerAdapter_3421};
use crate::src::compiler::turboshaft::value_numbering_reducer::{
    ValueNumberingReducer, ValueNumberingReducer_584f, ValueNumberingReducer_5f26, ValueNumberingReducer_d617,
};
use crate::src::compiler::write_barrier_kind::{WriteBarrierKind, kNoWriteBarrier};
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
    pub const kMinOffset: i32 = i32::MIN + 1;

    pub const kMaxOffset: i32 = i32::MAX;

    /// Turboshaft's loads and stores follow the pattern of
    /// *(base + index * element_size_log2 + displacement), but architectures
    /// typically support only a limited `element_size_log2`.
    pub const kMaxElementSizeLog2: i32 = 3;
}

/// This reducer simplifies Turboshaft's "complex" loads and stores into
/// simplified ones that are supported on the given target architecture.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadStoreSimplificationReducer<Next> {
    pub base: Next,
    pub matcher_: OperationMatcher,
}

impl LoadStoreSimplificationReducer<DuplicationOptimizationReducer_926a> {
    #[inline]
    pub unsafe fn turboshaft_ctor_3aa2b(this: *mut Self) {
        DuplicationOptimizationReducer_926a::turboshaft_ctor_b3d66(this as *mut DuplicationOptimizationReducer_926a);
        (*this).matcher_ = OperationMatcher::new(Assembler_GraphVisitor_81c9::output_graph(Self::Asm::<
            Assembler_GraphVisitor_81c9,
        >(this)));
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceLoad_OpIndex_OptionalOpIndex_Kind_MemoryRepresentati_27435(
        this: *mut Self,
        mut base: OpIndex,
        mut index: OptionalOpIndex,
        mut kind: LoadOp_Kind,
        loaded_rep: MemoryRepresentation,
        result_rep: RegisterRepresentation,
        mut offset: i32,
        mut element_size_log2: u8,
    ) -> OpIndex {
        Self::turboshaft_SimplifyLoadStore_OpIndex_ref_OptionalOpIndex_ref_Kind_ref_i32_re_ef37c(
            this,
            &raw mut base,
            &raw mut index,
            &raw mut kind,
            &raw mut offset,
            &raw mut element_size_log2,
            !kind.tagged_base(),
        );
        UniformReducerAdapter::<ValueNumberingReducer_584f>::ReduceLoad_OpIndex_20c8(
            this as *mut UniformReducerAdapter<ValueNumberingReducer_584f>,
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
    pub unsafe fn turboshaft_ReduceStore_OpIndex_OptionalOpIndex_OpIndex_Kind_MemoryRepr_f0479(
        this: *mut Self,
        mut base: OpIndex,
        mut index: OptionalOpIndex,
        value: OpIndex,
        mut kind: LoadOp_Kind,
        stored_rep: MemoryRepresentation,
        write_barrier: WriteBarrierKind,
        memory_order: __Cr_optional_15d95<u8>,
        mut offset: i32,
        mut element_size_log2: u8,
        maybe_initializing_or_transitioning: bool,
        maybe_trusted_pointer_tag: TrustedPointerTag,
    ) -> OpIndex {
        Self::turboshaft_SimplifyLoadStore_OpIndex_ref_OptionalOpIndex_ref_Kind_ref_i32_re_ef37c(
            this,
            &raw mut base,
            &raw mut index,
            &raw mut kind,
            &raw mut offset,
            &raw mut element_size_log2,
            write_barrier == kNoWriteBarrier && !kind.tagged_base(),
        );
        if write_barrier != kNoWriteBarrier
            && !index.has_value()
            && Operation::turboshaft_Is_const_1005_d8ecd::<{ opcode_ }>(Assembler_GraphVisitor_81c9::Get(
                Self::Asm::<Assembler_GraphVisitor_81c9>(this),
                base,
            ))
        {
            let const_base = Operation::Cast_const::<ConstantOp>(Assembler_GraphVisitor_81c9::Get(
                Self::Asm::<Assembler_GraphVisitor_81c9>(this),
                base,
            ));
            if ConstantOp::IsIntegral(const_base) || (*const_base).kind == constant_op_kind::kSmi {
                // It never makes sense to have a WriteBarrier for a store to a raw
                // address. We should thus be in unreachable code.
                // The instruction selector / register allocator don't handle this very
                // well, so it's easier to emit an Unreachable rather than emitting a
                // weird store that will never be executed.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_002e>>::turboshaft_Unreachable_8de5d(
                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_81c9>(this))
                        .base_GraphVisitor_0735
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            }
        }
        UniformReducerAdapter::<ValueNumberingReducer_584f>::ReduceStore_OpIndex_8cf7(
            this as *mut UniformReducerAdapter<ValueNumberingReducer_584f>,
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
    pub unsafe fn turboshaft_ReduceAtomicWord32Pair_V_Word64_OptionalV_Word64_OptionalV_Word32_Opti_1aa5c(
        this: *mut Self,
        base: V<WordWithBits<64>>,
        mut index: OptionalV<WordWithBits<64>>,
        value_low: OptionalV<WordWithBits<32>>,
        value_high: OptionalV<WordWithBits<32>>,
        expected_low: OptionalV<WordWithBits<32>>,
        expected_high: OptionalV<WordWithBits<32>>,
        kind: AtomicWord32PairOp_Kind,
        mut offset: i32,
    ) -> OpIndex {
        if kind == atomic_word32_pair_op_kind::kStore || kind == atomic_word32_pair_op_kind::kLoad {
            if !index.base.base.valid() {
                index = OptionalV::<WordWithBits<64>>::new_T::<WordWithBits<64>>(AssemblerOpInterface::<
                    ReducerBase<GraphEmitter_002e>,
                >::turboshaft_IntPtrConstant_isize_dcd0d(
                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_81c9>(this))
                        .base_GraphVisitor_0735
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    offset as isize,
                ));
                offset = 0;
            } else if offset != 0 {
                index = OptionalV::<WordWithBits<64>>::new_T::<WordWithBits<64>>(AssemblerOpInterface::<ReducerBase<GraphEmitter_002e>>::turboshaft_WordPtrAdd_ConstOrV_Word64_usize_ConstOrV_Word64_usize_90e6e(&raw mut (*Self::Asm::<Assembler_GraphVisitor_81c9>(this)).base_GraphVisitor_0735.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(index.value()), ConstOrV_Word64_usize::new(offset as usize)));
                offset = 0;
            }
        }
        UniformReducerAdapter::<ValueNumberingReducer_584f>::ReduceAtomicWord32Pair_V_Word64_4e06(
            this as *mut UniformReducerAdapter<ValueNumberingReducer_584f>,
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
    pub unsafe fn turboshaft_SimplifyLoadStore_OpIndex_ref_OptionalOpIndex_ref_Kind_ref_i32_re_ef37c(
        this: *mut Self,
        base: *mut OpIndex,
        index: *mut OptionalOpIndex,
        kind: *mut LoadOp_Kind,
        offset: *mut i32,
        element_size_log2: *mut u8,
        allow_base_index_hoisting: bool,
    ) {
        if *element_size_log2 as i32 > LoadStoreSimplificationConfiguration::kMaxElementSizeLog2 {
            *index = OptionalOpIndex::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_002e>>::turboshaft_WordPtrShiftLeft_ConstOrV_Word64_usize_ConstOrV_Word32_u32_cd38d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_81c9>(this)).base_GraphVisitor_0735.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915((*index).value()), ConstOrV_Word32_u32::new(*element_size_log2 as u32)).base);
            *element_size_log2 = 0;
        }
        if !Self::CanEncodeOffset(this, *offset, (*kind).tagged_base()) {
            let mut displacement = *offset as isize;
            if (*kind).tagged_base() {
                (*kind).set_tagged_base(false);
                displacement = displacement.wrapping_sub(kHeapObjectTag as isize);
                *base = AssemblerOpInterface::<ReducerBase<GraphEmitter_002e>>::turboshaft_BitcastHeapObjectToWordPtr_V_HeapObject_9a466(&raw mut (*Self::Asm::<Assembler_GraphVisitor_81c9>(this)).base_GraphVisitor_0735.base.base.base.base.base.base.base.base.base.base.base.base.base.base, V::<HeapObject>::new_OpIndex(*base)).base;
            }
            *offset = 0;
            // If an index is present, the element_size_log2 is changed to zero.
            // So any load follows the form *(base + offset). To simplify
            // instruction selection, both static and dynamic offsets are stored in
            // the index input.
            // As tagged loads result in modifying the offset by -1, those loads are
            // converted into raw loads (above).
            if !(*index).has_value() || (*this).matcher_.MatchIntegralZero(V::<Any>::new_OpIndex((*index).value())) {
                *index = OptionalOpIndex::new_OpIndex(
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_002e>>::turboshaft_IntPtrConstant_isize_dcd0d(
                        &raw mut (*Self::Asm::<Assembler_GraphVisitor_81c9>(this))
                            .base_GraphVisitor_0735
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        displacement,
                    )
                    .base,
                );
                *element_size_log2 = 0;
            } else {
                if *element_size_log2 != 0 {
                    *index = OptionalOpIndex::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_002e>>::turboshaft_WordPtrShiftLeft_ConstOrV_Word64_usize_ConstOrV_Word32_u32_cd38d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_81c9>(this)).base_GraphVisitor_0735.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915((*index).value()), ConstOrV_Word32_u32::new(*element_size_log2 as u32)).base);
                    *element_size_log2 = 0;
                }
                if displacement != 0 {
                    *index = OptionalOpIndex::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_002e>>::turboshaft_WordPtrAdd_ConstOrV_Word64_usize_ConstOrV_Word64_usize_90e6e(&raw mut (*Self::Asm::<Assembler_GraphVisitor_81c9>(this)).base_GraphVisitor_0735.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915((*index).value()), ConstOrV_Word64_usize::new(displacement as usize)).base);
                }
            }
        }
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
    pub unsafe fn turboshaft_dtor_6fc57(this: *mut Self) {
        DuplicationOptimizationReducer::<
            InstructionSelectionNormalizationReducer<
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
                >,
            >,
        >::turboshaft_dtor_fd7c5(
            this as *mut DuplicationOptimizationReducer<
                InstructionSelectionNormalizationReducer<
                    EmitProjectionReducer<
                        ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
                    >,
                >,
            >,
        );
    }
}

impl LoadStoreSimplificationReducer<DuplicationOptimizationReducer_4b8e> {
    #[inline]
    pub unsafe fn turboshaft_ctor_cb315(this: *mut Self) {
        DuplicationOptimizationReducer_4b8e::turboshaft_ctor_07601(this as *mut DuplicationOptimizationReducer_4b8e);
        (*this).matcher_ = OperationMatcher::new(Assembler_GraphVisitor_46d9::output_graph(Self::Asm::<
            Assembler_GraphVisitor_46d9,
        >(this)));
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceLoad_OpIndex_OptionalOpIndex_Kind_MemoryRepresentati_3adde(
        this: *mut Self,
        mut base: OpIndex,
        mut index: OptionalOpIndex,
        mut kind: LoadOp_Kind,
        loaded_rep: MemoryRepresentation,
        result_rep: RegisterRepresentation,
        mut offset: i32,
        mut element_size_log2: u8,
    ) -> OpIndex {
        Self::turboshaft_SimplifyLoadStore_OpIndex_ref_OptionalOpIndex_ref_Kind_ref_i32_re_7c8b1(
            this,
            &raw mut base,
            &raw mut index,
            &raw mut kind,
            &raw mut offset,
            &raw mut element_size_log2,
            !kind.tagged_base(),
        );
        UniformReducerAdapter::<ValueNumberingReducer_5f26>::ReduceLoad_OpIndex_b433(
            this as *mut UniformReducerAdapter<ValueNumberingReducer_5f26>,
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
    pub unsafe fn turboshaft_ReduceStore_OpIndex_OptionalOpIndex_OpIndex_Kind_MemoryRepr_adf71(
        this: *mut Self,
        mut base: OpIndex,
        mut index: OptionalOpIndex,
        value: OpIndex,
        mut kind: LoadOp_Kind,
        stored_rep: MemoryRepresentation,
        write_barrier: WriteBarrierKind,
        memory_order: __Cr_optional_15d95<u8>,
        mut offset: i32,
        mut element_size_log2: u8,
        maybe_initializing_or_transitioning: bool,
        maybe_trusted_pointer_tag: TrustedPointerTag,
    ) -> OpIndex {
        Self::turboshaft_SimplifyLoadStore_OpIndex_ref_OptionalOpIndex_ref_Kind_ref_i32_re_7c8b1(
            this,
            &raw mut base,
            &raw mut index,
            &raw mut kind,
            &raw mut offset,
            &raw mut element_size_log2,
            write_barrier == kNoWriteBarrier && !kind.tagged_base(),
        );
        if write_barrier != kNoWriteBarrier
            && !index.has_value()
            && Operation::turboshaft_Is_const_1005_d8ecd::<{ opcode_ }>(Assembler_GraphVisitor_46d9::Get(
                Self::Asm::<Assembler_GraphVisitor_46d9>(this),
                base,
            ))
        {
            let const_base = Operation::Cast_const::<ConstantOp>(Assembler_GraphVisitor_46d9::Get(
                Self::Asm::<Assembler_GraphVisitor_46d9>(this),
                base,
            ));
            if ConstantOp::IsIntegral(const_base) || (*const_base).kind == constant_op_kind::kSmi {
                // It never makes sense to have a WriteBarrier for a store to a raw
                // address. We should thus be in unreachable code.
                // The instruction selector / register allocator don't handle this very
                // well, so it's easier to emit an Unreachable rather than emitting a
                // weird store that will never be executed.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_2ebf>>::turboshaft_Unreachable_1fc23(
                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_46d9>(this))
                        .base_GraphVisitor_d752
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            }
        }
        UniformReducerAdapter::<ValueNumberingReducer_5f26>::ReduceStore_OpIndex_4c6d(
            this as *mut UniformReducerAdapter<ValueNumberingReducer_5f26>,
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
    pub unsafe fn turboshaft_ReduceAtomicWord32Pair_V_Word64_OptionalV_Word64_OptionalV_Word32_Opti_799f3(
        this: *mut Self,
        base: V<WordWithBits<64>>,
        mut index: OptionalV<WordWithBits<64>>,
        value_low: OptionalV<WordWithBits<32>>,
        value_high: OptionalV<WordWithBits<32>>,
        expected_low: OptionalV<WordWithBits<32>>,
        expected_high: OptionalV<WordWithBits<32>>,
        kind: AtomicWord32PairOp_Kind,
        mut offset: i32,
    ) -> OpIndex {
        if kind == atomic_word32_pair_op_kind::kStore || kind == atomic_word32_pair_op_kind::kLoad {
            if !index.base.base.valid() {
                index = OptionalV::<WordWithBits<64>>::new_T::<WordWithBits<64>>(AssemblerOpInterface::<
                    ReducerBase<GraphEmitter_2ebf>,
                >::turboshaft_IntPtrConstant_isize_80c64(
                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_46d9>(this))
                        .base_GraphVisitor_d752
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    offset as isize,
                ));
                offset = 0;
            } else if offset != 0 {
                index = OptionalV::<WordWithBits<64>>::new_T::<WordWithBits<64>>(AssemblerOpInterface::<ReducerBase<GraphEmitter_2ebf>>::turboshaft_WordPtrAdd_ConstOrV_Word64_usize_ConstOrV_Word64_usize_67f9d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_46d9>(this)).base_GraphVisitor_d752.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(index.value()), ConstOrV_Word64_usize::new(offset as usize)));
                offset = 0;
            }
        }
        UniformReducerAdapter::<ValueNumberingReducer_5f26>::ReduceAtomicWord32Pair_V_Word64_8ca6(
            this as *mut UniformReducerAdapter<ValueNumberingReducer_5f26>,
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
    pub unsafe fn turboshaft_SimplifyLoadStore_OpIndex_ref_OptionalOpIndex_ref_Kind_ref_i32_re_7c8b1(
        this: *mut Self,
        base: *mut OpIndex,
        index: *mut OptionalOpIndex,
        kind: *mut LoadOp_Kind,
        offset: *mut i32,
        element_size_log2: *mut u8,
        allow_base_index_hoisting: bool,
    ) {
        if *element_size_log2 as i32 > LoadStoreSimplificationConfiguration::kMaxElementSizeLog2 {
            *index = OptionalOpIndex::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_2ebf>>::turboshaft_WordPtrShiftLeft_ConstOrV_Word64_usize_ConstOrV_Word32_u32_e5512(&raw mut (*Self::Asm::<Assembler_GraphVisitor_46d9>(this)).base_GraphVisitor_d752.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915((*index).value()), ConstOrV_Word32_u32::new(*element_size_log2 as u32)).base);
            *element_size_log2 = 0;
        }
        if !Self::CanEncodeOffset(this, *offset, (*kind).tagged_base()) {
            let mut displacement = *offset as isize;
            if (*kind).tagged_base() {
                (*kind).set_tagged_base(false);
                displacement = displacement.wrapping_sub(kHeapObjectTag as isize);
                *base = AssemblerOpInterface::<ReducerBase<GraphEmitter_2ebf>>::turboshaft_BitcastHeapObjectToWordPtr_V_HeapObject_c944b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_46d9>(this)).base_GraphVisitor_d752.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, V::<HeapObject>::new_OpIndex(*base)).base;
            }
            *offset = 0;
            // If an index is present, the element_size_log2 is changed to zero.
            // So any load follows the form *(base + offset). To simplify
            // instruction selection, both static and dynamic offsets are stored in
            // the index input.
            // As tagged loads result in modifying the offset by -1, those loads are
            // converted into raw loads (above).
            if !(*index).has_value() || (*this).matcher_.MatchIntegralZero(V::<Any>::new_OpIndex((*index).value())) {
                *index = OptionalOpIndex::new_OpIndex(
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_2ebf>>::turboshaft_IntPtrConstant_isize_80c64(
                        &raw mut (*Self::Asm::<Assembler_GraphVisitor_46d9>(this))
                            .base_GraphVisitor_d752
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        displacement,
                    )
                    .base,
                );
                *element_size_log2 = 0;
            } else {
                if *element_size_log2 != 0 {
                    *index = OptionalOpIndex::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_2ebf>>::turboshaft_WordPtrShiftLeft_ConstOrV_Word64_usize_ConstOrV_Word32_u32_e5512(&raw mut (*Self::Asm::<Assembler_GraphVisitor_46d9>(this)).base_GraphVisitor_d752.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915((*index).value()), ConstOrV_Word32_u32::new(*element_size_log2 as u32)).base);
                    *element_size_log2 = 0;
                }
                if displacement != 0 {
                    *index = OptionalOpIndex::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_2ebf>>::turboshaft_WordPtrAdd_ConstOrV_Word64_usize_ConstOrV_Word64_usize_67f9d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_46d9>(this)).base_GraphVisitor_d752.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915((*index).value()), ConstOrV_Word64_usize::new(displacement as usize)).base);
                }
            }
        }
    }
}

impl<T: Copy, U: Copy>
    LoadStoreSimplificationReducer<
        EmitProjectionReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
    >
{
    #[inline]
    pub unsafe fn turboshaft_dtor_8b563(this: *mut Self) {
        EmitProjectionReducer::<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>::turboshaft_dtor_1f635(this as *mut EmitProjectionReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>);
    }
}

impl LoadStoreSimplificationReducer<EmitProjectionReducer<ValueNumberingReducer_d617>> {
    #[inline]
    pub unsafe fn turboshaft_ctor_fe7de(this: *mut Self) {
        EmitProjectionReducer::<ValueNumberingReducer_d617>::turboshaft_ctor_4fa05(
            this as *mut EmitProjectionReducer<ValueNumberingReducer_d617>,
        );
        (*this).matcher_ = OperationMatcher::new(Assembler_GraphVisitor_a18e::output_graph(Self::Asm::<
            Assembler_GraphVisitor_a18e,
        >(this)));
    }

    #[inline]
    pub unsafe fn turboshaft_dtor_6efc4(this: *mut Self) {
        EmitProjectionReducer::<ValueNumberingReducer_d617>::turboshaft_dtor_73c71(
            this as *mut EmitProjectionReducer<ValueNumberingReducer_d617>,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceLoad_OpIndex_OptionalOpIndex_Kind_MemoryRepresentati_7cdf5(
        this: *mut Self,
        mut base: OpIndex,
        mut index: OptionalOpIndex,
        mut kind: LoadOp_Kind,
        loaded_rep: MemoryRepresentation,
        result_rep: RegisterRepresentation,
        mut offset: i32,
        mut element_size_log2: u8,
    ) -> OpIndex {
        Self::turboshaft_SimplifyLoadStore_OpIndex_ref_OptionalOpIndex_ref_Kind_ref_i32_re_bfccb(
            this,
            &raw mut base,
            &raw mut index,
            &raw mut kind,
            &raw mut offset,
            &raw mut element_size_log2,
            !kind.tagged_base(),
        );
        UniformReducerAdapter::<ValueNumberingReducer_d617>::ReduceLoad_OpIndex_1916(
            this as *mut UniformReducerAdapter<ValueNumberingReducer_d617>,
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
    pub unsafe fn turboshaft_ReduceStore_OpIndex_OptionalOpIndex_OpIndex_Kind_MemoryRepr_0de75(
        this: *mut Self,
        mut base: OpIndex,
        mut index: OptionalOpIndex,
        value: OpIndex,
        mut kind: LoadOp_Kind,
        stored_rep: MemoryRepresentation,
        write_barrier: WriteBarrierKind,
        memory_order: __Cr_optional_15d95<u8>,
        mut offset: i32,
        mut element_size_log2: u8,
        maybe_initializing_or_transitioning: bool,
        maybe_trusted_pointer_tag: TrustedPointerTag,
    ) -> OpIndex {
        Self::turboshaft_SimplifyLoadStore_OpIndex_ref_OptionalOpIndex_ref_Kind_ref_i32_re_bfccb(
            this,
            &raw mut base,
            &raw mut index,
            &raw mut kind,
            &raw mut offset,
            &raw mut element_size_log2,
            write_barrier == kNoWriteBarrier && !kind.tagged_base(),
        );
        if write_barrier != kNoWriteBarrier
            && !index.has_value()
            && Operation::turboshaft_Is_const_1005_d8ecd::<{ opcode_ }>(Assembler_GraphVisitor_a18e::Get(
                Self::Asm::<Assembler_GraphVisitor_a18e>(this),
                base,
            ))
        {
            let const_base = Operation::Cast_const::<ConstantOp>(Assembler_GraphVisitor_a18e::Get(
                Self::Asm::<Assembler_GraphVisitor_a18e>(this),
                base,
            ));
            if ConstantOp::IsIntegral(const_base) || (*const_base).kind == constant_op_kind::kSmi {
                // It never makes sense to have a WriteBarrier for a store to a raw
                // address. We should thus be in unreachable code.
                // The instruction selector / register allocator don't handle this very
                // well, so it's easier to emit an Unreachable rather than emitting a
                // weird store that will never be executed.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_9ba4>>::turboshaft_Unreachable_175ec(
                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_a18e>(this))
                        .base_GraphVisitor_d150
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            }
        }
        UniformReducerAdapter::<ValueNumberingReducer_d617>::ReduceStore_OpIndex_72b5(
            this as *mut UniformReducerAdapter<ValueNumberingReducer_d617>,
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
    pub unsafe fn turboshaft_ReduceAtomicWord32Pair_V_Word64_OptionalV_Word64_OptionalV_Word32_Opti_ce90d(
        this: *mut Self,
        base: V<WordWithBits<64>>,
        mut index: OptionalV<WordWithBits<64>>,
        value_low: OptionalV<WordWithBits<32>>,
        value_high: OptionalV<WordWithBits<32>>,
        expected_low: OptionalV<WordWithBits<32>>,
        expected_high: OptionalV<WordWithBits<32>>,
        kind: AtomicWord32PairOp_Kind,
        mut offset: i32,
    ) -> OpIndex {
        if kind == atomic_word32_pair_op_kind::kStore || kind == atomic_word32_pair_op_kind::kLoad {
            if !index.base.base.valid() {
                index = OptionalV::<WordWithBits<64>>::new_T::<WordWithBits<64>>(AssemblerOpInterface::<
                    ReducerBase<GraphEmitter_9ba4>,
                >::turboshaft_IntPtrConstant_isize_5af54(
                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_a18e>(this))
                        .base_GraphVisitor_d150
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    offset as isize,
                ));
                offset = 0;
            } else if offset != 0 {
                index = OptionalV::<WordWithBits<64>>::new_T::<WordWithBits<64>>(AssemblerOpInterface::<ReducerBase<GraphEmitter_9ba4>>::turboshaft_WordPtrAdd_ConstOrV_Word64_usize_ConstOrV_Word64_usize_ba5d1(&raw mut (*Self::Asm::<Assembler_GraphVisitor_a18e>(this)).base_GraphVisitor_d150.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(index.value()), ConstOrV_Word64_usize::new(offset as usize)));
                offset = 0;
            }
        }
        UniformReducerAdapter::<ValueNumberingReducer_d617>::ReduceAtomicWord32Pair_V_Word64_769a(
            this as *mut UniformReducerAdapter<ValueNumberingReducer_d617>,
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
    pub unsafe fn turboshaft_SimplifyLoadStore_OpIndex_ref_OptionalOpIndex_ref_Kind_ref_i32_re_bfccb(
        this: *mut Self,
        base: *mut OpIndex,
        index: *mut OptionalOpIndex,
        kind: *mut LoadOp_Kind,
        offset: *mut i32,
        element_size_log2: *mut u8,
        allow_base_index_hoisting: bool,
    ) {
        if *element_size_log2 as i32 > LoadStoreSimplificationConfiguration::kMaxElementSizeLog2 {
            *index = OptionalOpIndex::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_9ba4>>::turboshaft_WordPtrShiftLeft_ConstOrV_Word64_usize_ConstOrV_Word32_u32_ea717(&raw mut (*Self::Asm::<Assembler_GraphVisitor_a18e>(this)).base_GraphVisitor_d150.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915((*index).value()), ConstOrV_Word32_u32::new(*element_size_log2 as u32)).base);
            *element_size_log2 = 0;
        }
        if !Self::CanEncodeOffset(this, *offset, (*kind).tagged_base()) {
            let mut displacement = *offset as isize;
            if (*kind).tagged_base() {
                (*kind).set_tagged_base(false);
                displacement = displacement.wrapping_sub(kHeapObjectTag as isize);
                *base = AssemblerOpInterface::<ReducerBase<GraphEmitter_9ba4>>::turboshaft_BitcastHeapObjectToWordPtr_V_HeapObject_97130(&raw mut (*Self::Asm::<Assembler_GraphVisitor_a18e>(this)).base_GraphVisitor_d150.base.base.base.base.base.base.base.base.base.base, V::<HeapObject>::new_OpIndex(*base)).base;
            }
            *offset = 0;
            // If an index is present, the element_size_log2 is changed to zero.
            // So any load follows the form *(base + offset). To simplify
            // instruction selection, both static and dynamic offsets are stored in
            // the index input.
            // As tagged loads result in modifying the offset by -1, those loads are
            // converted into raw loads (above).
            if !(*index).has_value() || (*this).matcher_.MatchIntegralZero(V::<Any>::new_OpIndex((*index).value())) {
                *index = OptionalOpIndex::new_OpIndex(
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_9ba4>>::turboshaft_IntPtrConstant_isize_5af54(
                        &raw mut (*Self::Asm::<Assembler_GraphVisitor_a18e>(this))
                            .base_GraphVisitor_d150
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        displacement,
                    )
                    .base,
                );
                *element_size_log2 = 0;
            } else {
                if *element_size_log2 != 0 {
                    *index = OptionalOpIndex::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_9ba4>>::turboshaft_WordPtrShiftLeft_ConstOrV_Word64_usize_ConstOrV_Word32_u32_ea717(&raw mut (*Self::Asm::<Assembler_GraphVisitor_a18e>(this)).base_GraphVisitor_d150.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915((*index).value()), ConstOrV_Word32_u32::new(*element_size_log2 as u32)).base);
                    *element_size_log2 = 0;
                }
                if displacement != 0 {
                    *index = OptionalOpIndex::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_9ba4>>::turboshaft_WordPtrAdd_ConstOrV_Word64_usize_ConstOrV_Word64_usize_ba5d1(&raw mut (*Self::Asm::<Assembler_GraphVisitor_a18e>(this)).base_GraphVisitor_d150.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915((*index).value()), ConstOrV_Word64_usize::new(displacement as usize)).base);
                }
            }
        }
    }
}

impl LoadStoreSimplificationReducer<InstructionSelectionNormalizationReducer<EmitProjectionReducer_1d91>> {
    #[inline]
    pub unsafe fn turboshaft_ctor_65ed0(this: *mut Self) {
        InstructionSelectionNormalizationReducer::<EmitProjectionReducer_1d91>::turboshaft_ctor_5a995(
            this as *mut InstructionSelectionNormalizationReducer<EmitProjectionReducer_1d91>,
        );
        (*this).matcher_ = OperationMatcher::new(Assembler_GraphVisitor_e513::output_graph(Self::Asm::<
            Assembler_GraphVisitor_e513,
        >(this)));
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceLoad_OpIndex_OptionalOpIndex_Kind_MemoryRepresentati_54f54(
        this: *mut Self,
        mut base: OpIndex,
        mut index: OptionalOpIndex,
        mut kind: LoadOp_Kind,
        loaded_rep: MemoryRepresentation,
        result_rep: RegisterRepresentation,
        mut offset: i32,
        mut element_size_log2: u8,
    ) -> OpIndex {
        Self::turboshaft_SimplifyLoadStore_OpIndex_ref_OptionalOpIndex_ref_Kind_ref_i32_re_61030(
            this,
            &raw mut base,
            &raw mut index,
            &raw mut kind,
            &raw mut offset,
            &raw mut element_size_log2,
            !kind.tagged_base(),
        );
        UniformReducerAdapter_3421::ReduceLoad_OpIndex_7852(
            this as *mut UniformReducerAdapter_3421,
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
    pub unsafe fn turboshaft_ReduceStore_OpIndex_OptionalOpIndex_OpIndex_Kind_MemoryRepr_ec941(
        this: *mut Self,
        mut base: OpIndex,
        mut index: OptionalOpIndex,
        value: OpIndex,
        mut kind: LoadOp_Kind,
        stored_rep: MemoryRepresentation,
        write_barrier: WriteBarrierKind,
        memory_order: __Cr_optional_15d95<u8>,
        mut offset: i32,
        mut element_size_log2: u8,
        maybe_initializing_or_transitioning: bool,
        maybe_trusted_pointer_tag: TrustedPointerTag,
    ) -> OpIndex {
        Self::turboshaft_SimplifyLoadStore_OpIndex_ref_OptionalOpIndex_ref_Kind_ref_i32_re_61030(
            this,
            &raw mut base,
            &raw mut index,
            &raw mut kind,
            &raw mut offset,
            &raw mut element_size_log2,
            write_barrier == kNoWriteBarrier && !kind.tagged_base(),
        );
        if write_barrier != kNoWriteBarrier
            && !index.has_value()
            && Operation::turboshaft_Is_const_1005_d8ecd::<{ opcode_ }>(Assembler_GraphVisitor_e513::Get(
                Self::Asm::<Assembler_GraphVisitor_e513>(this),
                base,
            ))
        {
            let const_base = Operation::Cast_const::<ConstantOp>(Assembler_GraphVisitor_e513::Get(
                Self::Asm::<Assembler_GraphVisitor_e513>(this),
                base,
            ));
            if ConstantOp::IsIntegral(const_base) || (*const_base).kind == constant_op_kind::kSmi {
                // It never makes sense to have a WriteBarrier for a store to a raw
                // address. We should thus be in unreachable code.
                // The instruction selector / register allocator don't handle this very
                // well, so it's easier to emit an Unreachable rather than emitting a
                // weird store that will never be executed.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_e6c1>>::turboshaft_Unreachable_9ef21(
                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_e513>(this))
                        .base_GraphVisitor_0378
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            }
        }
        UniformReducerAdapter_3421::ReduceStore_OpIndex_0e75(
            this as *mut UniformReducerAdapter_3421,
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
    pub unsafe fn turboshaft_ReduceAtomicWord32Pair_V_Word64_OptionalV_Word64_OptionalV_Word32_Opti_9125a(
        this: *mut Self,
        base: V<WordWithBits<64>>,
        mut index: OptionalV<WordWithBits<64>>,
        value_low: OptionalV<WordWithBits<32>>,
        value_high: OptionalV<WordWithBits<32>>,
        expected_low: OptionalV<WordWithBits<32>>,
        expected_high: OptionalV<WordWithBits<32>>,
        kind: AtomicWord32PairOp_Kind,
        mut offset: i32,
    ) -> OpIndex {
        if kind == atomic_word32_pair_op_kind::kStore || kind == atomic_word32_pair_op_kind::kLoad {
            if !index.base.base.valid() {
                index = OptionalV::<WordWithBits<64>>::new_T::<WordWithBits<64>>(AssemblerOpInterface::<
                    ReducerBase<GraphEmitter_e6c1>,
                >::turboshaft_IntPtrConstant_isize_bd3a9(
                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_e513>(this))
                        .base_GraphVisitor_0378
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    offset as isize,
                ));
                offset = 0;
            } else if offset != 0 {
                index = OptionalV::<WordWithBits<64>>::new_T::<WordWithBits<64>>(AssemblerOpInterface::<ReducerBase<GraphEmitter_e6c1>>::turboshaft_WordPtrAdd_ConstOrV_Word64_usize_ConstOrV_Word64_usize_465d8(&raw mut (*Self::Asm::<Assembler_GraphVisitor_e513>(this)).base_GraphVisitor_0378.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(index.value()), ConstOrV_Word64_usize::new(offset as usize)));
                offset = 0;
            }
        }
        UniformReducerAdapter_3421::ReduceAtomicWord32Pair_V_Word64_8d17(
            this as *mut UniformReducerAdapter_3421,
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
    pub unsafe fn turboshaft_SimplifyLoadStore_OpIndex_ref_OptionalOpIndex_ref_Kind_ref_i32_re_61030(
        this: *mut Self,
        base: *mut OpIndex,
        index: *mut OptionalOpIndex,
        kind: *mut LoadOp_Kind,
        offset: *mut i32,
        element_size_log2: *mut u8,
        allow_base_index_hoisting: bool,
    ) {
        if *element_size_log2 as i32 > LoadStoreSimplificationConfiguration::kMaxElementSizeLog2 {
            *index = OptionalOpIndex::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_e6c1>>::turboshaft_WordPtrShiftLeft_ConstOrV_Word64_usize_ConstOrV_Word32_u32_d9a56(&raw mut (*Self::Asm::<Assembler_GraphVisitor_e513>(this)).base_GraphVisitor_0378.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915((*index).value()), ConstOrV_Word32_u32::new(*element_size_log2 as u32)).base);
            *element_size_log2 = 0;
        }
        if !Self::CanEncodeOffset(this, *offset, (*kind).tagged_base()) {
            let mut displacement = *offset as isize;
            if (*kind).tagged_base() {
                (*kind).set_tagged_base(false);
                displacement = displacement.wrapping_sub(kHeapObjectTag as isize);
                *base = AssemblerOpInterface::<ReducerBase<GraphEmitter_e6c1>>::turboshaft_BitcastHeapObjectToWordPtr_V_HeapObject_a9ee5(&raw mut (*Self::Asm::<Assembler_GraphVisitor_e513>(this)).base_GraphVisitor_0378.base.base.base.base.base.base.base.base, V::<HeapObject>::new_OpIndex(*base)).base;
            }
            *offset = 0;
            // If an index is present, the element_size_log2 is changed to zero.
            // So any load follows the form *(base + offset). To simplify
            // instruction selection, both static and dynamic offsets are stored in
            // the index input.
            // As tagged loads result in modifying the offset by -1, those loads are
            // converted into raw loads (above).
            if !(*index).has_value() || (*this).matcher_.MatchIntegralZero(V::<Any>::new_OpIndex((*index).value())) {
                *index = OptionalOpIndex::new_OpIndex(
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_e6c1>>::turboshaft_IntPtrConstant_isize_bd3a9(
                        &raw mut (*Self::Asm::<Assembler_GraphVisitor_e513>(this))
                            .base_GraphVisitor_0378
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        displacement,
                    )
                    .base,
                );
                *element_size_log2 = 0;
            } else {
                if *element_size_log2 != 0 {
                    *index = OptionalOpIndex::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_e6c1>>::turboshaft_WordPtrShiftLeft_ConstOrV_Word64_usize_ConstOrV_Word32_u32_d9a56(&raw mut (*Self::Asm::<Assembler_GraphVisitor_e513>(this)).base_GraphVisitor_0378.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915((*index).value()), ConstOrV_Word32_u32::new(*element_size_log2 as u32)).base);
                    *element_size_log2 = 0;
                }
                if displacement != 0 {
                    *index = OptionalOpIndex::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_e6c1>>::turboshaft_WordPtrAdd_ConstOrV_Word64_usize_ConstOrV_Word64_usize_465d8(&raw mut (*Self::Asm::<Assembler_GraphVisitor_e513>(this)).base_GraphVisitor_0378.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915((*index).value()), ConstOrV_Word64_usize::new(displacement as usize)).base);
                }
            }
        }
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
    pub unsafe fn turboshaft_dtor_2f029(this: *mut Self) {
        InstructionSelectionNormalizationReducer::<
            EmitProjectionReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
        >::turboshaft_dtor_bc2c9(
            this as *mut InstructionSelectionNormalizationReducer<
                EmitProjectionReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
            >,
        );
    }
}

impl<Next: Copy> LoadStoreSimplificationReducer<Next> {
    #[inline]
    pub unsafe fn Asm<T: Copy>(this: *mut Self) -> *mut T {
        (this as *mut u8).sub(size_of::<AssemblerData>()) as *mut T
    }

    #[inline]
    pub unsafe fn CanEncodeOffset(this: *const Self, offset: i32, tagged_base: bool) -> bool {
        // If the base is tagged we also need to subtract the kHeapObjectTag
        // eventually.
        let min = LoadStoreSimplificationConfiguration::kMinOffset + if tagged_base { kHeapObjectTag } else { 0 };
        min <= offset && offset <= LoadStoreSimplificationConfiguration::kMaxOffset
    }
}
