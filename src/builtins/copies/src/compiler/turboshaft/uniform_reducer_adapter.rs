// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/uniform-reducer-adapter.h

use crate::include::v8_internal::ExternalPointerTag;
use crate::lib::optional::optional;
use crate::src::base::template_meta_programming::list::List1_2;
use crate::src::base::vector::ConstVector;
use crate::src::builtins::copies::src::compiler::turboshaft::assembler::AssemblerBytecodeHandlerReducer;
use crate::src::common::globals::{AllocationAlignment, AllocationType, BranchHint};
use crate::src::compiler::turboshaft::assembler::{
    AssemblerOpInterfaceBytecodeHandlerReducer, EmitProjectionReducer, GraphEmitter, ReducerBase, StackBottom,
};
use crate::src::compiler::turboshaft::deopt_data::FrameStateData;
use crate::src::compiler::turboshaft::graph::Block;
use crate::src::compiler::turboshaft::index::{
    Any, CallTarget, Float, LazyFrameState, None_, OpIndex, OptionalOpIndex, OptionalV, V, Word32, Word64,
};
use crate::src::compiler::turboshaft::operations::{
    AllocateOp, BranchOp, CommentOp, ConstantOpKind, ConstantOpStorage, FloatUnaryOp, FloatUnaryOpKind,
    FrameConstantOp, FrameConstantOpKind, FrameStateOp, LoadExternalPointerOp, LoadOp, LoadOpKind, LoadRootRegisterOp,
    MakeTupleOp, OpEffects, OverflowCheckedBinopOp, OverflowCheckedBinopOpKind, ParameterOp, PendingLoopPhiOp, PhiOp,
    ProjectionOp, RttCanonOp, TSCallDescriptor, TaggedBitcastOp, TaggedBitcastOpKind, TailCallOp, UnreachableOp,
};
use crate::src::compiler::turboshaft::representations::{
    FloatRepresentation, MemoryRepresentation, RegisterRepresentation, WordRepresentation,
};
use crate::src::compiler::turboshaft::uniform_reducer_adapter::UniformReducerAdapter;
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::sandbox::trusted_pointer_tag::TrustedPointerTag;
use crate::src::wasm::value_type::ModuleTypeIndex;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReduceAllocateContinuationEmitProjectionReducer {
    pub this_: *mut AssemblerOpInterfaceBytecodeHandlerReducer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReduceBranchContinuationEmitProjectionReducer {
    pub this_: *mut AssemblerOpInterfaceBytecodeHandlerReducer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReduceCallContinuationEmitProjectionReducer {
    pub this_: *mut AssemblerOpInterfaceBytecodeHandlerReducer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReduceChangeContinuationEmitProjectionReducer {
    pub this_: *mut AssemblerOpInterfaceBytecodeHandlerReducer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReduceCommentContinuationNumberBuiltinsReducer {
    pub this_: *mut AssemblerOpInterfaceBytecodeHandlerReducer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReduceComparisonContinuationEmitProjectionReducer {
    pub this_: *mut AssemblerOpInterfaceBytecodeHandlerReducer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReduceConstantContinuationEmitProjectionReducer {
    pub this_: *mut AssemblerOpInterfaceBytecodeHandlerReducer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReduceFloatBinopContinuationEmitProjectionReducer {
    pub this_: *mut AssemblerOpInterfaceBytecodeHandlerReducer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReduceFloatUnaryContinuationNumberBuiltinsReducer {
    pub this_: *mut AssemblerOpInterfaceBytecodeHandlerReducer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReduceFrameConstantContinuationNumberBuiltinsReducer {
    pub this_: *mut AssemblerOpInterfaceBytecodeHandlerReducer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReduceFrameStateContinuationEmitProjectionReducer {
    pub this_: *mut AssemblerOpInterfaceBytecodeHandlerReducer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReduceGotoContinuationEmitProjectionReducer {
    pub this_: *mut AssemblerOpInterfaceBytecodeHandlerReducer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReduceLoadContinuationEmitProjectionReducer {
    pub this_: *mut AssemblerOpInterfaceBytecodeHandlerReducer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReduceLoadExternalPointerContinuationEmitProjectionReducer {
    pub this_: *mut AssemblerOpInterfaceBytecodeHandlerReducer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReduceLoadRootRegisterContinuationEmitProjectionReducer {
    pub this_: *mut AssemblerOpInterfaceBytecodeHandlerReducer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReduceMakeTupleContinuationEmitProjectionReducer {
    pub this_: *mut AssemblerOpInterfaceBytecodeHandlerReducer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReduceOverflowCheckedBinopContinuationEmitProjectionReducer {
    pub this_: *mut AssemblerOpInterfaceBytecodeHandlerReducer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReduceParameterContinuationEmitProjectionReducer {
    pub this_: *mut AssemblerOpInterfaceBytecodeHandlerReducer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReducePendingLoopPhiContinuationEmitProjectionReducer {
    pub this_: *mut AssemblerOpInterfaceBytecodeHandlerReducer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReducePhiContinuationEmitProjectionReducer {
    pub this_: *mut AssemblerOpInterfaceBytecodeHandlerReducer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReduceProjectionContinuationEmitProjectionReducer {
    pub this_: *mut AssemblerOpInterfaceBytecodeHandlerReducer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReduceRttCanonContinuationEmitProjectionReducer {
    pub this_: *mut AssemblerOpInterfaceBytecodeHandlerReducer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReduceShiftContinuationEmitProjectionReducer {
    pub this_: *mut AssemblerOpInterfaceBytecodeHandlerReducer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReduceStoreContinuationEmitProjectionReducer {
    pub this_: *mut AssemblerOpInterfaceBytecodeHandlerReducer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReduceTaggedBitcastContinuationEmitProjectionReducer {
    pub this_: *mut AssemblerOpInterfaceBytecodeHandlerReducer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReduceTailCallContinuationNumberBuiltinsReducer {
    pub this_: *mut AssemblerOpInterfaceBytecodeHandlerReducer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReduceUnreachableContinuationEmitProjectionReducer {
    pub this_: *mut AssemblerOpInterfaceBytecodeHandlerReducer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReduceWordBinopContinuationEmitProjectionReducer {
    pub this_: *mut AssemblerOpInterfaceBytecodeHandlerReducer,
}

impl ReduceAllocateContinuationEmitProjectionReducer {
    #[inline]
    pub unsafe fn reduce(self, args: V<Word64>, args_2: AllocationType, args_3: AllocationAlignment) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerBytecodeHandlerReducer, List1_2>>::reduce_allocate(
            self.this_ as *mut GraphEmitter<StackBottom<AssemblerBytecodeHandlerReducer, List1_2>>,
            args,
            args_2,
            args_3,
        )
    }

    #[inline]
    pub unsafe fn new(_this: *mut AssemblerOpInterfaceBytecodeHandlerReducer) -> Self { Self { this_: _this } }
}

impl ReduceBranchContinuationEmitProjectionReducer {
    #[inline]
    pub unsafe fn reduce(
        self,
        args: V<Word32>,
        args_2: *mut Block,
        args_3: *mut Block,
        args_4: BranchHint,
    ) -> V<None_> {
        ReducerBase::<GraphEmitter<StackBottom<AssemblerBytecodeHandlerReducer, List1_2>>>::reduce_branch(
            self.this_ as *mut ReducerBase<GraphEmitter<StackBottom<AssemblerBytecodeHandlerReducer, List1_2>>>,
            args,
            args_2,
            args_3,
            args_4,
        )
    }

    #[inline]
    pub unsafe fn new(_this: *mut AssemblerOpInterfaceBytecodeHandlerReducer) -> Self { Self { this_: _this } }
}

impl ReduceCallContinuationEmitProjectionReducer {
    #[inline]
    pub unsafe fn reduce(
        self,
        args: V<CallTarget>,
        args_2: OptionalV<LazyFrameState>,
        args_3: ConstVector<OpIndex>,
        args_4: *const TSCallDescriptor,
        args_5: OpEffects,
    ) -> V<Any> {
        ReducerBase::<GraphEmitter<StackBottom<AssemblerBytecodeHandlerReducer, List1_2>>>::reduce_call(
            self.this_ as *mut ReducerBase<GraphEmitter<StackBottom<AssemblerBytecodeHandlerReducer, List1_2>>>,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        )
    }

    #[inline]
    pub unsafe fn new(_this: *mut AssemblerOpInterfaceBytecodeHandlerReducer) -> Self { Self { this_: _this } }
}

impl ReduceChangeContinuationEmitProjectionReducer {
    #[inline]
    pub unsafe fn new(_this: *mut AssemblerOpInterfaceBytecodeHandlerReducer) -> Self { Self { this_: _this } }
}

impl ReduceCommentContinuationNumberBuiltinsReducer {
    #[inline]
    pub unsafe fn reduce(self, args: *const i8) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerBytecodeHandlerReducer, List1_2>>::reduce_comment(
            self.this_ as *mut GraphEmitter<StackBottom<AssemblerBytecodeHandlerReducer, List1_2>>,
            args,
        )
    }

    #[inline]
    pub unsafe fn new(_this: *mut AssemblerOpInterfaceBytecodeHandlerReducer) -> Self { Self { this_: _this } }
}

impl ReduceComparisonContinuationEmitProjectionReducer {
    #[inline]
    pub unsafe fn new(_this: *mut AssemblerOpInterfaceBytecodeHandlerReducer) -> Self { Self { this_: _this } }
}

impl ReduceConstantContinuationEmitProjectionReducer {
    #[inline]
    pub unsafe fn reduce_constant_op_storage(self, args: ConstantOpKind, args_2: ConstantOpStorage) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerBytecodeHandlerReducer, List1_2>>::reduce_constant_constant_op_storage(
            self.this_ as *mut GraphEmitter<StackBottom<AssemblerBytecodeHandlerReducer, List1_2>>,
            args,
            args_2,
        )
    }

    #[inline]
    pub unsafe fn new(_this: *mut AssemblerOpInterfaceBytecodeHandlerReducer) -> Self { Self { this_: _this } }
}

impl ReduceFloatBinopContinuationEmitProjectionReducer {
    #[inline]
    pub unsafe fn new(_this: *mut AssemblerOpInterfaceBytecodeHandlerReducer) -> Self { Self { this_: _this } }
}

impl ReduceFloatUnaryContinuationNumberBuiltinsReducer {
    #[inline]
    pub unsafe fn reduce(self, args: V<Float>, args_2: FloatUnaryOpKind, args_3: FloatRepresentation) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerBytecodeHandlerReducer, List1_2>>::reduce_float_unary(
            self.this_ as *mut GraphEmitter<StackBottom<AssemblerBytecodeHandlerReducer, List1_2>>,
            args,
            args_2,
            args_3,
        )
    }

    #[inline]
    pub unsafe fn new(_this: *mut AssemblerOpInterfaceBytecodeHandlerReducer) -> Self { Self { this_: _this } }
}

impl ReduceFrameConstantContinuationNumberBuiltinsReducer {
    #[inline]
    pub unsafe fn reduce(self, args: FrameConstantOpKind) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerBytecodeHandlerReducer, List1_2>>::reduce_frame_constant(
            self.this_ as *mut GraphEmitter<StackBottom<AssemblerBytecodeHandlerReducer, List1_2>>,
            args,
        )
    }

    #[inline]
    pub unsafe fn new(_this: *mut AssemblerOpInterfaceBytecodeHandlerReducer) -> Self { Self { this_: _this } }
}

impl ReduceFrameStateContinuationEmitProjectionReducer {
    #[inline]
    pub unsafe fn reduce(self, args: ConstVector<OpIndex>, args_2: bool, args_3: *const FrameStateData) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerBytecodeHandlerReducer, List1_2>>::reduce_frame_state(
            self.this_ as *mut GraphEmitter<StackBottom<AssemblerBytecodeHandlerReducer, List1_2>>,
            args,
            args_2,
            args_3,
        )
    }

    #[inline]
    pub unsafe fn new(_this: *mut AssemblerOpInterfaceBytecodeHandlerReducer) -> Self { Self { this_: _this } }
}

impl ReduceGotoContinuationEmitProjectionReducer {
    #[inline]
    pub unsafe fn reduce(self, args: *mut Block, args_2: bool) -> V<None_> {
        ReducerBase::<GraphEmitter<StackBottom<AssemblerBytecodeHandlerReducer, List1_2>>>::reduce_goto(
            self.this_ as *mut ReducerBase<GraphEmitter<StackBottom<AssemblerBytecodeHandlerReducer, List1_2>>>,
            args,
            args_2,
        )
    }

    #[inline]
    pub unsafe fn new(_this: *mut AssemblerOpInterfaceBytecodeHandlerReducer) -> Self { Self { this_: _this } }
}

impl ReduceLoadContinuationEmitProjectionReducer {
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
        GraphEmitter::<StackBottom<AssemblerBytecodeHandlerReducer, List1_2>>::reduce_load(
            self.this_ as *mut GraphEmitter<StackBottom<AssemblerBytecodeHandlerReducer, List1_2>>,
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
    pub unsafe fn new(_this: *mut AssemblerOpInterfaceBytecodeHandlerReducer) -> Self { Self { this_: _this } }
}

impl ReduceLoadExternalPointerContinuationEmitProjectionReducer {
    #[inline]
    pub unsafe fn reduce(self, args: V<Word32>, args_2: ExternalPointerTag) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerBytecodeHandlerReducer, List1_2>>::reduce_load_external_pointer(
            self.this_ as *mut GraphEmitter<StackBottom<AssemblerBytecodeHandlerReducer, List1_2>>,
            args,
            args_2,
        )
    }

    #[inline]
    pub unsafe fn new(_this: *mut AssemblerOpInterfaceBytecodeHandlerReducer) -> Self { Self { this_: _this } }
}

impl ReduceLoadRootRegisterContinuationEmitProjectionReducer {
    #[inline]
    pub unsafe fn reduce(self) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerBytecodeHandlerReducer, List1_2>>::reduce_load_root_register(
            self.this_ as *mut GraphEmitter<StackBottom<AssemblerBytecodeHandlerReducer, List1_2>>,
        )
    }

    #[inline]
    pub unsafe fn new(_this: *mut AssemblerOpInterfaceBytecodeHandlerReducer) -> Self { Self { this_: _this } }
}

impl ReduceMakeTupleContinuationEmitProjectionReducer {
    #[inline]
    pub unsafe fn reduce(self, args: ConstVector<V<Any>>) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerBytecodeHandlerReducer, List1_2>>::reduce_make_tuple(
            self.this_ as *mut GraphEmitter<StackBottom<AssemblerBytecodeHandlerReducer, List1_2>>,
            args,
        )
    }

    #[inline]
    pub unsafe fn new(_this: *mut AssemblerOpInterfaceBytecodeHandlerReducer) -> Self { Self { this_: _this } }
}

impl ReduceOverflowCheckedBinopContinuationEmitProjectionReducer {
    #[inline]
    pub unsafe fn reduce(
        self,
        args: V<Word32>,
        args_2: V<Word32>,
        args_3: OverflowCheckedBinopOpKind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerBytecodeHandlerReducer, List1_2>>::reduce_overflow_checked_binop(
            self.this_ as *mut GraphEmitter<StackBottom<AssemblerBytecodeHandlerReducer, List1_2>>,
            args,
            args_2,
            args_3,
            args_4,
        )
    }

    #[inline]
    pub unsafe fn new(_this: *mut AssemblerOpInterfaceBytecodeHandlerReducer) -> Self { Self { this_: _this } }
}

impl ReduceParameterContinuationEmitProjectionReducer {
    #[inline]
    pub unsafe fn reduce(self, args: i32, args_2: RegisterRepresentation, args_3: *const i8) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerBytecodeHandlerReducer, List1_2>>::reduce_parameter(
            self.this_ as *mut GraphEmitter<StackBottom<AssemblerBytecodeHandlerReducer, List1_2>>,
            args,
            args_2,
            args_3,
        )
    }

    #[inline]
    pub unsafe fn new(_this: *mut AssemblerOpInterfaceBytecodeHandlerReducer) -> Self { Self { this_: _this } }
}

impl ReducePendingLoopPhiContinuationEmitProjectionReducer {
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: RegisterRepresentation) -> OpIndex {
        ReducerBase::<GraphEmitter<StackBottom<AssemblerBytecodeHandlerReducer, List1_2>>>::reduce_pending_loop_phi(
            self.this_ as *mut ReducerBase<GraphEmitter<StackBottom<AssemblerBytecodeHandlerReducer, List1_2>>>,
            args,
            args_2,
        )
    }

    #[inline]
    pub unsafe fn new(_this: *mut AssemblerOpInterfaceBytecodeHandlerReducer) -> Self { Self { this_: _this } }
}

impl ReducePhiContinuationEmitProjectionReducer {
    #[inline]
    pub unsafe fn reduce(self, args: ConstVector<OpIndex>, args_2: RegisterRepresentation) -> OpIndex {
        ReducerBase::<GraphEmitter<StackBottom<AssemblerBytecodeHandlerReducer, List1_2>>>::reduce_phi(
            self.this_ as *mut ReducerBase<GraphEmitter<StackBottom<AssemblerBytecodeHandlerReducer, List1_2>>>,
            args,
            args_2,
        )
    }

    #[inline]
    pub unsafe fn new(_this: *mut AssemblerOpInterfaceBytecodeHandlerReducer) -> Self { Self { this_: _this } }
}

impl ReduceProjectionContinuationEmitProjectionReducer {
    #[inline]
    pub unsafe fn reduce(self, args: V<Any>, args_2: u16, args_3: RegisterRepresentation) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerBytecodeHandlerReducer, List1_2>>::reduce_projection(
            self.this_ as *mut GraphEmitter<StackBottom<AssemblerBytecodeHandlerReducer, List1_2>>,
            args,
            args_2,
            args_3,
        )
    }

    #[inline]
    pub unsafe fn new(_this: *mut AssemblerOpInterfaceBytecodeHandlerReducer) -> Self { Self { this_: _this } }
}

impl ReduceRttCanonContinuationEmitProjectionReducer {
    #[inline]
    pub unsafe fn reduce(self, args: V<FixedArray>, args_2: ModuleTypeIndex) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerBytecodeHandlerReducer, List1_2>>::reduce_rtt_canon(
            self.this_ as *mut GraphEmitter<StackBottom<AssemblerBytecodeHandlerReducer, List1_2>>,
            args,
            args_2,
        )
    }

    #[inline]
    pub unsafe fn new(_this: *mut AssemblerOpInterfaceBytecodeHandlerReducer) -> Self { Self { this_: _this } }
}

impl ReduceShiftContinuationEmitProjectionReducer {
    #[inline]
    pub unsafe fn new(_this: *mut AssemblerOpInterfaceBytecodeHandlerReducer) -> Self { Self { this_: _this } }
}

impl ReduceStoreContinuationEmitProjectionReducer {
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
        GraphEmitter::<StackBottom<AssemblerBytecodeHandlerReducer, List1_2>>::reduce_store(
            self.this_ as *mut GraphEmitter<StackBottom<AssemblerBytecodeHandlerReducer, List1_2>>,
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
    pub unsafe fn new(_this: *mut AssemblerOpInterfaceBytecodeHandlerReducer) -> Self { Self { this_: _this } }
}

impl ReduceTaggedBitcastContinuationEmitProjectionReducer {
    #[inline]
    pub unsafe fn reduce(
        self,
        args: OpIndex,
        args_2: RegisterRepresentation,
        args_3: RegisterRepresentation,
        args_4: TaggedBitcastOpKind,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerBytecodeHandlerReducer, List1_2>>::reduce_tagged_bitcast(
            self.this_ as *mut GraphEmitter<StackBottom<AssemblerBytecodeHandlerReducer, List1_2>>,
            args,
            args_2,
            args_3,
            args_4,
        )
    }

    #[inline]
    pub unsafe fn new(_this: *mut AssemblerOpInterfaceBytecodeHandlerReducer) -> Self { Self { this_: _this } }
}

impl ReduceTailCallContinuationNumberBuiltinsReducer {
    #[inline]
    pub unsafe fn reduce(
        self,
        args: V<CallTarget>,
        args_2: ConstVector<OpIndex>,
        args_3: *const TSCallDescriptor,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerBytecodeHandlerReducer, List1_2>>::reduce_tail_call(
            self.this_ as *mut GraphEmitter<StackBottom<AssemblerBytecodeHandlerReducer, List1_2>>,
            args,
            args_2,
            args_3,
        )
    }

    #[inline]
    pub unsafe fn new(_this: *mut AssemblerOpInterfaceBytecodeHandlerReducer) -> Self { Self { this_: _this } }
}

impl ReduceUnreachableContinuationEmitProjectionReducer {
    #[inline]
    pub unsafe fn reduce(self) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerBytecodeHandlerReducer, List1_2>>::reduce_unreachable(
            self.this_ as *mut GraphEmitter<StackBottom<AssemblerBytecodeHandlerReducer, List1_2>>,
        )
    }

    #[inline]
    pub unsafe fn new(_this: *mut AssemblerOpInterfaceBytecodeHandlerReducer) -> Self { Self { this_: _this } }
}

impl ReduceWordBinopContinuationEmitProjectionReducer {
    #[inline]
    pub unsafe fn new(_this: *mut AssemblerOpInterfaceBytecodeHandlerReducer) -> Self { Self { this_: _this } }
}

impl UniformReducerAdapter<AssemblerOpInterfaceBytecodeHandlerReducer> {
    #[inline]
    pub unsafe fn reduce_allocate_word64(
        this: *mut Self,
        args: V<Word64>,
        args_2: AllocationType,
        args_3: AllocationAlignment,
    ) -> OpIndex {
        EmitProjectionReducer::reduce_operation_with_3_args::<
            ReduceAllocateContinuationEmitProjectionReducer,
            _,
            _,
            _,
            AssemblerBytecodeHandlerReducer,
            AllocateOp,
            _,
            _,
            _,
            (),
            (),
            (),
            (),
            _,
            (),
            _,
            _,
        >(this as *mut EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>, args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_branch_word32_2(
        this: *mut Self,
        args: V<Word32>,
        args_2: *mut Block,
        args_3: *mut Block,
        args_4: BranchHint,
    ) -> OpIndex {
        EmitProjectionReducer::reduce_operation_2::<ReduceBranchContinuationEmitProjectionReducer, _, _, BranchOp>(
            this as *mut EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>,
            args,
            args_2,
            args_3,
            args_4,
        )
    }

    #[inline]
    pub unsafe fn reduce_call_4(
        this: *mut Self,
        args: V<CallTarget>,
        args_2: OptionalV<LazyFrameState>,
        args_3: ConstVector<OpIndex>,
        args_4: *const TSCallDescriptor,
        args_5: OpEffects,
    ) -> OpIndex {
        EmitProjectionReducer::reduce_operation_with_5_args_2::<
            ReduceCallContinuationEmitProjectionReducer,
            _,
            _,
            _,
            _,
            _,
        >(
            this as *mut EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        )
    }

    #[inline]
    pub unsafe fn reduce_comment_4(this: *mut Self, args: *const i8) -> OpIndex {
        EmitProjectionReducer::reduce_operation_with_arg::<
            ReduceCommentContinuationNumberBuiltinsReducer,
            _,
            AssemblerBytecodeHandlerReducer,
            CommentOp,
            _,
            _,
            _,
            _,
            (),
            _,
            _,
        >(this as *mut EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>, args)
    }

    #[inline]
    pub unsafe fn reduce_float_unary_float(
        this: *mut Self,
        args: V<Float>,
        args_2: FloatUnaryOpKind,
        args_3: FloatRepresentation,
    ) -> OpIndex {
        EmitProjectionReducer::reduce_operation_with_3_args::<
            ReduceFloatUnaryContinuationNumberBuiltinsReducer,
            _,
            _,
            _,
            AssemblerBytecodeHandlerReducer,
            FloatUnaryOp,
            _,
            _,
            _,
            (),
            (),
            (),
            (),
            _,
            (),
            _,
            _,
        >(this as *mut EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>, args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_frame_constant_4(this: *mut Self, args: FrameConstantOpKind) -> OpIndex {
        EmitProjectionReducer::reduce_operation_with_arg::<
            ReduceFrameConstantContinuationNumberBuiltinsReducer,
            _,
            AssemblerBytecodeHandlerReducer,
            FrameConstantOp,
            _,
            _,
            _,
            _,
            (),
            _,
            _,
        >(this as *mut EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>, args)
    }

    #[inline]
    pub unsafe fn reduce_frame_state_4(
        this: *mut Self,
        args: ConstVector<OpIndex>,
        args_2: bool,
        args_3: *const FrameStateData,
    ) -> OpIndex {
        EmitProjectionReducer::reduce_operation_with_3_args::<
            ReduceFrameStateContinuationEmitProjectionReducer,
            _,
            _,
            _,
            AssemblerBytecodeHandlerReducer,
            FrameStateOp,
            _,
            _,
            _,
            (),
            (),
            (),
            (),
            _,
            (),
            _,
            _,
        >(this as *mut EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>, args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_goto_3(this: *mut Self, args: *mut Block, args_2: bool) -> OpIndex {
        EmitProjectionReducer::reduce_operation_goto::<ReduceGotoContinuationEmitProjectionReducer, _, _>(
            this as *mut EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>,
            args,
            args_2,
        )
    }

    #[inline]
    pub unsafe fn reduce_load_4(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: LoadOpKind,
        args_4: MemoryRepresentation,
        args_5: RegisterRepresentation,
        args_6: i32,
        args_7: u8,
    ) -> OpIndex {
        EmitProjectionReducer::reduce_operation_with_7_args::<
            ReduceLoadContinuationEmitProjectionReducer,
            _,
            _,
            _,
            _,
            _,
            _,
            _,
            _,
            _,
            _,
            _,
            AssemblerBytecodeHandlerReducer,
            LoadOp,
            _,
        >(
            this as *mut EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>,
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
    pub unsafe fn reduce_load_external_pointer_word32(
        this: *mut Self,
        args: V<Word32>,
        args_2: ExternalPointerTag,
    ) -> OpIndex {
        EmitProjectionReducer::reduce_operation_with_2_args::<
            ReduceLoadExternalPointerContinuationEmitProjectionReducer,
            _,
            _,
            AssemblerBytecodeHandlerReducer,
            LoadExternalPointerOp,
            _,
            _,
            _,
            (),
            _,
            _,
            _,
        >(this as *mut EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>, args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_load_root_register_4(this: *mut Self) -> OpIndex {
        EmitProjectionReducer::reduce_operation::<
            ReduceLoadRootRegisterContinuationEmitProjectionReducer,
            AssemblerBytecodeHandlerReducer,
            LoadRootRegisterOp,
            _,
            _,
            (),
            (),
            _,
            _,
            _,
        >(this as *mut EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>)
    }

    #[inline]
    pub unsafe fn reduce_make_tuple_any(this: *mut Self, args: ConstVector<V<Any>>) -> OpIndex {
        EmitProjectionReducer::reduce_operation_with_arg::<
            ReduceMakeTupleContinuationEmitProjectionReducer,
            _,
            AssemblerBytecodeHandlerReducer,
            MakeTupleOp,
            _,
            _,
            _,
            _,
            (),
            _,
            _,
        >(this as *mut EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>, args)
    }

    #[inline]
    pub unsafe fn reduce_overflow_checked_binop_word32(
        this: *mut Self,
        args: V<Word32>,
        args_2: V<Word32>,
        args_3: OverflowCheckedBinopOpKind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        EmitProjectionReducer::reduce_operation_with_4_args::<
            ReduceOverflowCheckedBinopContinuationEmitProjectionReducer,
            _,
            _,
            _,
            _,
            AssemblerBytecodeHandlerReducer,
            OverflowCheckedBinopOp,
            _,
            _,
            _,
            _,
            _,
            _,
            _,
        >(
            this as *mut EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>, args, args_2, args_3, args_4
        )
    }

    #[inline]
    pub unsafe fn reduce_parameter_3(
        this: *mut Self,
        args: i32,
        args_2: RegisterRepresentation,
        args_3: *const i8,
    ) -> OpIndex {
        EmitProjectionReducer::reduce_operation_with_3_args::<
            ReduceParameterContinuationEmitProjectionReducer,
            _,
            _,
            _,
            AssemblerBytecodeHandlerReducer,
            ParameterOp,
            _,
            _,
            _,
            (),
            (),
            (),
            (),
            _,
            (),
            _,
            _,
        >(this as *mut EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>, args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_pending_loop_phi_4(this: *mut Self, args: OpIndex, args_2: RegisterRepresentation) -> OpIndex {
        EmitProjectionReducer::reduce_operation_with_2_args::<
            ReducePendingLoopPhiContinuationEmitProjectionReducer,
            _,
            _,
            AssemblerBytecodeHandlerReducer,
            PendingLoopPhiOp,
            _,
            _,
            _,
            (),
            _,
            _,
            _,
        >(this as *mut EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>, args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_phi_3(this: *mut Self, args: ConstVector<OpIndex>, args_2: RegisterRepresentation) -> OpIndex {
        EmitProjectionReducer::reduce_operation_with_2_args::<
            ReducePhiContinuationEmitProjectionReducer,
            _,
            _,
            AssemblerBytecodeHandlerReducer,
            PhiOp,
            _,
            _,
            _,
            (),
            _,
            _,
            _,
        >(this as *mut EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>, args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_projection_any_3(
        this: *mut Self,
        args: V<Any>,
        args_2: u16,
        args_3: RegisterRepresentation,
    ) -> OpIndex {
        EmitProjectionReducer::reduce_operation_with_3_args::<
            ReduceProjectionContinuationEmitProjectionReducer,
            _,
            _,
            _,
            AssemblerBytecodeHandlerReducer,
            ProjectionOp,
            _,
            _,
            _,
            (),
            (),
            (),
            (),
            _,
            (),
            _,
            _,
        >(this as *mut EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>, args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_rtt_canon_fixed_array(
        this: *mut Self,
        args: V<FixedArray>,
        args_2: ModuleTypeIndex,
    ) -> OpIndex {
        EmitProjectionReducer::reduce_operation_with_2_args::<
            ReduceRttCanonContinuationEmitProjectionReducer,
            _,
            _,
            AssemblerBytecodeHandlerReducer,
            RttCanonOp,
            _,
            _,
            _,
            (),
            _,
            _,
            _,
        >(this as *mut EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>, args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_store_4(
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
        EmitProjectionReducer::reduce_operation_store::<
            ReduceStoreContinuationEmitProjectionReducer,
            AssemblerBytecodeHandlerReducer,
            _,
            _,
            _,
            _,
            _,
            _,
        >(
            this as *mut EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>,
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
    pub unsafe fn reduce_tagged_bitcast_op_index_2(
        this: *mut Self,
        args: OpIndex,
        args_2: RegisterRepresentation,
        args_3: RegisterRepresentation,
        args_4: TaggedBitcastOpKind,
    ) -> OpIndex {
        EmitProjectionReducer::reduce_operation_with_4_args::<
            ReduceTaggedBitcastContinuationEmitProjectionReducer,
            _,
            _,
            _,
            _,
            AssemblerBytecodeHandlerReducer,
            TaggedBitcastOp,
            _,
            _,
            _,
            _,
            _,
            _,
            _,
        >(
            this as *mut EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>, args, args_2, args_3, args_4
        )
    }

    #[inline]
    pub unsafe fn reduce_tail_call_call_target(
        this: *mut Self,
        args: V<CallTarget>,
        args_2: ConstVector<OpIndex>,
        args_3: *const TSCallDescriptor,
    ) -> OpIndex {
        EmitProjectionReducer::reduce_operation_with_3_args::<
            ReduceTailCallContinuationNumberBuiltinsReducer,
            _,
            _,
            _,
            AssemblerBytecodeHandlerReducer,
            TailCallOp,
            _,
            _,
            _,
            (),
            (),
            (),
            (),
            _,
            (),
            _,
            _,
        >(this as *mut EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>, args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_unreachable_4(this: *mut Self) -> OpIndex {
        EmitProjectionReducer::reduce_operation::<
            ReduceUnreachableContinuationEmitProjectionReducer,
            AssemblerBytecodeHandlerReducer,
            UnreachableOp,
            _,
            _,
            (),
            (),
            _,
            _,
            _,
        >(this as *mut EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>)
    }
}
