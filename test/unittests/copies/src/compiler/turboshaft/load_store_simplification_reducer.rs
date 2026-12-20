// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/load-store-simplification-reducer.h

use crate::include::v8_internal::kHeapObjectTag;
use crate::src::compiler::turboshaft::index::{
    ConstOrV_Word32_u32, ConstOrV_Word64_usize, OpIndex, OptionalOpIndex, OptionalV_Word32, OptionalV_Word64, V_Any,
    V_HeapObject, V_Word64,
};
use crate::src::compiler::turboshaft::load_store_simplification_reducer::LoadStoreSimplificationConfiguration;
use crate::src::compiler::turboshaft::operation_matcher::OperationMatcher;
use crate::src::compiler::turboshaft::operations::{
    AtomicWord32PairOp_Kind, ConstantOp, LoadOp_Kind, Operation, atomic_word32_pair_op_kind, constant_op_kind,
};
use crate::src::compiler::turboshaft::representations::{MemoryRepresentation, RegisterRepresentation};
use crate::src::compiler::write_barrier_kind::{WriteBarrierKind, kNoWriteBarrier};
use crate::src::copies::lib::__optional::optional::optional_AtomicMemoryOrder;
use crate::src::sandbox::trusted_pointer_tag::TrustedPointerTag;
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::{
    AssemblerOpInterface_0be2, AssemblerOpInterface_2b4a, AssemblerOpInterface_c5ae, Assembler_GraphVisitor_fe30,
    Assembler_LoadStoreSimplificationReducer, Assembler_bf97, EmitProjectionReducer_3727, EmitProjectionReducer_5868,
};
use crate::test_::unittests::copies::src::compiler::turboshaft::instruction_selection_normalization_reducer::InstructionSelectionNormalizationReducer_ae4a;
use crate::test_::unittests::copies::src::compiler::turboshaft::uniform_reducer_adapter::{
    UniformReducerAdapter_1313, UniformReducerAdapter_47de, UniformReducerAdapter_64a3,
};

// This reducer simplifies Turboshaft's "complex" loads and stores into
// simplified ones that are supported on the given target architecture.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadStoreSimplificationReducer_7f97 {
    pub base: EmitProjectionReducer_5868,
    pub matcher_: OperationMatcher,
}

