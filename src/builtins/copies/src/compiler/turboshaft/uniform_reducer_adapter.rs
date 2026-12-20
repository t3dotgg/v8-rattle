// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/uniform-reducer-adapter.h

use crate::include::v8_internal::ExternalPointerTag;
use crate::lib::optional::optional;
use crate::src::base::vector::ConstVector;
use crate::src::common::globals::{AllocationAlignment, AllocationType, BranchHint};
use crate::src::compiler::turboshaft::assembler::{
    AssemblerOpInterface, EmitProjectionReducerBytecodeHandlerReducer, GraphEmitterBytecodeHandlerReducer, ReducerBase,
};
use crate::src::compiler::turboshaft::deopt_data::FrameStateData;
use crate::src::compiler::turboshaft::graph::Block;
use crate::src::compiler::turboshaft::index::{
    Any, LazyFrameState, None_, OpIndex, OptionalOpIndex, OptionalV, UntaggedUnionFloat32, UntaggedUnionWord64, V,
    WordWithBits,
};
use crate::src::compiler::turboshaft::operations::{
    FloatUnaryOpKind, FrameConstantOpKind, LoadOpKind, OpEffects, OverflowCheckedBinopOpKind, TSCallDescriptor,
    TaggedBitcastOpKind,
};
use crate::src::compiler::turboshaft::representations::{
    FloatRepresentation, MemoryRepresentation, RegisterRepresentation, WordRepresentation,
};
use crate::src::compiler::turboshaft::uniform_reducer_adapter::UniformReducerAdapterBytecodeHandlerReducer;
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::sandbox::trusted_pointer_tag::TrustedPointerTag;
use crate::src::wasm::value_type::ModuleTypeIndex;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniformReducerAdapterReduceAllocateContinuationBytecodeHandlerReducer {
    pub this_: *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniformReducerAdapterReduceBranchContinuationBytecodeHandlerReducer {
    pub this_: *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniformReducerAdapterReduceCallContinuationBytecodeHandlerReducer {
    pub this_: *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniformReducerAdapterReduceChangeContinuationBytecodeHandlerReducer {
    pub this_: *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniformReducerAdapterReduceCommentContinuationBytecodeHandlerReducer {
    pub this_: *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniformReducerAdapterReduceComparisonContinuationBytecodeHandlerReducer {
    pub this_: *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniformReducerAdapterReduceConstantContinuationBytecodeHandlerReducer {
    pub this_: *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniformReducerAdapterReduceFloatBinopContinuationBytecodeHandlerReducer {
    pub this_: *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniformReducerAdapterReduceFloatUnaryContinuationBytecodeHandlerReducer {
    pub this_: *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniformReducerAdapterReduceFrameConstantContinuationBytecodeHandlerReducer {
    pub this_: *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniformReducerAdapterReduceFrameStateContinuationBytecodeHandlerReducer {
    pub this_: *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniformReducerAdapterReduceGotoContinuationBytecodeHandlerReducer {
    pub this_: *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniformReducerAdapterReduceLoadContinuationBytecodeHandlerReducer {
    pub this_: *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniformReducerAdapterReduceLoadExternalPointerContinuationBytecodeHandlerReducer {
    pub this_: *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniformReducerAdapterReduceLoadRootRegisterContinuationBytecodeHandlerReducer {
    pub this_: *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniformReducerAdapterReduceMakeTupleContinuationBytecodeHandlerReducer {
    pub this_: *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniformReducerAdapterReduceOverflowCheckedBinopContinuationBytecodeHandlerReducer {
    pub this_: *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniformReducerAdapterReduceParameterContinuationBytecodeHandlerReducer {
    pub this_: *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniformReducerAdapterReducePendingLoopPhiContinuationBytecodeHandlerReducer {
    pub this_: *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniformReducerAdapterReducePhiContinuationBytecodeHandlerReducer {
    pub this_: *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniformReducerAdapterReduceProjectionContinuationBytecodeHandlerReducer {
    pub this_: *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniformReducerAdapterReduceRttCanonContinuationBytecodeHandlerReducer {
    pub this_: *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniformReducerAdapterReduceShiftContinuationBytecodeHandlerReducer {
    pub this_: *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniformReducerAdapterReduceStoreContinuationBytecodeHandlerReducer {
    pub this_: *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniformReducerAdapterReduceTaggedBitcastContinuationBytecodeHandlerReducer {
    pub this_: *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniformReducerAdapterReduceTailCallContinuationBytecodeHandlerReducer {
    pub this_: *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniformReducerAdapterReduceUnreachableContinuationBytecodeHandlerReducer {
    pub this_: *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniformReducerAdapterReduceWordBinopContinuationBytecodeHandlerReducer {
    pub this_: *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
}

impl UniformReducerAdapterReduceAllocateContinuationBytecodeHandlerReducer {
    #[inline]
    pub unsafe fn reduce(
        self,
        args: V<WordWithBits<64>>,
        args_2: AllocationType,
        args_3: AllocationAlignment,
    ) -> OpIndex {
        GraphEmitterBytecodeHandlerReducer::reduce_allocate(
            self.this_ as *mut GraphEmitterBytecodeHandlerReducer,
            args,
            args_2,
            args_3,
        )
    }

    #[inline]
    pub unsafe fn new(_this: *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>) -> Self {
        Self { this_: _this }
    }
}

impl UniformReducerAdapterReduceBranchContinuationBytecodeHandlerReducer {
    #[inline]
    pub unsafe fn reduce(
        self,
        args: V<WordWithBits<32>>,
        args_2: *mut Block,
        args_3: *mut Block,
        args_4: BranchHint,
    ) -> V<None_> {
        ReducerBase::<GraphEmitterBytecodeHandlerReducer>::reduce_branch(
            self.this_ as *mut ReducerBase<GraphEmitterBytecodeHandlerReducer>,
            args,
            args_2,
            args_3,
            args_4,
        )
    }

    #[inline]
    pub unsafe fn new(_this: *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>) -> Self {
        Self { this_: _this }
    }
}

impl UniformReducerAdapterReduceCallContinuationBytecodeHandlerReducer {
    #[inline]
    pub unsafe fn reduce(
        self,
        args: V<UntaggedUnionWord64>,
        args_2: OptionalV<LazyFrameState>,
        args_3: ConstVector<OpIndex>,
        args_4: *const TSCallDescriptor,
        args_5: OpEffects,
    ) -> V<Any> {
        ReducerBase::<GraphEmitterBytecodeHandlerReducer>::reduce_call(
            self.this_ as *mut ReducerBase<GraphEmitterBytecodeHandlerReducer>,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        )
    }

    #[inline]
    pub unsafe fn new(_this: *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>) -> Self {
        Self { this_: _this }
    }
}

impl UniformReducerAdapterReduceChangeContinuationBytecodeHandlerReducer {
    #[inline]
    pub unsafe fn new(_this: *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>) -> Self {
        Self { this_: _this }
    }
}

impl UniformReducerAdapterReduceCommentContinuationBytecodeHandlerReducer {
    #[inline]
    pub unsafe fn reduce(self, args: *const i8) -> OpIndex {
        GraphEmitterBytecodeHandlerReducer::reduce_comment(self.this_ as *mut GraphEmitterBytecodeHandlerReducer, args)
    }

    #[inline]
    pub unsafe fn new(_this: *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>) -> Self {
        Self { this_: _this }
    }
}

impl UniformReducerAdapterReduceComparisonContinuationBytecodeHandlerReducer {
    #[inline]
    pub unsafe fn new(_this: *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>) -> Self {
        Self { this_: _this }
    }
}

impl UniformReducerAdapterReduceConstantContinuationBytecodeHandlerReducer {
    #[inline]
    pub unsafe fn new(_this: *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>) -> Self {
        Self { this_: _this }
    }
}

impl UniformReducerAdapterReduceFloatBinopContinuationBytecodeHandlerReducer {
    #[inline]
    pub unsafe fn new(_this: *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>) -> Self {
        Self { this_: _this }
    }
}

impl UniformReducerAdapterReduceFloatUnaryContinuationBytecodeHandlerReducer {
    #[inline]
    pub unsafe fn reduce(
        self,
        args: V<UntaggedUnionFloat32>,
        args_2: FloatUnaryOpKind,
        args_3: FloatRepresentation,
    ) -> OpIndex {
        GraphEmitterBytecodeHandlerReducer::reduce_float_unary(
            self.this_ as *mut GraphEmitterBytecodeHandlerReducer,
            args,
            args_2,
            args_3,
        )
    }

    #[inline]
    pub unsafe fn new(_this: *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>) -> Self {
        Self { this_: _this }
    }
}

impl UniformReducerAdapterReduceFrameConstantContinuationBytecodeHandlerReducer {
    #[inline]
    pub unsafe fn reduce(self, args: FrameConstantOpKind) -> OpIndex {
        GraphEmitterBytecodeHandlerReducer::reduce_frame_constant(
            self.this_ as *mut GraphEmitterBytecodeHandlerReducer,
            args,
        )
    }

    #[inline]
    pub unsafe fn new(_this: *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>) -> Self {
        Self { this_: _this }
    }
}

impl UniformReducerAdapterReduceFrameStateContinuationBytecodeHandlerReducer {
    #[inline]
    pub unsafe fn reduce(self, args: ConstVector<OpIndex>, args_2: bool, args_3: *const FrameStateData) -> OpIndex {
        GraphEmitterBytecodeHandlerReducer::reduce_frame_state(
            self.this_ as *mut GraphEmitterBytecodeHandlerReducer,
            args,
            args_2,
            args_3,
        )
    }

    #[inline]
    pub unsafe fn new(_this: *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>) -> Self {
        Self { this_: _this }
    }
}

impl UniformReducerAdapterReduceGotoContinuationBytecodeHandlerReducer {
    #[inline]
    pub unsafe fn reduce(self, args: *mut Block, args_2: bool) -> V<None_> {
        ReducerBase::<GraphEmitterBytecodeHandlerReducer>::reduce_goto(
            self.this_ as *mut ReducerBase<GraphEmitterBytecodeHandlerReducer>,
            args,
            args_2,
        )
    }

    #[inline]
    pub unsafe fn new(_this: *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>) -> Self {
        Self { this_: _this }
    }
}

impl UniformReducerAdapterReduceLoadContinuationBytecodeHandlerReducer {
    #[inline]
    pub unsafe fn reduce(
        self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: LoadOpKind,
        args_4: MemoryRepresentation,
        args_5: RegisterRepresentation,
        args_6: i32,
        args_7: u8,
    ) -> OpIndex {
        GraphEmitterBytecodeHandlerReducer::reduce_load(
            self.this_ as *mut GraphEmitterBytecodeHandlerReducer,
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
    pub unsafe fn new(_this: *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>) -> Self {
        Self { this_: _this }
    }
}

impl UniformReducerAdapterReduceLoadExternalPointerContinuationBytecodeHandlerReducer {
    #[inline]
    pub unsafe fn reduce(self, args: V<WordWithBits<32>>, args_2: ExternalPointerTag) -> OpIndex {
        GraphEmitterBytecodeHandlerReducer::reduce_load_external_pointer(
            self.this_ as *mut GraphEmitterBytecodeHandlerReducer,
            args,
            args_2,
        )
    }

    #[inline]
    pub unsafe fn new(_this: *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>) -> Self {
        Self { this_: _this }
    }
}

impl UniformReducerAdapterReduceLoadRootRegisterContinuationBytecodeHandlerReducer {
    #[inline]
    pub unsafe fn reduce(self) -> OpIndex {
        GraphEmitterBytecodeHandlerReducer::reduce_load_root_register(
            self.this_ as *mut GraphEmitterBytecodeHandlerReducer,
        )
    }

    #[inline]
    pub unsafe fn new(_this: *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>) -> Self {
        Self { this_: _this }
    }
}

impl UniformReducerAdapterReduceMakeTupleContinuationBytecodeHandlerReducer {
    #[inline]
    pub unsafe fn reduce(self, args: ConstVector<V<Any>>) -> OpIndex {
        GraphEmitterBytecodeHandlerReducer::reduce_make_tuple(
            self.this_ as *mut GraphEmitterBytecodeHandlerReducer,
            args,
        )
    }

    #[inline]
    pub unsafe fn new(_this: *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>) -> Self {
        Self { this_: _this }
    }
}

impl UniformReducerAdapterReduceOverflowCheckedBinopContinuationBytecodeHandlerReducer {
    #[inline]
    pub unsafe fn reduce(
        self,
        args: V<WordWithBits<32>>,
        args_2: V<WordWithBits<32>>,
        args_3: OverflowCheckedBinopOpKind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        GraphEmitterBytecodeHandlerReducer::reduce_overflow_checked_binop(
            self.this_ as *mut GraphEmitterBytecodeHandlerReducer,
            args,
            args_2,
            args_3,
            args_4,
        )
    }

    #[inline]
    pub unsafe fn new(_this: *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>) -> Self {
        Self { this_: _this }
    }
}

impl UniformReducerAdapterReduceParameterContinuationBytecodeHandlerReducer {
    #[inline]
    pub unsafe fn reduce(self, args: i32, args_2: RegisterRepresentation, args_3: *const i8) -> OpIndex {
        GraphEmitterBytecodeHandlerReducer::reduce_parameter(
            self.this_ as *mut GraphEmitterBytecodeHandlerReducer,
            args,
            args_2,
            args_3,
        )
    }

    #[inline]
    pub unsafe fn new(_this: *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>) -> Self {
        Self { this_: _this }
    }
}

impl UniformReducerAdapterReducePendingLoopPhiContinuationBytecodeHandlerReducer {
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: RegisterRepresentation) -> OpIndex {
        ReducerBase::<GraphEmitterBytecodeHandlerReducer>::reduce_pending_loop_phi(
            self.this_ as *mut ReducerBase<GraphEmitterBytecodeHandlerReducer>,
            args,
            args_2,
        )
    }

    #[inline]
    pub unsafe fn new(_this: *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>) -> Self {
        Self { this_: _this }
    }
}

impl UniformReducerAdapterReducePhiContinuationBytecodeHandlerReducer {
    #[inline]
    pub unsafe fn reduce(self, args: ConstVector<OpIndex>, args_2: RegisterRepresentation) -> OpIndex {
        ReducerBase::<GraphEmitterBytecodeHandlerReducer>::reduce_phi(
            self.this_ as *mut ReducerBase<GraphEmitterBytecodeHandlerReducer>,
            args,
            args_2,
        )
    }

    #[inline]
    pub unsafe fn new(_this: *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>) -> Self {
        Self { this_: _this }
    }
}

impl UniformReducerAdapterReduceProjectionContinuationBytecodeHandlerReducer {
    #[inline]
    pub unsafe fn reduce(self, args: V<Any>, args_2: u16, args_3: RegisterRepresentation) -> OpIndex {
        GraphEmitterBytecodeHandlerReducer::reduce_projection(
            self.this_ as *mut GraphEmitterBytecodeHandlerReducer,
            args,
            args_2,
            args_3,
        )
    }

    #[inline]
    pub unsafe fn new(_this: *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>) -> Self {
        Self { this_: _this }
    }
}

impl UniformReducerAdapterReduceRttCanonContinuationBytecodeHandlerReducer {
    #[inline]
    pub unsafe fn reduce(self, args: V<FixedArray>, args_2: ModuleTypeIndex) -> OpIndex {
        GraphEmitterBytecodeHandlerReducer::reduce_rtt_canon(
            self.this_ as *mut GraphEmitterBytecodeHandlerReducer,
            args,
            args_2,
        )
    }

    #[inline]
    pub unsafe fn new(_this: *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>) -> Self {
        Self { this_: _this }
    }
}

impl UniformReducerAdapterReduceShiftContinuationBytecodeHandlerReducer {
    #[inline]
    pub unsafe fn new(_this: *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>) -> Self {
        Self { this_: _this }
    }
}

impl UniformReducerAdapterReduceStoreContinuationBytecodeHandlerReducer {
    #[inline]
    pub unsafe fn reduce(
        self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: OpIndex,
        args_4: LoadOpKind,
        args_5: MemoryRepresentation,
        args_6: WriteBarrierKind,
        args_7: optional<u8>,
        args_8: i32,
        args_9: u8,
        args_10: bool,
        args_11: TrustedPointerTag,
    ) -> OpIndex {
        GraphEmitterBytecodeHandlerReducer::reduce_store(
            self.this_ as *mut GraphEmitterBytecodeHandlerReducer,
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
    pub unsafe fn new(_this: *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>) -> Self {
        Self { this_: _this }
    }
}

impl UniformReducerAdapterReduceTaggedBitcastContinuationBytecodeHandlerReducer {
    #[inline]
    pub unsafe fn reduce(
        self,
        args: OpIndex,
        args_2: RegisterRepresentation,
        args_3: RegisterRepresentation,
        args_4: TaggedBitcastOpKind,
    ) -> OpIndex {
        GraphEmitterBytecodeHandlerReducer::reduce_tagged_bitcast(
            self.this_ as *mut GraphEmitterBytecodeHandlerReducer,
            args,
            args_2,
            args_3,
            args_4,
        )
    }

    #[inline]
    pub unsafe fn new(_this: *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>) -> Self {
        Self { this_: _this }
    }
}

impl UniformReducerAdapterReduceTailCallContinuationBytecodeHandlerReducer {
    #[inline]
    pub unsafe fn reduce(
        self,
        args: V<UntaggedUnionWord64>,
        args_2: ConstVector<OpIndex>,
        args_3: *const TSCallDescriptor,
    ) -> OpIndex {
        GraphEmitterBytecodeHandlerReducer::reduce_tail_call(
            self.this_ as *mut GraphEmitterBytecodeHandlerReducer,
            args,
            args_2,
            args_3,
        )
    }

    #[inline]
    pub unsafe fn new(_this: *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>) -> Self {
        Self { this_: _this }
    }
}

impl UniformReducerAdapterReduceUnreachableContinuationBytecodeHandlerReducer {
    #[inline]
    pub unsafe fn reduce(self) -> OpIndex {
        GraphEmitterBytecodeHandlerReducer::reduce_unreachable(self.this_ as *mut GraphEmitterBytecodeHandlerReducer)
    }

    #[inline]
    pub unsafe fn new(_this: *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>) -> Self {
        Self { this_: _this }
    }
}

impl UniformReducerAdapterReduceWordBinopContinuationBytecodeHandlerReducer {
    #[inline]
    pub unsafe fn new(_this: *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>) -> Self {
        Self { this_: _this }
    }
}

impl UniformReducerAdapterBytecodeHandlerReducer {
    #[inline]
    pub unsafe fn reduce_allocate_word64_2(
        this: *mut Self,
        args: V<WordWithBits<64>>,
        args_2: AllocationType,
        args_3: AllocationAlignment,
    ) -> OpIndex {
        EmitProjectionReducerBytecodeHandlerReducer::reduce_operation_allocate_word64(
            this as *mut EmitProjectionReducerBytecodeHandlerReducer,
            args,
            args_2,
            args_3,
        )
    }

    #[inline]
    pub unsafe fn reduce_branch_word32_2(
        this: *mut Self,
        args: V<WordWithBits<32>>,
        args_2: *mut Block,
        args_3: *mut Block,
        args_4: BranchHint,
    ) -> OpIndex {
        EmitProjectionReducerBytecodeHandlerReducer::reduce_operation_branch_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface(this as *mut EmitProjectionReducerBytecodeHandlerReducer, args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_call_4(
        this: *mut Self,
        args: V<UntaggedUnionWord64>,
        args_2: OptionalV<LazyFrameState>,
        args_3: ConstVector<OpIndex>,
        args_4: *const TSCallDescriptor,
        args_5: OpEffects,
    ) -> OpIndex {
        EmitProjectionReducerBytecodeHandlerReducer::reduce_operation_call_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface(this as *mut EmitProjectionReducerBytecodeHandlerReducer, args, args_2, args_3, args_4, args_5)
    }

    #[inline]
    pub unsafe fn reduce_comment_4(this: *mut Self, args: *const i8) -> OpIndex {
        EmitProjectionReducerBytecodeHandlerReducer::reduce_operation_comment_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface(this as *mut EmitProjectionReducerBytecodeHandlerReducer, args)
    }

    #[inline]
    pub unsafe fn reduce_float_unary_float(
        this: *mut Self,
        args: V<UntaggedUnionFloat32>,
        args_2: FloatUnaryOpKind,
        args_3: FloatRepresentation,
    ) -> OpIndex {
        EmitProjectionReducerBytecodeHandlerReducer::reduce_operation_float_unary_float(
            this as *mut EmitProjectionReducerBytecodeHandlerReducer,
            args,
            args_2,
            args_3,
        )
    }

    #[inline]
    pub unsafe fn reduce_frame_constant_4(this: *mut Self, args: FrameConstantOpKind) -> OpIndex {
        EmitProjectionReducerBytecodeHandlerReducer::reduce_operation_frame_constant_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface(this as *mut EmitProjectionReducerBytecodeHandlerReducer, args)
    }

    #[inline]
    pub unsafe fn reduce_frame_state_4(
        this: *mut Self,
        args: ConstVector<OpIndex>,
        args_2: bool,
        args_3: *const FrameStateData,
    ) -> OpIndex {
        EmitProjectionReducerBytecodeHandlerReducer::reduce_operation_frame_state_assembler(
            this as *mut EmitProjectionReducerBytecodeHandlerReducer,
            args,
            args_2,
            args_3,
        )
    }

    #[inline]
    pub unsafe fn reduce_goto_4(this: *mut Self, args: *mut Block, args_2: bool) -> OpIndex {
        EmitProjectionReducerBytecodeHandlerReducer::reduce_operation_goto_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface(this as *mut EmitProjectionReducerBytecodeHandlerReducer, args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_load_5(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: LoadOpKind,
        args_4: MemoryRepresentation,
        args_5: RegisterRepresentation,
        args_6: i32,
        args_7: u8,
    ) -> OpIndex {
        EmitProjectionReducerBytecodeHandlerReducer::reduce_operation_load_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface(this as *mut EmitProjectionReducerBytecodeHandlerReducer, args, args_2, args_3, args_4, args_5, args_6, args_7)
    }

    #[inline]
    pub unsafe fn reduce_load_external_pointer_word32_2(
        this: *mut Self,
        args: V<WordWithBits<32>>,
        args_2: ExternalPointerTag,
    ) -> OpIndex {
        EmitProjectionReducerBytecodeHandlerReducer::reduce_operation_load_external_pointer_word32(
            this as *mut EmitProjectionReducerBytecodeHandlerReducer,
            args,
            args_2,
        )
    }

    #[inline]
    pub unsafe fn reduce_load_root_register_4(this: *mut Self) -> OpIndex {
        EmitProjectionReducerBytecodeHandlerReducer::reduce_operation_load_root_register_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface(this as *mut EmitProjectionReducerBytecodeHandlerReducer)
    }

    #[inline]
    pub unsafe fn reduce_make_tuple_any(this: *mut Self, args: ConstVector<V<Any>>) -> OpIndex {
        EmitProjectionReducerBytecodeHandlerReducer::reduce_operation_make_tuple_any(
            this as *mut EmitProjectionReducerBytecodeHandlerReducer,
            args,
        )
    }

    #[inline]
    pub unsafe fn reduce_overflow_checked_binop_word32(
        this: *mut Self,
        args: V<WordWithBits<32>>,
        args_2: V<WordWithBits<32>>,
        args_3: OverflowCheckedBinopOpKind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        EmitProjectionReducerBytecodeHandlerReducer::reduce_operation_overflow_checked_binop_word32(
            this as *mut EmitProjectionReducerBytecodeHandlerReducer,
            args,
            args_2,
            args_3,
            args_4,
        )
    }

    #[inline]
    pub unsafe fn reduce_parameter_4(
        this: *mut Self,
        args: i32,
        args_2: RegisterRepresentation,
        args_3: *const i8,
    ) -> OpIndex {
        EmitProjectionReducerBytecodeHandlerReducer::reduce_operation_parameter_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface(this as *mut EmitProjectionReducerBytecodeHandlerReducer, args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_pending_loop_phi_3(this: *mut Self, args: OpIndex, args_2: RegisterRepresentation) -> OpIndex {
        EmitProjectionReducerBytecodeHandlerReducer::reduce_operation_pending_loop_phi_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface(this as *mut EmitProjectionReducerBytecodeHandlerReducer, args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_phi_3(this: *mut Self, args: ConstVector<OpIndex>, args_2: RegisterRepresentation) -> OpIndex {
        EmitProjectionReducerBytecodeHandlerReducer::reduce_operation_phi_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface(this as *mut EmitProjectionReducerBytecodeHandlerReducer, args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_projection_any_3(
        this: *mut Self,
        args: V<Any>,
        args_2: u16,
        args_3: RegisterRepresentation,
    ) -> OpIndex {
        EmitProjectionReducerBytecodeHandlerReducer::reduce_operation_projection_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface(this as *mut EmitProjectionReducerBytecodeHandlerReducer, args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_rtt_canon_fixed_array(
        this: *mut Self,
        args: V<FixedArray>,
        args_2: ModuleTypeIndex,
    ) -> OpIndex {
        EmitProjectionReducerBytecodeHandlerReducer::reduce_operation_rtt_canon_fixed_array(
            this as *mut EmitProjectionReducerBytecodeHandlerReducer,
            args,
            args_2,
        )
    }

    #[inline]
    pub unsafe fn reduce_store_5(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: OpIndex,
        args_4: LoadOpKind,
        args_5: MemoryRepresentation,
        args_6: WriteBarrierKind,
        args_7: optional<u8>,
        args_8: i32,
        args_9: u8,
        args_10: bool,
        args_11: TrustedPointerTag,
    ) -> OpIndex {
        EmitProjectionReducerBytecodeHandlerReducer::reduce_operation_store_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface(this as *mut EmitProjectionReducerBytecodeHandlerReducer, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10, args_11)
    }

    #[inline]
    pub unsafe fn reduce_tagged_bitcast_op_index_2(
        this: *mut Self,
        args: OpIndex,
        args_2: RegisterRepresentation,
        args_3: RegisterRepresentation,
        args_4: TaggedBitcastOpKind,
    ) -> OpIndex {
        EmitProjectionReducerBytecodeHandlerReducer::reduce_operation_tagged_bitcast_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface(this as *mut EmitProjectionReducerBytecodeHandlerReducer, args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_tail_call_call_target(
        this: *mut Self,
        args: V<UntaggedUnionWord64>,
        args_2: ConstVector<OpIndex>,
        args_3: *const TSCallDescriptor,
    ) -> OpIndex {
        EmitProjectionReducerBytecodeHandlerReducer::reduce_operation_tail_call_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface(this as *mut EmitProjectionReducerBytecodeHandlerReducer, args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_unreachable_4(this: *mut Self) -> OpIndex {
        EmitProjectionReducerBytecodeHandlerReducer::reduce_operation_unreachable_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface(this as *mut EmitProjectionReducerBytecodeHandlerReducer)
    }
}
