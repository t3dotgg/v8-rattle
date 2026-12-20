// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/uniform-reducer-adapter.h

use crate::include::v8_internal::ExternalPointerTag;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::src::base::vector::base_Vector_d161b;
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::common::globals::{AllocationAlignment, AllocationType, BranchHint};
use crate::src::compiler::turboshaft::assembler::{
    AssemblerOpInterface, EmitProjectionReducer_5904, GraphEmitter_b11c, ReducerBase,
};
use crate::src::compiler::turboshaft::deopt_data::FrameStateData;
use crate::src::compiler::turboshaft::graph::Block;
use crate::src::compiler::turboshaft::index::{
    Any, CallTarget, Float, FloatWithBits, LazyFrameState, None_, OpIndex, OptionalOpIndex, OptionalV, V, WordWithBits,
};
use crate::src::compiler::turboshaft::operations::{
    ChangeOp_Assumption, ChangeOp_Kind, ComparisonOp_Kind, ConstantOp_Kind, ConstantOp_Storage, FloatUnaryOp_Kind,
    FrameConstantOp_Kind, LoadOp_Kind, OpEffects, OverflowCheckedBinopOp_Kind, TSCallDescriptor, TaggedBitcastOp_Kind,
};
use crate::src::compiler::turboshaft::representations::{
    FloatRepresentation, MemoryRepresentation, RegisterRepresentation, WordRepresentation,
};
use crate::src::compiler::turboshaft::uniform_reducer_adapter::UniformReducerAdapter_7556;
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::tagged::Tagged_Smi;
use crate::src::sandbox::trusted_pointer_tag::TrustedPointerTag;
use crate::src::utils::boxed_float::{Float32, Float64};
use crate::src::wasm::value_type::ModuleTypeIndex;

impl UniformReducerAdapter_7556 {
    #[inline]
    pub unsafe fn turboshaft_ctor_c0387(this: *mut Self) {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_b11c>>::turboshaft_ctor_1570_6a22c(
            this as *mut AssemblerOpInterface<ReducerBase<GraphEmitter_b11c>>,
        );
    }

    #[inline]
    pub unsafe fn ReduceAllocate_V_Word64_bca9(
        this: *mut Self,
        args: V<WordWithBits<64>>,
        args_2: AllocationType,
        args_3: AllocationAlignment,
    ) -> OpIndex {
        EmitProjectionReducer_5904::ReduceOperation_184_d4ef(
            this as *mut EmitProjectionReducer_5904,
            args,
            args_2,
            args_3,
        )
    }

    #[inline]
    pub unsafe fn ReduceBranch_V_Word32_b463(
        this: *mut Self,
        args: V<WordWithBits<32>>,
        args_2: *mut Block,
        args_3: *mut Block,
        args_4: BranchHint,
    ) -> OpIndex {
        EmitProjectionReducer_5904::ReduceOperation_5_f119(
            this as *mut EmitProjectionReducer_5904,
            args,
            args_2,
            args_3,
            args_4,
        )
    }

    #[inline]
    pub unsafe fn ReduceCall_V_CallTarget_2af9(
        this: *mut Self,
        args: V<CallTarget>,
        args_2: OptionalV<LazyFrameState>,
        args_3: base_Vector_d161b<OpIndex>,
        args_4: *const TSCallDescriptor,
        args_5: OpEffects,
    ) -> OpIndex {
        EmitProjectionReducer_5904::ReduceOperation_102_cda1(
            this as *mut EmitProjectionReducer_5904,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        )
    }

