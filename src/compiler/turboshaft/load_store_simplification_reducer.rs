// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/load-store-simplification-reducer.h

use crate::include::v8_internal::kHeapObjectTag;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerOpInterface_13d8, AssemblerOpInterface_7df2, AssemblerOpInterface_b02a, AssemblerOpInterface_ed2c,
    Assembler_GraphVisitor_46d9, Assembler_GraphVisitor_81c9, Assembler_GraphVisitor_a18e, Assembler_GraphVisitor_e513,
    EmitProjectionReducer_8c7c,
};
use crate::src::compiler::turboshaft::duplication_optimization_reducer::{
    DuplicationOptimizationReducer_4b8e, DuplicationOptimizationReducer_926a,
};
use crate::src::compiler::turboshaft::index::{
    ConstOrV_Word32_u32, ConstOrV_Word64_usize, OpIndex, OptionalOpIndex, OptionalV_Word32, OptionalV_Word64, V_Any,
    V_HeapObject, V_Word64,
};
use crate::src::compiler::turboshaft::instruction_selection_normalization_reducer::InstructionSelectionNormalizationReducer_687a;
use crate::src::compiler::turboshaft::operation_matcher::OperationMatcher;
use crate::src::compiler::turboshaft::operations::{
    AtomicWord32PairOp_Kind, ConstantOp, LoadOp_Kind, Operation, atomic_word32_pair_op_kind, constant_op_kind,
};
use crate::src::compiler::turboshaft::representations::{MemoryRepresentation, RegisterRepresentation};
use crate::src::compiler::turboshaft::uniform_reducer_adapter::{
    UniformReducerAdapter_3421, UniformReducerAdapter_7866, UniformReducerAdapter_7eb0, UniformReducerAdapter_810e,
};
use crate::src::compiler::write_barrier_kind::{WriteBarrierKind, kNoWriteBarrier};
use crate::src::copies::lib::__optional::optional::optional_AtomicMemoryOrder;
use crate::src::sandbox::trusted_pointer_tag::TrustedPointerTag;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadStoreSimplificationConfiguration {
    pub _empty: u8,
}

impl LoadStoreSimplificationConfiguration {
    // We don't want to encode INT32_MIN in the offset because instruction
    // selection might not be able to put this into an immediate operand.
    pub const kMinOffset: i32 = i32::MIN + 1;

    pub const kMaxOffset: i32 = i32::MAX;

    // Turboshaft's loads and stores follow the pattern of
    // *(base + index * element_size_log2 + displacement), but architectures
    // typically support only a limited `element_size_log2`.
    pub const kMaxElementSizeLog2: i32 = 3;
}

// This reducer simplifies Turboshaft's "complex" loads and stores into
// simplified ones that are supported on the given target architecture.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadStoreSimplificationReducer_43e9 {
    pub base: DuplicationOptimizationReducer_926a,
    pub matcher_: OperationMatcher,
}

impl LoadStoreSimplificationReducer_43e9 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        DuplicationOptimizationReducer_926a::ctor(this as *mut DuplicationOptimizationReducer_926a);
        (*this).matcher_ = OperationMatcher::new(Assembler_GraphVisitor_81c9::output_graph(Self::Asm(this)));
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        DuplicationOptimizationReducer_926a::dtor(this as *mut DuplicationOptimizationReducer_926a);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadStoreSimplificationReducer_c220 {
    pub base: DuplicationOptimizationReducer_4b8e,
    pub matcher_: OperationMatcher,
}

impl LoadStoreSimplificationReducer_c220 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        DuplicationOptimizationReducer_4b8e::ctor(this as *mut DuplicationOptimizationReducer_4b8e);
        (*this).matcher_ = OperationMatcher::new(Assembler_GraphVisitor_46d9::output_graph(Self::Asm(this)));
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        DuplicationOptimizationReducer_4b8e::dtor(this as *mut DuplicationOptimizationReducer_4b8e);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadStoreSimplificationReducer_c8da {
    pub base: EmitProjectionReducer_8c7c,
    pub matcher_: OperationMatcher,
}