impl LoadStoreSimplificationReducer_7f97 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        EmitProjectionReducer_5868::ctor(this as *mut EmitProjectionReducer_5868);
        (*this).matcher_ = OperationMatcher::new(Assembler_GraphVisitor_fe30::output_graph(Self::Asm(this)));
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { EmitProjectionReducer_5868::dtor(this as *mut EmitProjectionReducer_5868); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadStoreSimplificationReducer_f9ee {
    pub base: EmitProjectionReducer_3727,
    pub matcher_: OperationMatcher,
}

impl LoadStoreSimplificationReducer_f9ee {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        EmitProjectionReducer_3727::ctor(this as *mut EmitProjectionReducer_3727);
        (*this).matcher_ =
            OperationMatcher::new(Assembler_LoadStoreSimplificationReducer::output_graph(Self::Asm(this)));
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { EmitProjectionReducer_3727::dtor(this as *mut EmitProjectionReducer_3727); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadStoreSimplificationReducer_e645 {
    pub base: InstructionSelectionNormalizationReducer_ae4a,
    pub matcher_: OperationMatcher,
}

impl LoadStoreSimplificationReducer_e645 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        InstructionSelectionNormalizationReducer_ae4a::ctor(this as *mut InstructionSelectionNormalizationReducer_ae4a);
        (*this).matcher_ = OperationMatcher::new(Assembler_bf97::output_graph(Self::Asm(this)));
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        InstructionSelectionNormalizationReducer_ae4a::dtor(this as *mut InstructionSelectionNormalizationReducer_ae4a);
    }
}

impl LoadStoreSimplificationReducer_7f97 {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_fe30 {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_fe30
    }
}

impl LoadStoreSimplificationReducer_f9ee {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_LoadStoreSimplificationReducer {
        (this as *mut u8).sub(32) as *mut Assembler_LoadStoreSimplificationReducer
    }
}

impl LoadStoreSimplificationReducer_e645 {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_bf97 { (this as *mut u8).sub(32) as *mut Assembler_bf97 }
}

impl LoadStoreSimplificationReducer_7f97 {
    #[inline]
    pub unsafe fn ReduceLoad(
        this: *mut Self,
        mut base: OpIndex,
        mut index: OptionalOpIndex,
        mut kind: LoadOp_Kind,
        loaded_rep: MemoryRepresentation,
        result_rep: RegisterRepresentation,
        mut offset: i32,
        mut element_size_log2: u8,
    ) -> OpIndex {
        Self::SimplifyLoadStore(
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
}

impl LoadStoreSimplificationReducer_f9ee {
    #[inline]
    pub unsafe fn ReduceLoad(
        this: *mut Self,
        mut base: OpIndex,
        mut index: OptionalOpIndex,
        mut kind: LoadOp_Kind,
        loaded_rep: MemoryRepresentation,
        result_rep: RegisterRepresentation,
        mut offset: i32,
        mut element_size_log2: u8,
    ) -> OpIndex {
        Self::SimplifyLoadStore(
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
}

impl LoadStoreSimplificationReducer_e645 {
    #[inline]
    pub unsafe fn ReduceLoad(
        this: *mut Self,
        mut base: OpIndex,
        mut index: OptionalOpIndex,
        mut kind: LoadOp_Kind,
        loaded_rep: MemoryRepresentation,
        result_rep: RegisterRepresentation,
        mut offset: i32,
        mut element_size_log2: u8,
    ) -> OpIndex {
        Self::SimplifyLoadStore(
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
}

impl LoadStoreSimplificationReducer_7f97 {
    #[inline]
    pub unsafe fn ReduceStore(
        this: *mut Self,
        mut base: OpIndex,
        mut index: OptionalOpIndex,
        value: OpIndex,
        mut kind: LoadOp_Kind,
        stored_rep: MemoryRepresentation,
        write_barrier: WriteBarrierKind,
        memory_order: optional_AtomicMemoryOrder,
        mut offset: i32,
        mut element_size_log2: u8,
        maybe_initializing_or_transitioning: bool,
        maybe_trusted_pointer_tag: TrustedPointerTag,
    ) -> OpIndex {
        Self::SimplifyLoadStore(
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
            && Operation::Is_ConstantOp(Assembler_GraphVisitor_fe30::Get(Self::Asm(this), base))
        {
            let const_base: *const ConstantOp =
                Operation::Cast_ConstantOp_const(Assembler_GraphVisitor_fe30::Get(Self::Asm(this), base));
            if ConstantOp::IsIntegral(const_base) || (*const_base).kind == constant_op_kind::kSmi {
                AssemblerOpInterface_0be2::Unreachable(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_3294.base.base.base.base.base.base.base,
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
}

impl LoadStoreSimplificationReducer_f9ee {
    #[inline]
    pub unsafe fn ReduceStore(
        this: *mut Self,
        mut base: OpIndex,
        mut index: OptionalOpIndex,
        value: OpIndex,
        mut kind: LoadOp_Kind,
        stored_rep: MemoryRepresentation,
        write_barrier: WriteBarrierKind,
        memory_order: optional_AtomicMemoryOrder,
        mut offset: i32,
        mut element_size_log2: u8,
        maybe_initializing_or_transitioning: bool,
        maybe_trusted_pointer_tag: TrustedPointerTag,
    ) -> OpIndex {
        Self::SimplifyLoadStore(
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
            && Operation::Is_ConstantOp(Assembler_LoadStoreSimplificationReducer::Get(Self::Asm(this), base))
        {
            let const_base: *const ConstantOp =
                Operation::Cast_ConstantOp_const(Assembler_LoadStoreSimplificationReducer::Get(Self::Asm(this), base));
            if ConstantOp::IsIntegral(const_base) || (*const_base).kind == constant_op_kind::kSmi {
                AssemblerOpInterface_2b4a::Unreachable(
                    &raw mut (*Self::Asm(this)).base_LoadStoreSimplificationReducer_f9ee.base.base.base,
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
}

impl LoadStoreSimplificationReducer_e645 {
    #[inline]
    pub unsafe fn ReduceStore(
        this: *mut Self,
        mut base: OpIndex,
        mut index: OptionalOpIndex,
        value: OpIndex,
        mut kind: LoadOp_Kind,
        stored_rep: MemoryRepresentation,
        write_barrier: WriteBarrierKind,
        memory_order: optional_AtomicMemoryOrder,
        mut offset: i32,
        mut element_size_log2: u8,
        maybe_initializing_or_transitioning: bool,
        maybe_trusted_pointer_tag: TrustedPointerTag,
    ) -> OpIndex {
        Self::SimplifyLoadStore(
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
            && Operation::Is_ConstantOp(Assembler_bf97::Get(Self::Asm(this), base))
        {
            let const_base: *const ConstantOp =
                Operation::Cast_ConstantOp_const(Assembler_bf97::Get(Self::Asm(this), base));
            if ConstantOp::IsIntegral(const_base) || (*const_base).kind == constant_op_kind::kSmi {
                AssemblerOpInterface_c5ae::Unreachable(
                    &raw mut (*Self::Asm(this)).base_LoadStoreSimplificationReducer_e645.base.base.base.base,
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
}

impl LoadStoreSimplificationReducer_7f97 {
    #[inline]
    pub unsafe fn ReduceAtomicWord32Pair(
        this: *mut Self,
        base: V_Word64,
        mut index: OptionalV_Word64,
        value_low: OptionalV_Word32,
        value_high: OptionalV_Word32,
        expected_low: OptionalV_Word32,
        expected_high: OptionalV_Word32,
        kind: AtomicWord32PairOp_Kind,
        mut offset: i32,
    ) -> OpIndex {
        if kind == atomic_word32_pair_op_kind::kStore || kind == atomic_word32_pair_op_kind::kLoad {
            if !index.base.base.valid() {
                index = OptionalV_Word64::new_Word64(AssemblerOpInterface_0be2::IntPtrConstant(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_3294.base.base.base.base.base.base.base,
                    offset as isize,
                ));
                offset = 0;
            } else if offset != 0 {
                index = OptionalV_Word64::new_Word64(AssemblerOpInterface_0be2::WordPtrAdd(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_3294.base.base.base.base.base.base.base,
                    ConstOrV_Word64_usize::new_Word64(index.value()),
                    ConstOrV_Word64_usize::new(offset as usize),
                ));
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
    pub unsafe fn CanEncodeOffset(this: *const Self, offset: i32, tagged_base: bool) -> bool {
        // If the base is tagged we also need to subtract the kHeapObjectTag
        // eventually.
        let min: i32 =
            LoadStoreSimplificationConfiguration::kMinOffset.wrapping_add(if tagged_base { kHeapObjectTag } else { 0 });
        min <= offset && offset <= LoadStoreSimplificationConfiguration::kMaxOffset
    }
}

impl LoadStoreSimplificationReducer_f9ee {
    #[inline]
    pub unsafe fn CanEncodeOffset(this: *const Self, offset: i32, tagged_base: bool) -> bool {
        // If the base is tagged we also need to subtract the kHeapObjectTag
        // eventually.
        let min: i32 =
            LoadStoreSimplificationConfiguration::kMinOffset.wrapping_add(if tagged_base { kHeapObjectTag } else { 0 });
        min <= offset && offset <= LoadStoreSimplificationConfiguration::kMaxOffset
    }
}

impl LoadStoreSimplificationReducer_e645 {
    #[inline]
    pub unsafe fn CanEncodeOffset(this: *const Self, offset: i32, tagged_base: bool) -> bool {
        // If the base is tagged we also need to subtract the kHeapObjectTag
        // eventually.
        let min: i32 =
            LoadStoreSimplificationConfiguration::kMinOffset.wrapping_add(if tagged_base { kHeapObjectTag } else { 0 });
        min <= offset && offset <= LoadStoreSimplificationConfiguration::kMaxOffset
    }
}

impl LoadStoreSimplificationReducer_7f97 {
    #[inline]
    pub unsafe fn SimplifyLoadStore(
        this: *mut Self,
        base: *mut OpIndex,
        index: *mut OptionalOpIndex,
        kind: *mut LoadOp_Kind,
        offset: *mut i32,
        element_size_log2: *mut u8,
        allow_base_index_hoisting: bool,
    ) {
        if *element_size_log2 as i32 > LoadStoreSimplificationConfiguration::kMaxElementSizeLog2 {
            *index = OptionalOpIndex::new_OpIndex(
                AssemblerOpInterface_0be2::WordPtrShiftLeft(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_3294.base.base.base.base.base.base.base,
                    ConstOrV_Word64_usize::new_OpIndex((*index).value()),
                    ConstOrV_Word32_u32::new(*element_size_log2 as u32),
                )
                .base,
            );
            *element_size_log2 = 0;
        }
        if !Self::CanEncodeOffset(this, *offset, (*kind).tagged_base()) {
            let mut displacement = *offset as isize;
            if (*kind).tagged_base() {
                (*kind).set_tagged_base(false);
                displacement = (displacement as usize).wrapping_sub(kHeapObjectTag as usize) as isize;
                *base = AssemblerOpInterface_0be2::BitcastHeapObjectToWordPtr(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_3294.base.base.base.base.base.base.base,
                    V_HeapObject::new_OpIndex(*base),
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
            if !(*index).has_value() || (*this).matcher_.MatchIntegralZero(V_Any::new_OpIndex((*index).value())) {
                *index = OptionalOpIndex::new_OpIndex(
                    AssemblerOpInterface_0be2::IntPtrConstant(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_3294.base.base.base.base.base.base.base,
                        displacement,
                    )
                    .base,
                );
                *element_size_log2 = 0;
            } else {
                if *element_size_log2 != 0 {
                    *index = OptionalOpIndex::new_OpIndex(
                        AssemblerOpInterface_0be2::WordPtrShiftLeft(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_3294.base.base.base.base.base.base.base,
                            ConstOrV_Word64_usize::new_OpIndex((*index).value()),
                            ConstOrV_Word32_u32::new(*element_size_log2 as u32),
                        )
                        .base,
                    );
                    *element_size_log2 = 0;
                }
                if displacement != 0 {
                    *index = OptionalOpIndex::new_OpIndex(
                        AssemblerOpInterface_0be2::WordPtrAdd(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_3294.base.base.base.base.base.base.base,
                            ConstOrV_Word64_usize::new_OpIndex((*index).value()),
                            ConstOrV_Word64_usize::new(displacement as usize),
                        )
                        .base,
                    );
                }
            }
        }
    }
}

impl LoadStoreSimplificationReducer_f9ee {
    #[inline]
    pub unsafe fn SimplifyLoadStore(
        this: *mut Self,
        base: *mut OpIndex,
        index: *mut OptionalOpIndex,
        kind: *mut LoadOp_Kind,
        offset: *mut i32,
        element_size_log2: *mut u8,
        allow_base_index_hoisting: bool,
    ) {
        if *element_size_log2 as i32 > LoadStoreSimplificationConfiguration::kMaxElementSizeLog2 {
            *index = OptionalOpIndex::new_OpIndex(
                AssemblerOpInterface_2b4a::WordPtrShiftLeft(
                    &raw mut (*Self::Asm(this)).base_LoadStoreSimplificationReducer_f9ee.base.base.base,
                    ConstOrV_Word64_usize::new_OpIndex((*index).value()),
                    ConstOrV_Word32_u32::new(*element_size_log2 as u32),
                )
                .base,
            );
            *element_size_log2 = 0;
        }
        if !Self::CanEncodeOffset(this, *offset, (*kind).tagged_base()) {
            let mut displacement = *offset as isize;
            if (*kind).tagged_base() {
                (*kind).set_tagged_base(false);
                displacement = (displacement as usize).wrapping_sub(kHeapObjectTag as usize) as isize;
                *base = AssemblerOpInterface_2b4a::BitcastHeapObjectToWordPtr(
                    &raw mut (*Self::Asm(this)).base_LoadStoreSimplificationReducer_f9ee.base.base.base,
                    V_HeapObject::new_OpIndex(*base),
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
            if !(*index).has_value() || (*this).matcher_.MatchIntegralZero(V_Any::new_OpIndex((*index).value())) {
                *index = OptionalOpIndex::new_OpIndex(
                    AssemblerOpInterface_2b4a::IntPtrConstant(
                        &raw mut (*Self::Asm(this)).base_LoadStoreSimplificationReducer_f9ee.base.base.base,
                        displacement,
                    )
                    .base,
                );
                *element_size_log2 = 0;
            } else {
                if *element_size_log2 != 0 {
                    *index = OptionalOpIndex::new_OpIndex(
                        AssemblerOpInterface_2b4a::WordPtrShiftLeft(
                            &raw mut (*Self::Asm(this)).base_LoadStoreSimplificationReducer_f9ee.base.base.base,
                            ConstOrV_Word64_usize::new_OpIndex((*index).value()),
                            ConstOrV_Word32_u32::new(*element_size_log2 as u32),
                        )
                        .base,
                    );
                    *element_size_log2 = 0;
                }
                if displacement != 0 {
                    *index = OptionalOpIndex::new_OpIndex(
                        AssemblerOpInterface_2b4a::WordPtrAdd(
                            &raw mut (*Self::Asm(this)).base_LoadStoreSimplificationReducer_f9ee.base.base.base,
                            ConstOrV_Word64_usize::new_OpIndex((*index).value()),
                            ConstOrV_Word64_usize::new(displacement as usize),
                        )
                        .base,
                    );
                }
            }
        }
    }
}

impl LoadStoreSimplificationReducer_e645 {
    #[inline]
    pub unsafe fn SimplifyLoadStore(
        this: *mut Self,
        base: *mut OpIndex,
        index: *mut OptionalOpIndex,
        kind: *mut LoadOp_Kind,
        offset: *mut i32,
        element_size_log2: *mut u8,
        allow_base_index_hoisting: bool,
    ) {
        if *element_size_log2 as i32 > LoadStoreSimplificationConfiguration::kMaxElementSizeLog2 {
            *index = OptionalOpIndex::new_OpIndex(
                AssemblerOpInterface_c5ae::WordPtrShiftLeft(
                    &raw mut (*Self::Asm(this)).base_LoadStoreSimplificationReducer_e645.base.base.base.base,
                    ConstOrV_Word64_usize::new_OpIndex((*index).value()),
                    ConstOrV_Word32_u32::new(*element_size_log2 as u32),
                )
                .base,
            );
            *element_size_log2 = 0;
        }
        if !Self::CanEncodeOffset(this, *offset, (*kind).tagged_base()) {
            let mut displacement = *offset as isize;
            if (*kind).tagged_base() {
                (*kind).set_tagged_base(false);
                displacement = (displacement as usize).wrapping_sub(kHeapObjectTag as usize) as isize;
                *base = AssemblerOpInterface_c5ae::BitcastHeapObjectToWordPtr(
                    &raw mut (*Self::Asm(this)).base_LoadStoreSimplificationReducer_e645.base.base.base.base,
                    V_HeapObject::new_OpIndex(*base),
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
            if !(*index).has_value() || (*this).matcher_.MatchIntegralZero(V_Any::new_OpIndex((*index).value())) {
                *index = OptionalOpIndex::new_OpIndex(
                    AssemblerOpInterface_c5ae::IntPtrConstant(
                        &raw mut (*Self::Asm(this)).base_LoadStoreSimplificationReducer_e645.base.base.base.base,
                        displacement,
                    )
                    .base,
                );
                *element_size_log2 = 0;
            } else {
                if *element_size_log2 != 0 {
                    *index = OptionalOpIndex::new_OpIndex(
                        AssemblerOpInterface_c5ae::WordPtrShiftLeft(
                            &raw mut (*Self::Asm(this)).base_LoadStoreSimplificationReducer_e645.base.base.base.base,
                            ConstOrV_Word64_usize::new_OpIndex((*index).value()),
                            ConstOrV_Word32_u32::new(*element_size_log2 as u32),
                        )
                        .base,
                    );
                    *element_size_log2 = 0;
                }
                if displacement != 0 {
                    *index = OptionalOpIndex::new_OpIndex(
                        AssemblerOpInterface_c5ae::WordPtrAdd(
                            &raw mut (*Self::Asm(this)).base_LoadStoreSimplificationReducer_e645.base.base.base.base,
                            ConstOrV_Word64_usize::new_OpIndex((*index).value()),
                            ConstOrV_Word64_usize::new(displacement as usize),
                        )
                        .base,
                    );
                }
            }
        }
    }
}
