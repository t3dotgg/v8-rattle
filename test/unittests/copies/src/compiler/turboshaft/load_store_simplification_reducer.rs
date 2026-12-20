// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/load-store-simplification-reducer.h

use crate::include::v8_internal::kHeapObjectTag;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerOpInterface, EmitProjectionReducer_3727, EmitProjectionReducer_5868, EmitProjectionReducer_ca48,
    GraphEmitter_379c, GraphEmitter_6c60, GraphEmitter_aafa, ReducerBase,
};
use crate::src::compiler::turboshaft::index::{
    Any, ConstOrV_Word32_u32, ConstOrV_Word64_usize, OpIndex, OptionalOpIndex, OptionalV, V, WordWithBits,
};
use crate::src::compiler::turboshaft::instruction_selection_normalization_reducer::InstructionSelectionNormalizationReducer;
use crate::src::compiler::turboshaft::load_store_simplification_reducer::{
    LoadStoreSimplificationConfiguration, LoadStoreSimplificationReducer,
};
use crate::src::compiler::turboshaft::operation_matcher::OperationMatcher;
use crate::src::compiler::turboshaft::operations::{
    AtomicWord32PairOp_Kind, ConstantOp, LoadOp_Kind, Operation, atomic_word32_pair_op_kind, constant_op_kind, opcode_,
};
use crate::src::compiler::turboshaft::representations::{MemoryRepresentation, RegisterRepresentation};
use crate::src::compiler::turboshaft::uniform_reducer_adapter::{
    UniformReducerAdapter_1313, UniformReducerAdapter_47de, UniformReducerAdapter_64a3,
};
use crate::src::compiler::write_barrier_kind::{WriteBarrierKind, kNoWriteBarrier};
use crate::src::objects::heap_object::HeapObject;
use crate::src::sandbox::trusted_pointer_tag::TrustedPointerTag;
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::{
    Assembler_GraphVisitor_fe30, Assembler_LoadStoreSimplificationReducer, Assembler_bf97,
};