impl LoadStoreSimplificationReducer_c8da {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        EmitProjectionReducer_8c7c::ctor(this as *mut EmitProjectionReducer_8c7c);
        (*this).matcher_ = OperationMatcher::new(Assembler_GraphVisitor_a18e::output_graph(Self::Asm(this)));
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { EmitProjectionReducer_8c7c::dtor(this as *mut EmitProjectionReducer_8c7c); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadStoreSimplificationReducer_a95e {
    pub base: InstructionSelectionNormalizationReducer_687a,
    pub matcher_: OperationMatcher,
}

impl LoadStoreSimplificationReducer_a95e {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        InstructionSelectionNormalizationReducer_687a::ctor(this as *mut InstructionSelectionNormalizationReducer_687a);
        (*this).matcher_ = OperationMatcher::new(Assembler_GraphVisitor_e513::output_graph(Self::Asm(this)));
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        InstructionSelectionNormalizationReducer_687a::dtor(this as *mut InstructionSelectionNormalizationReducer_687a);
    }
}

impl LoadStoreSimplificationReducer_43e9 {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_81c9 {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_81c9
    }
}

impl LoadStoreSimplificationReducer_c220 {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_46d9 {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_46d9
    }
}

impl LoadStoreSimplificationReducer_c8da {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_a18e {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_a18e
    }
}

impl LoadStoreSimplificationReducer_a95e {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_e513 {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_e513
    }
}

impl LoadStoreSimplificationReducer_43e9 {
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
        UniformReducerAdapter_7866::ReduceLoad_OpIndex_20c8(
            this as *mut UniformReducerAdapter_7866,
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

impl LoadStoreSimplificationReducer_c220 {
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
        UniformReducerAdapter_7eb0::ReduceLoad_OpIndex_b433(
            this as *mut UniformReducerAdapter_7eb0,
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

impl LoadStoreSimplificationReducer_c8da {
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
        UniformReducerAdapter_810e::ReduceLoad_OpIndex_1916(
            this as *mut UniformReducerAdapter_810e,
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

impl LoadStoreSimplificationReducer_a95e {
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
}

impl LoadStoreSimplificationReducer_43e9 {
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
            && Operation::Is_ConstantOp(Assembler_GraphVisitor_81c9::Get(Self::Asm(this), base))
        {
            let const_base: *const ConstantOp =
                Operation::Cast_ConstantOp_const(Assembler_GraphVisitor_81c9::Get(Self::Asm(this), base));
            if ConstantOp::IsIntegral(const_base) || (*const_base).kind == constant_op_kind::kSmi {
                AssemblerOpInterface_13d8::Unreachable(
                    &raw mut (*Self::Asm(this))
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
        UniformReducerAdapter_7866::ReduceStore_OpIndex_8cf7(
            this as *mut UniformReducerAdapter_7866,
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

impl LoadStoreSimplificationReducer_c220 {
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
            && Operation::Is_ConstantOp(Assembler_GraphVisitor_46d9::Get(Self::Asm(this), base))
        {
            let const_base: *const ConstantOp =
                Operation::Cast_ConstantOp_const(Assembler_GraphVisitor_46d9::Get(Self::Asm(this), base));
            if ConstantOp::IsIntegral(const_base) || (*const_base).kind == constant_op_kind::kSmi {
                AssemblerOpInterface_7df2::Unreachable(
                    &raw mut (*Self::Asm(this))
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
        UniformReducerAdapter_7eb0::ReduceStore_OpIndex_4c6d(
            this as *mut UniformReducerAdapter_7eb0,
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

impl LoadStoreSimplificationReducer_c8da {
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
            && Operation::Is_ConstantOp(Assembler_GraphVisitor_a18e::Get(Self::Asm(this), base))
        {
            let const_base: *const ConstantOp =
                Operation::Cast_ConstantOp_const(Assembler_GraphVisitor_a18e::Get(Self::Asm(this), base));
            if ConstantOp::IsIntegral(const_base) || (*const_base).kind == constant_op_kind::kSmi {
                AssemblerOpInterface_b02a::Unreachable(
                    &raw mut (*Self::Asm(this))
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
        UniformReducerAdapter_810e::ReduceStore_OpIndex_72b5(
            this as *mut UniformReducerAdapter_810e,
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

impl LoadStoreSimplificationReducer_a95e {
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
            && Operation::Is_ConstantOp(Assembler_GraphVisitor_e513::Get(Self::Asm(this), base))
        {
            let const_base: *const ConstantOp =
                Operation::Cast_ConstantOp_const(Assembler_GraphVisitor_e513::Get(Self::Asm(this), base));
            if ConstantOp::IsIntegral(const_base) || (*const_base).kind == constant_op_kind::kSmi {
                AssemblerOpInterface_ed2c::Unreachable(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_0378.base.base.base.base.base.base.base.base,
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
}

impl LoadStoreSimplificationReducer_43e9 {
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
                index = OptionalV_Word64::new_Word64(AssemblerOpInterface_13d8::IntPtrConstant(
                    &raw mut (*Self::Asm(this))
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
                index = OptionalV_Word64::new_Word64(AssemblerOpInterface_13d8::WordPtrAdd(
                    &raw mut (*Self::Asm(this))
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
                    ConstOrV_Word64_usize::new_Word64(index.value()),
                    ConstOrV_Word64_usize::new(offset as usize),
                ));
                offset = 0;
            }
        }
        UniformReducerAdapter_7866::ReduceAtomicWord32Pair_V_Word64_4e06(
            this as *mut UniformReducerAdapter_7866,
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

impl LoadStoreSimplificationReducer_c220 {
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
                index = OptionalV_Word64::new_Word64(AssemblerOpInterface_7df2::IntPtrConstant(
                    &raw mut (*Self::Asm(this))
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
                index = OptionalV_Word64::new_Word64(AssemblerOpInterface_7df2::WordPtrAdd(
                    &raw mut (*Self::Asm(this))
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
                    ConstOrV_Word64_usize::new_Word64(index.value()),
                    ConstOrV_Word64_usize::new(offset as usize),
                ));
                offset = 0;
            }
        }
        UniformReducerAdapter_7eb0::ReduceAtomicWord32Pair_V_Word64_8ca6(
            this as *mut UniformReducerAdapter_7eb0,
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

impl LoadStoreSimplificationReducer_c8da {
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
                index = OptionalV_Word64::new_Word64(AssemblerOpInterface_b02a::IntPtrConstant(
                    &raw mut (*Self::Asm(this))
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
                index = OptionalV_Word64::new_Word64(AssemblerOpInterface_b02a::WordPtrAdd(
                    &raw mut (*Self::Asm(this))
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
                    ConstOrV_Word64_usize::new_Word64(index.value()),
                    ConstOrV_Word64_usize::new(offset as usize),
                ));
                offset = 0;
            }
        }
        UniformReducerAdapter_810e::ReduceAtomicWord32Pair_V_Word64_769a(
            this as *mut UniformReducerAdapter_810e,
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

impl LoadStoreSimplificationReducer_a95e {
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
                index = OptionalV_Word64::new_Word64(AssemblerOpInterface_ed2c::IntPtrConstant(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_0378.base.base.base.base.base.base.base.base,
                    offset as isize,
                ));
                offset = 0;
            } else if offset != 0 {
                index = OptionalV_Word64::new_Word64(AssemblerOpInterface_ed2c::WordPtrAdd(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_0378.base.base.base.base.base.base.base.base,
                    ConstOrV_Word64_usize::new_Word64(index.value()),
                    ConstOrV_Word64_usize::new(offset as usize),
                ));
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
}

impl LoadStoreSimplificationReducer_43e9 {
    #[inline]
    pub unsafe fn CanEncodeOffset(this: *const Self, offset: i32, tagged_base: bool) -> bool {
        // If the base is tagged we also need to subtract the kHeapObjectTag
        // eventually.
        let min: i32 =
            LoadStoreSimplificationConfiguration::kMinOffset.wrapping_add(if tagged_base { kHeapObjectTag } else { 0 });
        min <= offset && offset <= LoadStoreSimplificationConfiguration::kMaxOffset
    }
}

impl LoadStoreSimplificationReducer_c220 {
    #[inline]
    pub unsafe fn CanEncodeOffset(this: *const Self, offset: i32, tagged_base: bool) -> bool {
        // If the base is tagged we also need to subtract the kHeapObjectTag
        // eventually.
        let min: i32 =
            LoadStoreSimplificationConfiguration::kMinOffset.wrapping_add(if tagged_base { kHeapObjectTag } else { 0 });
        min <= offset && offset <= LoadStoreSimplificationConfiguration::kMaxOffset
    }
}

impl LoadStoreSimplificationReducer_c8da {
    #[inline]
    pub unsafe fn CanEncodeOffset(this: *const Self, offset: i32, tagged_base: bool) -> bool {
        // If the base is tagged we also need to subtract the kHeapObjectTag
        // eventually.
        let min: i32 =
            LoadStoreSimplificationConfiguration::kMinOffset.wrapping_add(if tagged_base { kHeapObjectTag } else { 0 });
        min <= offset && offset <= LoadStoreSimplificationConfiguration::kMaxOffset
    }
}

impl LoadStoreSimplificationReducer_a95e {
    #[inline]
    pub unsafe fn CanEncodeOffset(this: *const Self, offset: i32, tagged_base: bool) -> bool {
        // If the base is tagged we also need to subtract the kHeapObjectTag
        // eventually.
        let min: i32 =
            LoadStoreSimplificationConfiguration::kMinOffset.wrapping_add(if tagged_base { kHeapObjectTag } else { 0 });
        min <= offset && offset <= LoadStoreSimplificationConfiguration::kMaxOffset
    }
}

impl LoadStoreSimplificationReducer_43e9 {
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
                AssemblerOpInterface_13d8::WordPtrShiftLeft(
                    &raw mut (*Self::Asm(this))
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
                *base = AssemblerOpInterface_13d8::BitcastHeapObjectToWordPtr(
                    &raw mut (*Self::Asm(this))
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
                    AssemblerOpInterface_13d8::IntPtrConstant(
                        &raw mut (*Self::Asm(this))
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
                    *index = OptionalOpIndex::new_OpIndex(
                        AssemblerOpInterface_13d8::WordPtrShiftLeft(
                            &raw mut (*Self::Asm(this))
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
                            ConstOrV_Word64_usize::new_OpIndex((*index).value()),
                            ConstOrV_Word32_u32::new(*element_size_log2 as u32),
                        )
                        .base,
                    );
                    *element_size_log2 = 0;
                }
                if displacement != 0 {
                    *index = OptionalOpIndex::new_OpIndex(
                        AssemblerOpInterface_13d8::WordPtrAdd(
                            &raw mut (*Self::Asm(this))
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

impl LoadStoreSimplificationReducer_c220 {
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
                AssemblerOpInterface_7df2::WordPtrShiftLeft(
                    &raw mut (*Self::Asm(this))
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
                *base = AssemblerOpInterface_7df2::BitcastHeapObjectToWordPtr(
                    &raw mut (*Self::Asm(this))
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
                    AssemblerOpInterface_7df2::IntPtrConstant(
                        &raw mut (*Self::Asm(this))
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
                    *index = OptionalOpIndex::new_OpIndex(
                        AssemblerOpInterface_7df2::WordPtrShiftLeft(
                            &raw mut (*Self::Asm(this))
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
                            ConstOrV_Word64_usize::new_OpIndex((*index).value()),
                            ConstOrV_Word32_u32::new(*element_size_log2 as u32),
                        )
                        .base,
                    );
                    *element_size_log2 = 0;
                }
                if displacement != 0 {
                    *index = OptionalOpIndex::new_OpIndex(
                        AssemblerOpInterface_7df2::WordPtrAdd(
                            &raw mut (*Self::Asm(this))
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

impl LoadStoreSimplificationReducer_c8da {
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
                AssemblerOpInterface_b02a::WordPtrShiftLeft(
                    &raw mut (*Self::Asm(this))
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
                *base = AssemblerOpInterface_b02a::BitcastHeapObjectToWordPtr(
                    &raw mut (*Self::Asm(this))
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
                    AssemblerOpInterface_b02a::IntPtrConstant(
                        &raw mut (*Self::Asm(this))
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
                    *index = OptionalOpIndex::new_OpIndex(
                        AssemblerOpInterface_b02a::WordPtrShiftLeft(
                            &raw mut (*Self::Asm(this))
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
                            ConstOrV_Word64_usize::new_OpIndex((*index).value()),
                            ConstOrV_Word32_u32::new(*element_size_log2 as u32),
                        )
                        .base,
                    );
                    *element_size_log2 = 0;
                }
                if displacement != 0 {
                    *index = OptionalOpIndex::new_OpIndex(
                        AssemblerOpInterface_b02a::WordPtrAdd(
                            &raw mut (*Self::Asm(this))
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

impl LoadStoreSimplificationReducer_a95e {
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
                AssemblerOpInterface_ed2c::WordPtrShiftLeft(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_0378.base.base.base.base.base.base.base.base,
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
                *base = AssemblerOpInterface_ed2c::BitcastHeapObjectToWordPtr(
                    &raw mut (*Self::Asm(this)).base_GraphVisitor_0378.base.base.base.base.base.base.base.base,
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
                    AssemblerOpInterface_ed2c::IntPtrConstant(
                        &raw mut (*Self::Asm(this)).base_GraphVisitor_0378.base.base.base.base.base.base.base.base,
                        displacement,
                    )
                    .base,
                );
                *element_size_log2 = 0;
            } else {
                if *element_size_log2 != 0 {
                    *index = OptionalOpIndex::new_OpIndex(
                        AssemblerOpInterface_ed2c::WordPtrShiftLeft(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_0378.base.base.base.base.base.base.base.base,
                            ConstOrV_Word64_usize::new_OpIndex((*index).value()),
                            ConstOrV_Word32_u32::new(*element_size_log2 as u32),
                        )
                        .base,
                    );
                    *element_size_log2 = 0;
                }
                if displacement != 0 {
                    *index = OptionalOpIndex::new_OpIndex(
                        AssemblerOpInterface_ed2c::WordPtrAdd(
                            &raw mut (*Self::Asm(this)).base_GraphVisitor_0378.base.base.base.base.base.base.base.base,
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