    #[inline]
    pub unsafe fn ReduceChange_V_Float64_Kind_0893(
        this: *mut Self,
        args: V<FloatWithBits<64>>,
        args_2: ChangeOp_Kind,
        args_3: ChangeOp_Assumption,
        args_4: FloatRepresentation,
        args_5: WordRepresentation,
    ) -> OpIndex {
        EmitProjectionReducer_5904::ReduceOperation_76_4413(
            this as *mut EmitProjectionReducer_5904,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        )
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceComment_const_i8_ptr_i8_ptr_147_b1387(this: *mut Self, args: *const i8) -> OpIndex {
        EmitProjectionReducer_5904::ReduceOperation_112_ac63(this as *mut EmitProjectionReducer_5904, args)
    }

    #[inline]
    pub unsafe fn ReduceComparison_OpIndex_OpIndex_9af4(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: ComparisonOp_Kind,
        args_4: RegisterRepresentation,
    ) -> OpIndex {
        EmitProjectionReducer_5904::ReduceOperation_75_d069(
            this as *mut EmitProjectionReducer_5904,
            args,
            args_2,
            args_3,
            args_4,
        )
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceConstant_Kind_usize_Kind_usize_147_aa12d(
        this: *mut Self,
        args: ConstantOp_Kind,
        args_2: usize,
    ) -> OpIndex {
        EmitProjectionReducer_5904::ReduceOperation_82_c21e(this as *mut EmitProjectionReducer_5904, args, args_2)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceConstant_Kind_ExternalReference_Kind_ExternalReference_147_49464(
        this: *mut Self,
        args: ConstantOp_Kind,
        args_2: ExternalReference,
    ) -> OpIndex {
        EmitProjectionReducer_5904::ReduceOperation_82_42e9(this as *mut EmitProjectionReducer_5904, args, args_2)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceConstant_Kind_Float32_Kind_Float32_147_f6844(
        this: *mut Self,
        args: ConstantOp_Kind,
        args_2: Float32,
    ) -> OpIndex {
        EmitProjectionReducer_5904::ReduceOperation_82_7a2d(this as *mut EmitProjectionReducer_5904, args, args_2)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceConstant_Kind_Float64_Kind_Float64_147_0464f(
        this: *mut Self,
        args: ConstantOp_Kind,
        args_2: Float64,
    ) -> OpIndex {
        EmitProjectionReducer_5904::ReduceOperation_82_8715(this as *mut EmitProjectionReducer_5904, args, args_2)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceConstant_Kind_Tagged_Smi_Kind_Tagged_Smi_147_22127(
        this: *mut Self,
        args: ConstantOp_Kind,
        args_2: Tagged_Smi,
    ) -> OpIndex {
        EmitProjectionReducer_5904::ReduceOperation_82_6d67(this as *mut EmitProjectionReducer_5904, args, args_2)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceConstant_Kind_Storage_Kind_Storage_147_3fde1(
        this: *mut Self,
        args: ConstantOp_Kind,
        args_2: ConstantOp_Storage,
    ) -> OpIndex {
        EmitProjectionReducer_5904::ReduceOperation_82_67c1(this as *mut EmitProjectionReducer_5904, args, args_2)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceFloatUnary_V_Float_Kind_FloatRepresentation_V_Float_Kind_FloatRepresentation_147_839fd(
        this: *mut Self,
        args: V<Float>,
        args_2: FloatUnaryOp_Kind,
        args_3: FloatRepresentation,
    ) -> OpIndex {
        EmitProjectionReducer_5904::ReduceOperation_73_ba3c(
            this as *mut EmitProjectionReducer_5904,
            args,
            args_2,
            args_3,
        )
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceFrameConstant_Kind_Kind_147_a713c(
        this: *mut Self,
        args: FrameConstantOp_Kind,
    ) -> OpIndex {
        EmitProjectionReducer_5904::ReduceOperation_92_0bde(this as *mut EmitProjectionReducer_5904, args)
    }

    #[inline]
    pub unsafe fn ReduceFrameState_45c7(
        this: *mut Self,
        args: base_Vector_d161b<OpIndex>,
        args_2: bool,
        args_3: *const FrameStateData,
    ) -> OpIndex {
        EmitProjectionReducer_5904::ReduceOperation_101_3f56(
            this as *mut EmitProjectionReducer_5904,
            args,
            args_2,
            args_3,
        )
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceGoto_Block_ptr_bool_Block_ptr_bool_147_2f54b(
        this: *mut Self,
        args: *mut Block,
        args_2: bool,
    ) -> OpIndex {
        EmitProjectionReducer_5904::ReduceOperation_1_c90d(this as *mut EmitProjectionReducer_5904, args, args_2)
    }

    #[inline]
    pub unsafe fn ReduceLoad_OpIndex_03bb(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: LoadOp_Kind,
        args_4: MemoryRepresentation,
        args_5: RegisterRepresentation,
        args_6: i32,
        args_7: u8,
    ) -> OpIndex {
        EmitProjectionReducer_5904::ReduceOperation_84_e577(
            this as *mut EmitProjectionReducer_5904,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
        )
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceLoadExternalPointer_V_Word32_ExternalPointerTag_V_Word32_ExternalPointerTag_147_c55f0(
        this: *mut Self,
        args: V<WordWithBits<32>>,
        args_2: ExternalPointerTag,
    ) -> OpIndex {
        EmitProjectionReducer_5904::ReduceOperation_187_437a(this as *mut EmitProjectionReducer_5904, args, args_2)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceLoadRootRegister_147_bef44(this: *mut Self) -> OpIndex {
        EmitProjectionReducer_5904::ReduceOperation_83_ed7c(this as *mut EmitProjectionReducer_5904)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceMakeTuple_Vector_const_V_Any_Vector_const_V_Any_147_82af0(
        this: *mut Self,
        args: base_Vector_d161b<V<Any>>,
    ) -> OpIndex {
        EmitProjectionReducer_5904::ReduceOperation_105_c879(this as *mut EmitProjectionReducer_5904, args)
    }

    #[inline]
    pub unsafe fn ReduceOverflowCheckedBinop_V_Word32_818d(
        this: *mut Self,
        args: V<WordWithBits<32>>,
        args_2: V<WordWithBits<32>>,
        args_3: OverflowCheckedBinopOp_Kind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        EmitProjectionReducer_5904::ReduceOperation_70_47e8(
            this as *mut EmitProjectionReducer_5904,
            args,
            args_2,
            args_3,
            args_4,
        )
    }

    #[inline]
    pub unsafe fn ReduceParameter_i32_9c5f(
        this: *mut Self,
        args: i32,
        args_2: RegisterRepresentation,
        args_3: *const i8,
    ) -> OpIndex {
        EmitProjectionReducer_5904::ReduceOperation_88_dda3(
            this as *mut EmitProjectionReducer_5904,
            args,
            args_2,
            args_3,
        )
    }

    #[inline]
    pub unsafe fn turboshaft_ReducePendingLoopPhi_OpIndex_RegisterRepresentation_OpIndex_RegisterRepresentation_147_0febf(
        this: *mut Self,
        args: OpIndex,
        args_2: RegisterRepresentation,
    ) -> OpIndex {
        EmitProjectionReducer_5904::ReduceOperation_81_788a(this as *mut EmitProjectionReducer_5904, args, args_2)
    }

    #[inline]
    pub unsafe fn ReducePhi_786e(
        this: *mut Self,
        args: base_Vector_d161b<OpIndex>,
        args_2: RegisterRepresentation,
    ) -> OpIndex {
        EmitProjectionReducer_5904::ReduceOperation_100_76ff(this as *mut EmitProjectionReducer_5904, args, args_2)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceProjection_V_Any_u16_RegisterRepresentation_V_Any_u16_RegisterRepresentation_147_cf88e(
        this: *mut Self,
        args: V<Any>,
        args_2: u16,
        args_3: RegisterRepresentation,
    ) -> OpIndex {
        EmitProjectionReducer_5904::ReduceOperation_106_0eff(
            this as *mut EmitProjectionReducer_5904,
            args,
            args_2,
            args_3,
        )
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceRttCanon_V_FixedArray_ModuleTypeIndex_V_FixedArray_ModuleTypeIndex_147_1fa73(
        this: *mut Self,
        args: V<FixedArray>,
        args_2: ModuleTypeIndex,
    ) -> OpIndex {
        EmitProjectionReducer_5904::ReduceOperation_18_7bf7(this as *mut EmitProjectionReducer_5904, args, args_2)
    }

    #[inline]
    pub unsafe fn ReduceStore_OpIndex_496a(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: OpIndex,
        args_4: LoadOp_Kind,
        args_5: MemoryRepresentation,
        args_6: WriteBarrierKind,
        args_7: __Cr_optional_15d95<u8>,
        args_8: i32,
        args_9: u8,
        args_10: bool,
        args_11: TrustedPointerTag,
    ) -> OpIndex {
        EmitProjectionReducer_5904::ReduceOperation_86_2e8c(
            this as *mut EmitProjectionReducer_5904,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
            args_9,
            args_10,
            args_11,
        )
    }

    #[inline]
    pub unsafe fn ReduceTaggedBitcast_OpIndex_aad7(
        this: *mut Self,
        args: OpIndex,
        args_2: RegisterRepresentation,
        args_3: RegisterRepresentation,
        args_4: TaggedBitcastOp_Kind,
    ) -> OpIndex {
        EmitProjectionReducer_5904::ReduceOperation_79_d575(
            this as *mut EmitProjectionReducer_5904,
            args,
            args_2,
            args_3,
            args_4,
        )
    }

    #[inline]
    pub unsafe fn ReduceTailCall_V_CallTarget_9069(
        this: *mut Self,
        args: V<CallTarget>,
        args_2: base_Vector_d161b<OpIndex>,
        args_3: *const TSCallDescriptor,
    ) -> OpIndex {
        EmitProjectionReducer_5904::ReduceOperation_2_583a(
            this as *mut EmitProjectionReducer_5904,
            args,
            args_2,
            args_3,
        )
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceUnreachable_147_7e2b2(this: *mut Self) -> OpIndex {
        EmitProjectionReducer_5904::turboshaft_ReduceOperation_3_ReduceUnreachableContinuation_1135_4acb8(
            this as *mut EmitProjectionReducer_5904,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniformReducerAdapter_7556_ReduceAllocateContinuation {
    pub this__: *mut AssemblerOpInterface<ReducerBase<GraphEmitter_b11c>>,
}

impl UniformReducerAdapter_7556_ReduceAllocateContinuation {
    #[inline]
    pub unsafe fn Reduce_V_Word64_5805(
        self,
        args: V<WordWithBits<64>>,
        args_2: AllocationType,
        args_3: AllocationAlignment,
    ) -> OpIndex {
        GraphEmitter_b11c::ReduceAllocate_V_Word64_020c(self.this__ as *mut GraphEmitter_b11c, args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn new(_this: *mut AssemblerOpInterface<ReducerBase<GraphEmitter_b11c>>) -> Self {
        Self { this__: _this }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniformReducerAdapter_7556_ReduceBranchContinuation {
    pub this__: *mut AssemblerOpInterface<ReducerBase<GraphEmitter_b11c>>,
}

impl UniformReducerAdapter_7556_ReduceBranchContinuation {
    #[inline]
    pub unsafe fn Reduce_V_Word32_e88b(
        self,
        args: V<WordWithBits<32>>,
        args_2: *mut Block,
        args_3: *mut Block,
        args_4: BranchHint,
    ) -> V<None_> {
        ReducerBase::<GraphEmitter_b11c>::turboshaft_ReduceBranch_V_Word32_Block_ptr_Block_ptr_BranchHint_31bb4(
            self.this__ as *mut ReducerBase<GraphEmitter_b11c>,
            args,
            args_2,
            args_3,
            args_4,
        )
    }

    #[inline]
    pub unsafe fn new(_this: *mut AssemblerOpInterface<ReducerBase<GraphEmitter_b11c>>) -> Self {
        Self { this__: _this }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniformReducerAdapter_7556_ReduceCallContinuation {
    pub this__: *mut AssemblerOpInterface<ReducerBase<GraphEmitter_b11c>>,
}

impl UniformReducerAdapter_7556_ReduceCallContinuation {
    #[inline]
    pub unsafe fn Reduce_V_CallTarget_2a11(
        self,
        args: V<CallTarget>,
        args_2: OptionalV<LazyFrameState>,
        args_3: base_Vector_d161b<OpIndex>,
        args_4: *const TSCallDescriptor,
        args_5: OpEffects,
    ) -> V<Any> {
        ReducerBase::<GraphEmitter_b11c>::turboshaft_ReduceCall_V_CallTarget_OptionalV_LazyFrameState_Vector_co_5c2d6(
            self.this__ as *mut ReducerBase<GraphEmitter_b11c>,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        )
    }

    #[inline]
    pub unsafe fn new(_this: *mut AssemblerOpInterface<ReducerBase<GraphEmitter_b11c>>) -> Self {
        Self { this__: _this }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniformReducerAdapter_7556_ReduceChangeContinuation {
    pub this__: *mut AssemblerOpInterface<ReducerBase<GraphEmitter_b11c>>,
}

impl UniformReducerAdapter_7556_ReduceChangeContinuation {
    #[inline]
    pub unsafe fn Reduce_V_Float64_Kind_7281(
        self,
        args: V<FloatWithBits<64>>,
        args_2: ChangeOp_Kind,
        args_3: ChangeOp_Assumption,
        args_4: FloatRepresentation,
        args_5: WordRepresentation,
    ) -> OpIndex {
        GraphEmitter_b11c::ReduceChange_V_Float64_Kind_a250(
            self.this__ as *mut GraphEmitter_b11c,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        )
    }

    #[inline]
    pub unsafe fn new(_this: *mut AssemblerOpInterface<ReducerBase<GraphEmitter_b11c>>) -> Self {
        Self { this__: _this }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniformReducerAdapter_7556_ReduceCommentContinuation {
    pub this__: *mut AssemblerOpInterface<ReducerBase<GraphEmitter_b11c>>,
}

impl UniformReducerAdapter_7556_ReduceCommentContinuation {
    #[inline]
    pub unsafe fn Reduce_const_i8_ptr(self, args: *const i8) -> OpIndex {
        GraphEmitter_b11c::turboshaft_ReduceComment_const_i8_ptr_i8_ptr_1243_1f7a2(
            self.this__ as *mut GraphEmitter_b11c,
            args,
        )
    }

    #[inline]
    pub unsafe fn new(_this: *mut AssemblerOpInterface<ReducerBase<GraphEmitter_b11c>>) -> Self {
        Self { this__: _this }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniformReducerAdapter_7556_ReduceComparisonContinuation {
    pub this__: *mut AssemblerOpInterface<ReducerBase<GraphEmitter_b11c>>,
}

impl UniformReducerAdapter_7556_ReduceComparisonContinuation {
    #[inline]
    pub unsafe fn Reduce_OpIndex_OpIndex_19f2(
        self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: ComparisonOp_Kind,
        args_4: RegisterRepresentation,
    ) -> OpIndex {
        GraphEmitter_b11c::ReduceComparison_OpIndex_OpIndex_a4de(
            self.this__ as *mut GraphEmitter_b11c,
            args,
            args_2,
            args_3,
            args_4,
        )
    }

    #[inline]
    pub unsafe fn new(_this: *mut AssemblerOpInterface<ReducerBase<GraphEmitter_b11c>>) -> Self {
        Self { this__: _this }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniformReducerAdapter_7556_ReduceConstantContinuation {
    pub this__: *mut AssemblerOpInterface<ReducerBase<GraphEmitter_b11c>>,
}

impl UniformReducerAdapter_7556_ReduceConstantContinuation {
    #[inline]
    pub unsafe fn Reduce_Kind_usize(self, args: ConstantOp_Kind, args_2: usize) -> OpIndex {
        GraphEmitter_b11c::turboshaft_ReduceConstant_Kind_usize_Kind_usize_1243_1518d(
            self.this__ as *mut GraphEmitter_b11c,
            args,
            args_2,
        )
    }

    #[inline]
    pub unsafe fn Reduce_Kind_ExternalReference(self, args: ConstantOp_Kind, args_2: ExternalReference) -> OpIndex {
        GraphEmitter_b11c::turboshaft_ReduceConstant_Kind_ExternalReference_Kind_ExternalReference_1243_409a9(
            self.this__ as *mut GraphEmitter_b11c,
            args,
            args_2,
        )
    }

    #[inline]
    pub unsafe fn Reduce_Kind_Float32(self, args: ConstantOp_Kind, args_2: Float32) -> OpIndex {
        GraphEmitter_b11c::turboshaft_ReduceConstant_Kind_Float32_Kind_Float32_1243_e2a79(
            self.this__ as *mut GraphEmitter_b11c,
            args,
            args_2,
        )
    }

    #[inline]
    pub unsafe fn Reduce_Kind_Float64(self, args: ConstantOp_Kind, args_2: Float64) -> OpIndex {
        GraphEmitter_b11c::turboshaft_ReduceConstant_Kind_Float64_Kind_Float64_1243_402a0(
            self.this__ as *mut GraphEmitter_b11c,
            args,
            args_2,
        )
    }

    #[inline]
    pub unsafe fn Reduce_Kind_Tagged_Smi(self, args: ConstantOp_Kind, args_2: Tagged_Smi) -> OpIndex {
        GraphEmitter_b11c::turboshaft_ReduceConstant_Kind_Tagged_Smi_Kind_Tagged_Smi_1243_bb9af(
            self.this__ as *mut GraphEmitter_b11c,
            args,
            args_2,
        )
    }

    #[inline]
    pub unsafe fn Reduce_Kind_Storage(self, args: ConstantOp_Kind, args_2: ConstantOp_Storage) -> OpIndex {
        GraphEmitter_b11c::turboshaft_ReduceConstant_Kind_Storage_Kind_Storage_1243_57061(
            self.this__ as *mut GraphEmitter_b11c,
            args,
            args_2,
        )
    }

    #[inline]
    pub unsafe fn new(_this: *mut AssemblerOpInterface<ReducerBase<GraphEmitter_b11c>>) -> Self {
        Self { this__: _this }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniformReducerAdapter_7556_ReduceFloatBinopContinuation {
    pub this__: *mut AssemblerOpInterface<ReducerBase<GraphEmitter_b11c>>,
}

impl UniformReducerAdapter_7556_ReduceFloatBinopContinuation {
    #[inline]
    pub unsafe fn new(_this: *mut AssemblerOpInterface<ReducerBase<GraphEmitter_b11c>>) -> Self {
        Self { this__: _this }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniformReducerAdapter_7556_ReduceFloatUnaryContinuation {
    pub this__: *mut AssemblerOpInterface<ReducerBase<GraphEmitter_b11c>>,
}

impl UniformReducerAdapter_7556_ReduceFloatUnaryContinuation {
    #[inline]
    pub unsafe fn Reduce_V_Float_Kind_FloatRepresentation(
        self,
        args: V<Float>,
        args_2: FloatUnaryOp_Kind,
        args_3: FloatRepresentation,
    ) -> OpIndex {
        GraphEmitter_b11c::turboshaft_ReduceFloatUnary_V_Float_Kind_FloatRepresentation_V_Float_Kind_FloatRepresentation_1243_32b5d(self.this__ as *mut GraphEmitter_b11c, args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn new(_this: *mut AssemblerOpInterface<ReducerBase<GraphEmitter_b11c>>) -> Self {
        Self { this__: _this }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniformReducerAdapter_7556_ReduceFrameConstantContinuation {
    pub this__: *mut AssemblerOpInterface<ReducerBase<GraphEmitter_b11c>>,
}

impl UniformReducerAdapter_7556_ReduceFrameConstantContinuation {
    #[inline]
    pub unsafe fn Reduce_Kind(self, args: FrameConstantOp_Kind) -> OpIndex {
        GraphEmitter_b11c::turboshaft_ReduceFrameConstant_Kind_Kind_1243_ed482(
            self.this__ as *mut GraphEmitter_b11c,
            args,
        )
    }

    #[inline]
    pub unsafe fn new(_this: *mut AssemblerOpInterface<ReducerBase<GraphEmitter_b11c>>) -> Self {
        Self { this__: _this }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniformReducerAdapter_7556_ReduceFrameStateContinuation {
    pub this__: *mut AssemblerOpInterface<ReducerBase<GraphEmitter_b11c>>,
}

impl UniformReducerAdapter_7556_ReduceFrameStateContinuation {
    #[inline]
    pub unsafe fn Reduce_7506(
        self,
        args: base_Vector_d161b<OpIndex>,
        args_2: bool,
        args_3: *const FrameStateData,
    ) -> OpIndex {
        GraphEmitter_b11c::ReduceFrameState_d4d0(self.this__ as *mut GraphEmitter_b11c, args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn new(_this: *mut AssemblerOpInterface<ReducerBase<GraphEmitter_b11c>>) -> Self {
        Self { this__: _this }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniformReducerAdapter_7556_ReduceGotoContinuation {
    pub this__: *mut AssemblerOpInterface<ReducerBase<GraphEmitter_b11c>>,
}

impl UniformReducerAdapter_7556_ReduceGotoContinuation {
    #[inline]
    pub unsafe fn Reduce_Block_ptr_bool(self, args: *mut Block, args_2: bool) -> V<None_> {
        ReducerBase::<GraphEmitter_b11c>::turboshaft_ReduceGoto_Block_ptr_bool_4e008(
            self.this__ as *mut ReducerBase<GraphEmitter_b11c>,
            args,
            args_2,
        )
    }

    #[inline]
    pub unsafe fn new(_this: *mut AssemblerOpInterface<ReducerBase<GraphEmitter_b11c>>) -> Self {
        Self { this__: _this }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniformReducerAdapter_7556_ReduceLoadContinuation {
    pub this__: *mut AssemblerOpInterface<ReducerBase<GraphEmitter_b11c>>,
}

impl UniformReducerAdapter_7556_ReduceLoadContinuation {
    #[inline]
    pub unsafe fn Reduce_OpIndex_2039(
        self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: LoadOp_Kind,
        args_4: MemoryRepresentation,
        args_5: RegisterRepresentation,
        args_6: i32,
        args_7: u8,
    ) -> OpIndex {
        GraphEmitter_b11c::ReduceLoad_OpIndex_e3be(
            self.this__ as *mut GraphEmitter_b11c,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
        )
    }

    #[inline]
    pub unsafe fn new(_this: *mut AssemblerOpInterface<ReducerBase<GraphEmitter_b11c>>) -> Self {
        Self { this__: _this }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniformReducerAdapter_7556_ReduceLoadExternalPointerContinuation {
    pub this__: *mut AssemblerOpInterface<ReducerBase<GraphEmitter_b11c>>,
}

impl UniformReducerAdapter_7556_ReduceLoadExternalPointerContinuation {
    #[inline]
    pub unsafe fn Reduce_V_Word32_ExternalPointerTag(
        self,
        args: V<WordWithBits<32>>,
        args_2: ExternalPointerTag,
    ) -> OpIndex {
        GraphEmitter_b11c::turboshaft_ReduceLoadExternalPointer_V_Word32_ExternalPointerTag_V_Word32_ExternalPointerTag_1243_15410(self.this__ as *mut GraphEmitter_b11c, args, args_2)
    }

    #[inline]
    pub unsafe fn new(_this: *mut AssemblerOpInterface<ReducerBase<GraphEmitter_b11c>>) -> Self {
        Self { this__: _this }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniformReducerAdapter_7556_ReduceLoadRootRegisterContinuation {
    pub this__: *mut AssemblerOpInterface<ReducerBase<GraphEmitter_b11c>>,
}

impl UniformReducerAdapter_7556_ReduceLoadRootRegisterContinuation {
    #[inline]
    pub unsafe fn Reduce(self) -> OpIndex {
        GraphEmitter_b11c::turboshaft_ReduceLoadRootRegister_1243_4318f(self.this__ as *mut GraphEmitter_b11c)
    }

    #[inline]
    pub unsafe fn new(_this: *mut AssemblerOpInterface<ReducerBase<GraphEmitter_b11c>>) -> Self {
        Self { this__: _this }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniformReducerAdapter_7556_ReduceMakeTupleContinuation {
    pub this__: *mut AssemblerOpInterface<ReducerBase<GraphEmitter_b11c>>,
}

impl UniformReducerAdapter_7556_ReduceMakeTupleContinuation {
    #[inline]
    pub unsafe fn Reduce_Vector_const_V_Any(self, args: base_Vector_d161b<V<Any>>) -> OpIndex {
        GraphEmitter_b11c::turboshaft_ReduceMakeTuple_Vector_const_V_Any_Vector_const_V_Any_1243_97251(
            self.this__ as *mut GraphEmitter_b11c,
            args,
        )
    }

    #[inline]
    pub unsafe fn new(_this: *mut AssemblerOpInterface<ReducerBase<GraphEmitter_b11c>>) -> Self {
        Self { this__: _this }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniformReducerAdapter_7556_ReduceOverflowCheckedBinopContinuation {
    pub this__: *mut AssemblerOpInterface<ReducerBase<GraphEmitter_b11c>>,
}

impl UniformReducerAdapter_7556_ReduceOverflowCheckedBinopContinuation {
    #[inline]
    pub unsafe fn Reduce_V_Word32_57d9(
        self,
        args: V<WordWithBits<32>>,
        args_2: V<WordWithBits<32>>,
        args_3: OverflowCheckedBinopOp_Kind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        GraphEmitter_b11c::ReduceOverflowCheckedBinop_V_Word32_dcc7(
            self.this__ as *mut GraphEmitter_b11c,
            args,
            args_2,
            args_3,
            args_4,
        )
    }

    #[inline]
    pub unsafe fn new(_this: *mut AssemblerOpInterface<ReducerBase<GraphEmitter_b11c>>) -> Self {
        Self { this__: _this }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniformReducerAdapter_7556_ReduceParameterContinuation {
    pub this__: *mut AssemblerOpInterface<ReducerBase<GraphEmitter_b11c>>,
}

impl UniformReducerAdapter_7556_ReduceParameterContinuation {
    #[inline]
    pub unsafe fn Reduce_i32_6357(self, args: i32, args_2: RegisterRepresentation, args_3: *const i8) -> OpIndex {
        GraphEmitter_b11c::ReduceParameter_i32_55d0(self.this__ as *mut GraphEmitter_b11c, args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn new(_this: *mut AssemblerOpInterface<ReducerBase<GraphEmitter_b11c>>) -> Self {
        Self { this__: _this }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniformReducerAdapter_7556_ReducePendingLoopPhiContinuation {
    pub this__: *mut AssemblerOpInterface<ReducerBase<GraphEmitter_b11c>>,
}

impl UniformReducerAdapter_7556_ReducePendingLoopPhiContinuation {
    #[inline]
    pub unsafe fn Reduce_OpIndex_RegisterRepresentation(
        self,
        args: OpIndex,
        args_2: RegisterRepresentation,
    ) -> OpIndex {
        ReducerBase::<GraphEmitter_b11c>::turboshaft_ReducePendingLoopPhi_OpIndex_RegisterRepresentation_552c1(
            self.this__ as *mut ReducerBase<GraphEmitter_b11c>,
            args,
            args_2,
        )
    }

    #[inline]
    pub unsafe fn new(_this: *mut AssemblerOpInterface<ReducerBase<GraphEmitter_b11c>>) -> Self {
        Self { this__: _this }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniformReducerAdapter_7556_ReducePhiContinuation {
    pub this__: *mut AssemblerOpInterface<ReducerBase<GraphEmitter_b11c>>,
}

impl UniformReducerAdapter_7556_ReducePhiContinuation {
    #[inline]
    pub unsafe fn Reduce_dcb1(self, args: base_Vector_d161b<OpIndex>, args_2: RegisterRepresentation) -> OpIndex {
        ReducerBase::<GraphEmitter_b11c>::turboshaft_ReducePhi_Vector_const_OpIndex_RegisterRepresentation_be6ab(
            self.this__ as *mut ReducerBase<GraphEmitter_b11c>,
            args,
            args_2,
        )
    }

    #[inline]
    pub unsafe fn new(_this: *mut AssemblerOpInterface<ReducerBase<GraphEmitter_b11c>>) -> Self {
        Self { this__: _this }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniformReducerAdapter_7556_ReduceProjectionContinuation {
    pub this__: *mut AssemblerOpInterface<ReducerBase<GraphEmitter_b11c>>,
}

impl UniformReducerAdapter_7556_ReduceProjectionContinuation {
    #[inline]
    pub unsafe fn Reduce_V_Any_u16_RegisterRepresentation(
        self,
        args: V<Any>,
        args_2: u16,
        args_3: RegisterRepresentation,
    ) -> OpIndex {
        GraphEmitter_b11c::turboshaft_ReduceProjection_V_Any_u16_RegisterRepresentation_V_Any_u16_RegisterRepresentation_1243_8d755(self.this__ as *mut GraphEmitter_b11c, args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn new(_this: *mut AssemblerOpInterface<ReducerBase<GraphEmitter_b11c>>) -> Self {
        Self { this__: _this }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniformReducerAdapter_7556_ReduceRttCanonContinuation {
    pub this__: *mut AssemblerOpInterface<ReducerBase<GraphEmitter_b11c>>,
}

impl UniformReducerAdapter_7556_ReduceRttCanonContinuation {
    #[inline]
    pub unsafe fn Reduce_V_FixedArray_ModuleTypeIndex(self, args: V<FixedArray>, args_2: ModuleTypeIndex) -> OpIndex {
        GraphEmitter_b11c::turboshaft_ReduceRttCanon_V_FixedArray_ModuleTypeIndex_V_FixedArray_ModuleTypeIndex_1243_9f32a(self.this__ as *mut GraphEmitter_b11c, args, args_2)
    }

    #[inline]
    pub unsafe fn new(_this: *mut AssemblerOpInterface<ReducerBase<GraphEmitter_b11c>>) -> Self {
        Self { this__: _this }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniformReducerAdapter_7556_ReduceShiftContinuation {
    pub this__: *mut AssemblerOpInterface<ReducerBase<GraphEmitter_b11c>>,
}

impl UniformReducerAdapter_7556_ReduceShiftContinuation {
    #[inline]
    pub unsafe fn new(_this: *mut AssemblerOpInterface<ReducerBase<GraphEmitter_b11c>>) -> Self {
        Self { this__: _this }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniformReducerAdapter_7556_ReduceStoreContinuation {
    pub this__: *mut AssemblerOpInterface<ReducerBase<GraphEmitter_b11c>>,
}

impl UniformReducerAdapter_7556_ReduceStoreContinuation {
    #[inline]
    pub unsafe fn Reduce_OpIndex_cd51(
        self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: OpIndex,
        args_4: LoadOp_Kind,
        args_5: MemoryRepresentation,
        args_6: WriteBarrierKind,
        args_7: __Cr_optional_15d95<u8>,
        args_8: i32,
        args_9: u8,
        args_10: bool,
        args_11: TrustedPointerTag,
    ) -> OpIndex {
        GraphEmitter_b11c::ReduceStore_OpIndex_7c0b(
            self.this__ as *mut GraphEmitter_b11c,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
            args_9,
            args_10,
            args_11,
        )
    }

    #[inline]
    pub unsafe fn new(_this: *mut AssemblerOpInterface<ReducerBase<GraphEmitter_b11c>>) -> Self {
        Self { this__: _this }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniformReducerAdapter_7556_ReduceTaggedBitcastContinuation {
    pub this__: *mut AssemblerOpInterface<ReducerBase<GraphEmitter_b11c>>,
}

impl UniformReducerAdapter_7556_ReduceTaggedBitcastContinuation {
    #[inline]
    pub unsafe fn Reduce_OpIndex_19cd(
        self,
        args: OpIndex,
        args_2: RegisterRepresentation,
        args_3: RegisterRepresentation,
        args_4: TaggedBitcastOp_Kind,
    ) -> OpIndex {
        GraphEmitter_b11c::ReduceTaggedBitcast_OpIndex_e074(
            self.this__ as *mut GraphEmitter_b11c,
            args,
            args_2,
            args_3,
            args_4,
        )
    }

    #[inline]
    pub unsafe fn new(_this: *mut AssemblerOpInterface<ReducerBase<GraphEmitter_b11c>>) -> Self {
        Self { this__: _this }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniformReducerAdapter_7556_ReduceTailCallContinuation {
    pub this__: *mut AssemblerOpInterface<ReducerBase<GraphEmitter_b11c>>,
}

impl UniformReducerAdapter_7556_ReduceTailCallContinuation {
    #[inline]
    pub unsafe fn Reduce_V_CallTarget_8dbf(
        self,
        args: V<CallTarget>,
        args_2: base_Vector_d161b<OpIndex>,
        args_3: *const TSCallDescriptor,
    ) -> OpIndex {
        GraphEmitter_b11c::ReduceTailCall_V_CallTarget_7bfe(self.this__ as *mut GraphEmitter_b11c, args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn new(_this: *mut AssemblerOpInterface<ReducerBase<GraphEmitter_b11c>>) -> Self {
        Self { this__: _this }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniformReducerAdapter_7556_ReduceUnreachableContinuation {
    pub this__: *mut AssemblerOpInterface<ReducerBase<GraphEmitter_b11c>>,
}

impl UniformReducerAdapter_7556_ReduceUnreachableContinuation {
    #[inline]
    pub unsafe fn Reduce(self) -> OpIndex {
        GraphEmitter_b11c::turboshaft_ReduceUnreachable_1243_b9082(self.this__ as *mut GraphEmitter_b11c)
    }

    #[inline]
    pub unsafe fn new(_this: *mut AssemblerOpInterface<ReducerBase<GraphEmitter_b11c>>) -> Self {
        Self { this__: _this }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniformReducerAdapter_7556_ReduceWordBinopContinuation {
    pub this__: *mut AssemblerOpInterface<ReducerBase<GraphEmitter_b11c>>,
}

impl UniformReducerAdapter_7556_ReduceWordBinopContinuation {
    #[inline]
    pub unsafe fn new(_this: *mut AssemblerOpInterface<ReducerBase<GraphEmitter_b11c>>) -> Self {
        Self { this__: _this }
    }
}