impl LoadStoreSimplificationReducer<EmitProjectionReducer_5868> {
    #[inline]
    pub unsafe fn turboshaft_ctor_2bd7c(this: *mut Self) {
        EmitProjectionReducer_5868::turboshaft_ctor_21d85(this as *mut EmitProjectionReducer_5868);
        (*this).matcher_ = OperationMatcher::new(Assembler_GraphVisitor_fe30::output_graph(Self::Asm::<
            Assembler_GraphVisitor_fe30,
        >(this)));
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceLoad_OpIndex_OptionalOpIndex_Kind_MemoryRepresentati_079a0(
        this: *mut Self,
        mut base: OpIndex,
        mut index: OptionalOpIndex,
        mut kind: LoadOp_Kind,
        loaded_rep: MemoryRepresentation,
        result_rep: RegisterRepresentation,
        mut offset: i32,
        mut element_size_log2: u8,
    ) -> OpIndex {
        Self::turboshaft_SimplifyLoadStore_OpIndex_ref_OptionalOpIndex_ref_Kind_ref_i32_re_ff44f(
            this,
            &raw mut base,
            &raw mut index,
            &raw mut kind,
            &raw mut offset,
            &raw mut element_size_log2,
            !kind.tagged_base(),
        );
        UniformReducerAdapter_1313::ReduceLoad_OpIndex_c689(
            this as *mut UniformReducerAdapter_1313,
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
    pub unsafe fn turboshaft_ReduceStore_OpIndex_OptionalOpIndex_OpIndex_Kind_MemoryRepr_43222(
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
        Self::turboshaft_SimplifyLoadStore_OpIndex_ref_OptionalOpIndex_ref_Kind_ref_i32_re_ff44f(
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
            && Operation::turboshaft_Is_const_1005_d8ecd::<{ opcode_ }>(Assembler_GraphVisitor_fe30::Get(
                Self::Asm::<Assembler_GraphVisitor_fe30>(this),
                base,
            ))
        {
            let const_base = Operation::Cast_const::<ConstantOp>(Assembler_GraphVisitor_fe30::Get(
                Self::Asm::<Assembler_GraphVisitor_fe30>(this),
                base,
            ));
            if ConstantOp::IsIntegral(const_base) || (*const_base).kind == constant_op_kind::kSmi {
                // It never makes sense to have a WriteBarrier for a store to a raw
                // address. We should thus be in unreachable code.
                // The instruction selector / register allocator don't handle this very
                // well, so it's easier to emit an Unreachable rather than emitting a
                // weird store that will never be executed.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_6c60>>::turboshaft_Unreachable_09dfe(
                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_fe30>(this))
                        .base_GraphVisitor_3294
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
        UniformReducerAdapter_1313::ReduceStore_OpIndex_d989(
            this as *mut UniformReducerAdapter_1313,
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
    pub unsafe fn turboshaft_ReduceAtomicWord32Pair_V_Word64_OptionalV_Word64_OptionalV_Word32_Opti_cc7af(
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
                    ReducerBase<GraphEmitter_6c60>,
                >::turboshaft_IntPtrConstant_isize_3f0c1(
                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_fe30>(this))
                        .base_GraphVisitor_3294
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
                index = OptionalV::<WordWithBits<64>>::new_T::<WordWithBits<64>>(AssemblerOpInterface::<ReducerBase<GraphEmitter_6c60>>::turboshaft_WordPtrAdd_ConstOrV_Word64_usize_ConstOrV_Word64_usize_f80ce(&raw mut (*Self::Asm::<Assembler_GraphVisitor_fe30>(this)).base_GraphVisitor_3294.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(index.value()), ConstOrV_Word64_usize::new(offset as usize)));
                offset = 0;
            }
        }
        UniformReducerAdapter_1313::ReduceAtomicWord32Pair_V_Word64_8b9d(
            this as *mut UniformReducerAdapter_1313,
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
    pub unsafe fn turboshaft_SimplifyLoadStore_OpIndex_ref_OptionalOpIndex_ref_Kind_ref_i32_re_ff44f(
        this: *mut Self,
        base: *mut OpIndex,
        index: *mut OptionalOpIndex,
        kind: *mut LoadOp_Kind,
        offset: *mut i32,
        element_size_log2: *mut u8,
        allow_base_index_hoisting: bool,
    ) {
        if *element_size_log2 as i32 > LoadStoreSimplificationConfiguration::kMaxElementSizeLog2 {
            *index = OptionalOpIndex::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_6c60>>::turboshaft_WordPtrShiftLeft_ConstOrV_Word64_usize_ConstOrV_Word32_u32_094be(&raw mut (*Self::Asm::<Assembler_GraphVisitor_fe30>(this)).base_GraphVisitor_3294.base.base.base.base.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915((*index).value()), ConstOrV_Word32_u32::new(*element_size_log2 as u32)).base);
            *element_size_log2 = 0;
        }
        if !Self::CanEncodeOffset(this, *offset, (*kind).tagged_base()) {
            let mut displacement = *offset as isize;
            if (*kind).tagged_base() {
                (*kind).set_tagged_base(false);
                displacement = displacement.wrapping_sub(kHeapObjectTag as isize);
                *base = AssemblerOpInterface::<ReducerBase<GraphEmitter_6c60>>::turboshaft_BitcastHeapObjectToWordPtr_V_HeapObject_f498b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_fe30>(this)).base_GraphVisitor_3294.base.base.base.base.base.base.base, V::<HeapObject>::new_OpIndex(*base)).base;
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
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_6c60>>::turboshaft_IntPtrConstant_isize_3f0c1(
                        &raw mut (*Self::Asm::<Assembler_GraphVisitor_fe30>(this))
                            .base_GraphVisitor_3294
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
                    *index = OptionalOpIndex::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_6c60>>::turboshaft_WordPtrShiftLeft_ConstOrV_Word64_usize_ConstOrV_Word32_u32_094be(&raw mut (*Self::Asm::<Assembler_GraphVisitor_fe30>(this)).base_GraphVisitor_3294.base.base.base.base.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915((*index).value()), ConstOrV_Word32_u32::new(*element_size_log2 as u32)).base);
                    *element_size_log2 = 0;
                }
                if displacement != 0 {
                    *index = OptionalOpIndex::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_6c60>>::turboshaft_WordPtrAdd_ConstOrV_Word64_usize_ConstOrV_Word64_usize_f80ce(&raw mut (*Self::Asm::<Assembler_GraphVisitor_fe30>(this)).base_GraphVisitor_3294.base.base.base.base.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915((*index).value()), ConstOrV_Word64_usize::new(displacement as usize)).base);
                }
            }
        }
    }
}

impl LoadStoreSimplificationReducer<EmitProjectionReducer_3727> {
    #[inline]
    pub unsafe fn turboshaft_ctor_66ed8(this: *mut Self) {
        EmitProjectionReducer_3727::turboshaft_ctor_52a20(this as *mut EmitProjectionReducer_3727);
        (*this).matcher_ =
            OperationMatcher::new(Assembler_LoadStoreSimplificationReducer::output_graph(Self::Asm::<
                Assembler_LoadStoreSimplificationReducer,
            >(this)));
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceLoad_OpIndex_OptionalOpIndex_Kind_MemoryRepresentati_774ae(
        this: *mut Self,
        mut base: OpIndex,
        mut index: OptionalOpIndex,
        mut kind: LoadOp_Kind,
        loaded_rep: MemoryRepresentation,
        result_rep: RegisterRepresentation,
        mut offset: i32,
        mut element_size_log2: u8,
    ) -> OpIndex {
        Self::turboshaft_SimplifyLoadStore_OpIndex_ref_OptionalOpIndex_ref_Kind_ref_i32_re_9a791(
            this,
            &raw mut base,
            &raw mut index,
            &raw mut kind,
            &raw mut offset,
            &raw mut element_size_log2,
            !kind.tagged_base(),
        );
        UniformReducerAdapter_64a3::ReduceLoad_OpIndex_de5f(
            this as *mut UniformReducerAdapter_64a3,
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
    pub unsafe fn turboshaft_ReduceStore_OpIndex_OptionalOpIndex_OpIndex_Kind_MemoryRepr_9cebe(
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
        Self::turboshaft_SimplifyLoadStore_OpIndex_ref_OptionalOpIndex_ref_Kind_ref_i32_re_9a791(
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
            && Operation::turboshaft_Is_const_1005_d8ecd::<{ opcode_ }>(Assembler_LoadStoreSimplificationReducer::Get(
                Self::Asm::<Assembler_LoadStoreSimplificationReducer>(this),
                base,
            ))
        {
            let const_base = Operation::Cast_const::<ConstantOp>(Assembler_LoadStoreSimplificationReducer::Get(
                Self::Asm::<Assembler_LoadStoreSimplificationReducer>(this),
                base,
            ));
            if ConstantOp::IsIntegral(const_base) || (*const_base).kind == constant_op_kind::kSmi {
                // It never makes sense to have a WriteBarrier for a store to a raw
                // address. We should thus be in unreachable code.
                // The instruction selector / register allocator don't handle this very
                // well, so it's easier to emit an Unreachable rather than emitting a
                // weird store that will never be executed.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_Unreachable_82900(
                    &raw mut (*Self::Asm::<Assembler_LoadStoreSimplificationReducer>(this))
                        .base_LoadStoreSimplificationReducer_f9ee
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            }
        }
        UniformReducerAdapter_64a3::ReduceStore_OpIndex_8ded(
            this as *mut UniformReducerAdapter_64a3,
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
    pub unsafe fn turboshaft_SimplifyLoadStore_OpIndex_ref_OptionalOpIndex_ref_Kind_ref_i32_re_9a791(
        this: *mut Self,
        base: *mut OpIndex,
        index: *mut OptionalOpIndex,
        kind: *mut LoadOp_Kind,
        offset: *mut i32,
        element_size_log2: *mut u8,
        allow_base_index_hoisting: bool,
    ) {
        if *element_size_log2 as i32 > LoadStoreSimplificationConfiguration::kMaxElementSizeLog2 {
            *index = OptionalOpIndex::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_WordPtrShiftLeft_ConstOrV_Word64_usize_ConstOrV_Word32_u32_07dec(&raw mut (*Self::Asm::<Assembler_LoadStoreSimplificationReducer>(this)).base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915((*index).value()), ConstOrV_Word32_u32::new(*element_size_log2 as u32)).base);
            *element_size_log2 = 0;
        }
        if !Self::CanEncodeOffset(this, *offset, (*kind).tagged_base()) {
            let mut displacement = *offset as isize;
            if (*kind).tagged_base() {
                (*kind).set_tagged_base(false);
                displacement = displacement.wrapping_sub(kHeapObjectTag as isize);
                *base = AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_BitcastHeapObjectToWordPtr_V_HeapObject_3f360(&raw mut (*Self::Asm::<Assembler_LoadStoreSimplificationReducer>(this)).base_LoadStoreSimplificationReducer_f9ee.base.base.base, V::<HeapObject>::new_OpIndex(*base)).base;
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
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_IntPtrConstant_isize_d2c79(
                        &raw mut (*Self::Asm::<Assembler_LoadStoreSimplificationReducer>(this))
                            .base_LoadStoreSimplificationReducer_f9ee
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
                    *index = OptionalOpIndex::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_WordPtrShiftLeft_ConstOrV_Word64_usize_ConstOrV_Word32_u32_07dec(&raw mut (*Self::Asm::<Assembler_LoadStoreSimplificationReducer>(this)).base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915((*index).value()), ConstOrV_Word32_u32::new(*element_size_log2 as u32)).base);
                    *element_size_log2 = 0;
                }
                if displacement != 0 {
                    *index = OptionalOpIndex::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_379c>>::turboshaft_WordPtrAdd_ConstOrV_Word64_usize_ConstOrV_Word64_usize_c5a26(&raw mut (*Self::Asm::<Assembler_LoadStoreSimplificationReducer>(this)).base_LoadStoreSimplificationReducer_f9ee.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915((*index).value()), ConstOrV_Word64_usize::new(displacement as usize)).base);
                }
            }
        }
    }
}

impl LoadStoreSimplificationReducer<InstructionSelectionNormalizationReducer<EmitProjectionReducer_ca48>> {
    #[inline]
    pub unsafe fn turboshaft_ctor_d2da6(this: *mut Self) {
        InstructionSelectionNormalizationReducer::<EmitProjectionReducer_ca48>::turboshaft_ctor_51b6d(
            this as *mut InstructionSelectionNormalizationReducer<EmitProjectionReducer_ca48>,
        );
        (*this).matcher_ = OperationMatcher::new(Assembler_bf97::output_graph(Self::Asm::<Assembler_bf97>(this)));
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceLoad_OpIndex_OptionalOpIndex_Kind_MemoryRepresentati_932f4(
        this: *mut Self,
        mut base: OpIndex,
        mut index: OptionalOpIndex,
        mut kind: LoadOp_Kind,
        loaded_rep: MemoryRepresentation,
        result_rep: RegisterRepresentation,
        mut offset: i32,
        mut element_size_log2: u8,
    ) -> OpIndex {
        Self::turboshaft_SimplifyLoadStore_OpIndex_ref_OptionalOpIndex_ref_Kind_ref_i32_re_5c7a6(
            this,
            &raw mut base,
            &raw mut index,
            &raw mut kind,
            &raw mut offset,
            &raw mut element_size_log2,
            !kind.tagged_base(),
        );
        UniformReducerAdapter_47de::ReduceLoad_OpIndex_0784(
            this as *mut UniformReducerAdapter_47de,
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
    pub unsafe fn turboshaft_ReduceStore_OpIndex_OptionalOpIndex_OpIndex_Kind_MemoryRepr_d1f52(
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
        Self::turboshaft_SimplifyLoadStore_OpIndex_ref_OptionalOpIndex_ref_Kind_ref_i32_re_5c7a6(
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
            && Operation::turboshaft_Is_const_1005_d8ecd::<{ opcode_ }>(Assembler_bf97::Get(
                Self::Asm::<Assembler_bf97>(this),
                base,
            ))
        {
            let const_base =
                Operation::Cast_const::<ConstantOp>(Assembler_bf97::Get(Self::Asm::<Assembler_bf97>(this), base));
            if ConstantOp::IsIntegral(const_base) || (*const_base).kind == constant_op_kind::kSmi {
                // It never makes sense to have a WriteBarrier for a store to a raw
                // address. We should thus be in unreachable code.
                // The instruction selector / register allocator don't handle this very
                // well, so it's easier to emit an Unreachable rather than emitting a
                // weird store that will never be executed.
                AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Unreachable_f1057(
                    &raw mut (*Self::Asm::<Assembler_bf97>(this))
                        .base_LoadStoreSimplificationReducer_e645
                        .base
                        .base
                        .base
                        .base,
                );
                return OpIndex::Invalid();
            }
        }
        UniformReducerAdapter_47de::ReduceStore_OpIndex_7473(
            this as *mut UniformReducerAdapter_47de,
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
    pub unsafe fn turboshaft_SimplifyLoadStore_OpIndex_ref_OptionalOpIndex_ref_Kind_ref_i32_re_5c7a6(
        this: *mut Self,
        base: *mut OpIndex,
        index: *mut OptionalOpIndex,
        kind: *mut LoadOp_Kind,
        offset: *mut i32,
        element_size_log2: *mut u8,
        allow_base_index_hoisting: bool,
    ) {
        if *element_size_log2 as i32 > LoadStoreSimplificationConfiguration::kMaxElementSizeLog2 {
            *index = OptionalOpIndex::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_WordPtrShiftLeft_ConstOrV_Word64_usize_ConstOrV_Word32_u32_fe899(&raw mut (*Self::Asm::<Assembler_bf97>(this)).base_LoadStoreSimplificationReducer_e645.base.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915((*index).value()), ConstOrV_Word32_u32::new(*element_size_log2 as u32)).base);
            *element_size_log2 = 0;
        }
        if !Self::CanEncodeOffset(this, *offset, (*kind).tagged_base()) {
            let mut displacement = *offset as isize;
            if (*kind).tagged_base() {
                (*kind).set_tagged_base(false);
                displacement = displacement.wrapping_sub(kHeapObjectTag as isize);
                *base = AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_BitcastHeapObjectToWordPtr_V_HeapObject_39265(&raw mut (*Self::Asm::<Assembler_bf97>(this)).base_LoadStoreSimplificationReducer_e645.base.base.base.base, V::<HeapObject>::new_OpIndex(*base)).base;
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
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_IntPtrConstant_isize_699b9(
                        &raw mut (*Self::Asm::<Assembler_bf97>(this))
                            .base_LoadStoreSimplificationReducer_e645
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
                    *index = OptionalOpIndex::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_WordPtrShiftLeft_ConstOrV_Word64_usize_ConstOrV_Word32_u32_fe899(&raw mut (*Self::Asm::<Assembler_bf97>(this)).base_LoadStoreSimplificationReducer_e645.base.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915((*index).value()), ConstOrV_Word32_u32::new(*element_size_log2 as u32)).base);
                    *element_size_log2 = 0;
                }
                if displacement != 0 {
                    *index = OptionalOpIndex::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_WordPtrAdd_ConstOrV_Word64_usize_ConstOrV_Word64_usize_7f26f(&raw mut (*Self::Asm::<Assembler_bf97>(this)).base_LoadStoreSimplificationReducer_e645.base.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915((*index).value()), ConstOrV_Word64_usize::new(displacement as usize)).base);
                }
            }
        }
    }
}
