// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/uniform-reducer-adapter.h

use crate::include::v8_internal::ExternalPointerTag;
use crate::lib::optional::optional_2;
use crate::src::base::template_meta_programming::list::List1_2;
use crate::src::base::vector::Vector;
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
    FloatUnaryOpKind, FrameConstantOpKind, LoadOpKind, OpEffects, OverflowCheckedBinopOpKind, TSCallDescriptor,
    TaggedBitcastOpKind,
};
use crate::src::compiler::turboshaft::representations::{
    FloatRepresentation, MemoryRepresentation, RegisterRepresentation, WordRepresentation,
};
use crate::src::compiler::turboshaft::uniform_reducer_adapter::UniformReducerAdapter;
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::sandbox::trusted_pointer_tag::TrustedPointerTag;
use crate::src::wasm::value_type::ModuleTypeIndex;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReduceAllocateContinuationEmitProjectionReducer {
    pub this_: Ptr<AssemblerOpInterfaceBytecodeHandlerReducer>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReduceBranchContinuationEmitProjectionReducer {
    pub this_: Ptr<AssemblerOpInterfaceBytecodeHandlerReducer>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReduceCallContinuationEmitProjectionReducer {
    pub this_: Ptr<AssemblerOpInterfaceBytecodeHandlerReducer>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReduceChangeContinuationEmitProjectionReducer {
    pub this_: Ptr<AssemblerOpInterfaceBytecodeHandlerReducer>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReduceCommentContinuationNumberBuiltinsReducer {
    pub this_: Ptr<AssemblerOpInterfaceBytecodeHandlerReducer>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReduceComparisonContinuationEmitProjectionReducer {
    pub this_: Ptr<AssemblerOpInterfaceBytecodeHandlerReducer>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReduceConstantContinuationEmitProjectionReducer {
    pub this_: Ptr<AssemblerOpInterfaceBytecodeHandlerReducer>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReduceFloatBinopContinuationEmitProjectionReducer {
    pub this_: Ptr<AssemblerOpInterfaceBytecodeHandlerReducer>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReduceFloatUnaryContinuationNumberBuiltinsReducer {
    pub this_: Ptr<AssemblerOpInterfaceBytecodeHandlerReducer>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReduceFrameConstantContinuationNumberBuiltinsReducer {
    pub this_: Ptr<AssemblerOpInterfaceBytecodeHandlerReducer>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReduceFrameStateContinuationEmitProjectionReducer {
    pub this_: Ptr<AssemblerOpInterfaceBytecodeHandlerReducer>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReduceGotoContinuationEmitProjectionReducer {
    pub this_: Ptr<AssemblerOpInterfaceBytecodeHandlerReducer>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReduceLoadContinuationEmitProjectionReducer {
    pub this_: Ptr<AssemblerOpInterfaceBytecodeHandlerReducer>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReduceLoadExternalPointerContinuationEmitProjectionReducer {
    pub this_: Ptr<AssemblerOpInterfaceBytecodeHandlerReducer>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReduceLoadRootRegisterContinuationEmitProjectionReducer {
    pub this_: Ptr<AssemblerOpInterfaceBytecodeHandlerReducer>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReduceMakeTupleContinuationEmitProjectionReducer {
    pub this_: Ptr<AssemblerOpInterfaceBytecodeHandlerReducer>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReduceOverflowCheckedBinopContinuationEmitProjectionReducer {
    pub this_: Ptr<AssemblerOpInterfaceBytecodeHandlerReducer>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReduceParameterContinuationEmitProjectionReducer {
    pub this_: Ptr<AssemblerOpInterfaceBytecodeHandlerReducer>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReducePendingLoopPhiContinuationEmitProjectionReducer {
    pub this_: Ptr<AssemblerOpInterfaceBytecodeHandlerReducer>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReducePhiContinuationEmitProjectionReducer {
    pub this_: Ptr<AssemblerOpInterfaceBytecodeHandlerReducer>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReduceProjectionContinuationEmitProjectionReducer {
    pub this_: Ptr<AssemblerOpInterfaceBytecodeHandlerReducer>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReduceRttCanonContinuationEmitProjectionReducer {
    pub this_: Ptr<AssemblerOpInterfaceBytecodeHandlerReducer>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReduceShiftContinuationEmitProjectionReducer {
    pub this_: Ptr<AssemblerOpInterfaceBytecodeHandlerReducer>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReduceStoreContinuationEmitProjectionReducer {
    pub this_: Ptr<AssemblerOpInterfaceBytecodeHandlerReducer>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReduceTaggedBitcastContinuationEmitProjectionReducer {
    pub this_: Ptr<AssemblerOpInterfaceBytecodeHandlerReducer>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReduceTailCallContinuationNumberBuiltinsReducer {
    pub this_: Ptr<AssemblerOpInterfaceBytecodeHandlerReducer>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReduceUnreachableContinuationEmitProjectionReducer {
    pub this_: Ptr<AssemblerOpInterfaceBytecodeHandlerReducer>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReduceWordBinopContinuationEmitProjectionReducer {
    pub this_: Ptr<AssemblerOpInterfaceBytecodeHandlerReducer>,
}

impl ReduceAllocateContinuationEmitProjectionReducer {
    #[inline]
    pub unsafe fn reduce(self, args: V<Word64>, args_2: AllocationType, args_3: AllocationAlignment) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerBytecodeHandlerReducer, List1_2>>::reduce_allocate(
            &*self.this_,
            args,
            args_2,
            args_3,
        )
    }

    #[inline]
    pub unsafe fn new(_this: Ptr<AssemblerOpInterfaceBytecodeHandlerReducer>) -> Self { Self { this_: _this } }
}

impl ReduceBranchContinuationEmitProjectionReducer {
    #[inline]
    pub unsafe fn reduce(
        self,
        args: V<Word32>,
        args_2: Ptr<Block>,
        args_3: Ptr<Block>,
        args_4: BranchHint,
    ) -> V<None_> {
        ReducerBase::<GraphEmitter<StackBottom<AssemblerBytecodeHandlerReducer, List1_2>>>::reduce_branch(
            &*self.this_,
            args,
            args_2,
            args_3,
            args_4,
        )
    }

    #[inline]
    pub unsafe fn new(_this: Ptr<AssemblerOpInterfaceBytecodeHandlerReducer>) -> Self { Self { this_: _this } }
}

impl ReduceCallContinuationEmitProjectionReducer {
    #[inline]
    pub unsafe fn reduce(
        self,
        args: V<CallTarget>,
        args_2: OptionalV<LazyFrameState>,
        args_3: Vector<OpIndex>,
        args_4: Ptr<TSCallDescriptor>,
        args_5: OpEffects,
    ) -> V<Any> {
        ReducerBase::<GraphEmitter<StackBottom<AssemblerBytecodeHandlerReducer, List1_2>>>::reduce_call(
            &*self.this_,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        )
    }

    #[inline]
    pub unsafe fn new(_this: Ptr<AssemblerOpInterfaceBytecodeHandlerReducer>) -> Self { Self { this_: _this } }
}

impl ReduceChangeContinuationEmitProjectionReducer {
    #[inline]
    pub unsafe fn new(_this: Ptr<AssemblerOpInterfaceBytecodeHandlerReducer>) -> Self { Self { this_: _this } }
}

impl ReduceCommentContinuationNumberBuiltinsReducer {
    #[inline]
    pub unsafe fn reduce(self, args: Ptr<i8>) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerBytecodeHandlerReducer, List1_2>>::reduce_comment(&*self.this_, args)
    }

    #[inline]
    pub unsafe fn new(_this: Ptr<AssemblerOpInterfaceBytecodeHandlerReducer>) -> Self { Self { this_: _this } }
}

impl ReduceComparisonContinuationEmitProjectionReducer {
    #[inline]
    pub unsafe fn new(_this: Ptr<AssemblerOpInterfaceBytecodeHandlerReducer>) -> Self { Self { this_: _this } }
}

impl ReduceConstantContinuationEmitProjectionReducer {
    #[inline]
    pub unsafe fn new(_this: Ptr<AssemblerOpInterfaceBytecodeHandlerReducer>) -> Self { Self { this_: _this } }
}

impl ReduceFloatBinopContinuationEmitProjectionReducer {
    #[inline]
    pub unsafe fn new(_this: Ptr<AssemblerOpInterfaceBytecodeHandlerReducer>) -> Self { Self { this_: _this } }
}

impl ReduceFloatUnaryContinuationNumberBuiltinsReducer {
    #[inline]
    pub unsafe fn reduce(self, args: V<Float>, args_2: FloatUnaryOpKind, args_3: FloatRepresentation) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerBytecodeHandlerReducer, List1_2>>::reduce_float_unary(
            &*self.this_,
            args,
            args_2,
            args_3,
        )
    }

    #[inline]
    pub unsafe fn new(_this: Ptr<AssemblerOpInterfaceBytecodeHandlerReducer>) -> Self { Self { this_: _this } }
}

impl ReduceFrameConstantContinuationNumberBuiltinsReducer {
    #[inline]
    pub unsafe fn reduce(self, args: FrameConstantOpKind) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerBytecodeHandlerReducer, List1_2>>::reduce_frame_constant(&*self.this_, args)
    }

    #[inline]
    pub unsafe fn new(_this: Ptr<AssemblerOpInterfaceBytecodeHandlerReducer>) -> Self { Self { this_: _this } }
}

impl ReduceFrameStateContinuationEmitProjectionReducer {
    #[inline]
    pub unsafe fn reduce(self, args: Vector<OpIndex>, args_2: bool, args_3: Ptr<FrameStateData>) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerBytecodeHandlerReducer, List1_2>>::reduce_frame_state(
            &*self.this_,
            args,
            args_2,
            args_3,
        )
    }

    #[inline]
    pub unsafe fn new(_this: Ptr<AssemblerOpInterfaceBytecodeHandlerReducer>) -> Self { Self { this_: _this } }
}

impl ReduceGotoContinuationEmitProjectionReducer {
    #[inline]
    pub unsafe fn reduce(self, args: Ptr<Block>, args_2: bool) -> V<None_> {
        ReducerBase::<GraphEmitter<StackBottom<AssemblerBytecodeHandlerReducer, List1_2>>>::reduce_goto(
            &*self.this_,
            args,
            args_2,
        )
    }

    #[inline]
    pub unsafe fn new(_this: Ptr<AssemblerOpInterfaceBytecodeHandlerReducer>) -> Self { Self { this_: _this } }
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
            &*self.this_,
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
    pub unsafe fn new(_this: Ptr<AssemblerOpInterfaceBytecodeHandlerReducer>) -> Self { Self { this_: _this } }
}

impl ReduceLoadExternalPointerContinuationEmitProjectionReducer {
    #[inline]
    pub unsafe fn reduce(self, args: V<Word32>, args_2: ExternalPointerTag) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerBytecodeHandlerReducer, List1_2>>::reduce_load_external_pointer(
            &*self.this_,
            args,
            args_2,
        )
    }

    #[inline]
    pub unsafe fn new(_this: Ptr<AssemblerOpInterfaceBytecodeHandlerReducer>) -> Self { Self { this_: _this } }
}

impl ReduceLoadRootRegisterContinuationEmitProjectionReducer {
    #[inline]
    pub unsafe fn reduce(self) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerBytecodeHandlerReducer, List1_2>>::reduce_load_root_register(&*self.this_)
    }

    #[inline]
    pub unsafe fn new(_this: Ptr<AssemblerOpInterfaceBytecodeHandlerReducer>) -> Self { Self { this_: _this } }
}

impl ReduceMakeTupleContinuationEmitProjectionReducer {
    #[inline]
    pub unsafe fn reduce(self, args: Vector<V<Any>>) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerBytecodeHandlerReducer, List1_2>>::reduce_make_tuple(&*self.this_, args)
    }

    #[inline]
    pub unsafe fn new(_this: Ptr<AssemblerOpInterfaceBytecodeHandlerReducer>) -> Self { Self { this_: _this } }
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
            &*self.this_,
            args,
            args_2,
            args_3,
            args_4,
        )
    }

    #[inline]
    pub unsafe fn new(_this: Ptr<AssemblerOpInterfaceBytecodeHandlerReducer>) -> Self { Self { this_: _this } }
}

impl ReduceParameterContinuationEmitProjectionReducer {
    #[inline]
    pub unsafe fn reduce(self, args: i32, args_2: RegisterRepresentation, args_3: Ptr<i8>) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerBytecodeHandlerReducer, List1_2>>::reduce_parameter(
            &*self.this_,
            args,
            args_2,
            args_3,
        )
    }

    #[inline]
    pub unsafe fn new(_this: Ptr<AssemblerOpInterfaceBytecodeHandlerReducer>) -> Self { Self { this_: _this } }
}

impl ReducePendingLoopPhiContinuationEmitProjectionReducer {
    #[inline]
    pub unsafe fn reduce(self, args: OpIndex, args_2: RegisterRepresentation) -> OpIndex {
        ReducerBase::<GraphEmitter<StackBottom<AssemblerBytecodeHandlerReducer, List1_2>>>::reduce_pending_loop_phi(
            &*self.this_,
            args,
            args_2,
        )
    }

    #[inline]
    pub unsafe fn new(_this: Ptr<AssemblerOpInterfaceBytecodeHandlerReducer>) -> Self { Self { this_: _this } }
}

impl ReducePhiContinuationEmitProjectionReducer {
    #[inline]
    pub unsafe fn reduce(self, args: Vector<OpIndex>, args_2: RegisterRepresentation) -> OpIndex {
        ReducerBase::<GraphEmitter<StackBottom<AssemblerBytecodeHandlerReducer, List1_2>>>::reduce_phi(
            &*self.this_,
            args,
            args_2,
        )
    }

    #[inline]
    pub unsafe fn new(_this: Ptr<AssemblerOpInterfaceBytecodeHandlerReducer>) -> Self { Self { this_: _this } }
}

impl ReduceProjectionContinuationEmitProjectionReducer {
    #[inline]
    pub unsafe fn reduce(self, args: V<Any>, args_2: u16, args_3: RegisterRepresentation) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerBytecodeHandlerReducer, List1_2>>::reduce_projection(
            &*self.this_,
            args,
            args_2,
            args_3,
        )
    }

    #[inline]
    pub unsafe fn new(_this: Ptr<AssemblerOpInterfaceBytecodeHandlerReducer>) -> Self { Self { this_: _this } }
}

impl ReduceRttCanonContinuationEmitProjectionReducer {
    #[inline]
    pub unsafe fn reduce(self, args: V<FixedArray>, args_2: ModuleTypeIndex) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerBytecodeHandlerReducer, List1_2>>::reduce_rtt_canon(
            &*self.this_,
            args,
            args_2,
        )
    }

    #[inline]
    pub unsafe fn new(_this: Ptr<AssemblerOpInterfaceBytecodeHandlerReducer>) -> Self { Self { this_: _this } }
}

impl ReduceShiftContinuationEmitProjectionReducer {
    #[inline]
    pub unsafe fn new(_this: Ptr<AssemblerOpInterfaceBytecodeHandlerReducer>) -> Self { Self { this_: _this } }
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
        args_7: optional_2<u8>,
        args_8: i32,
        args_9: u8,
        args_10: bool,
        args_11: TrustedPointerTag,
    ) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerBytecodeHandlerReducer, List1_2>>::reduce_store(
            &*self.this_,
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
    pub unsafe fn new(_this: Ptr<AssemblerOpInterfaceBytecodeHandlerReducer>) -> Self { Self { this_: _this } }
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
            &*self.this_,
            args,
            args_2,
            args_3,
            args_4,
        )
    }

    #[inline]
    pub unsafe fn new(_this: Ptr<AssemblerOpInterfaceBytecodeHandlerReducer>) -> Self { Self { this_: _this } }
}

impl ReduceTailCallContinuationNumberBuiltinsReducer {
    #[inline]
    pub unsafe fn reduce(self, args: V<CallTarget>, args_2: Vector<OpIndex>, args_3: Ptr<TSCallDescriptor>) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerBytecodeHandlerReducer, List1_2>>::reduce_tail_call(
            &*self.this_,
            args,
            args_2,
            args_3,
        )
    }

    #[inline]
    pub unsafe fn new(_this: Ptr<AssemblerOpInterfaceBytecodeHandlerReducer>) -> Self { Self { this_: _this } }
}

impl ReduceUnreachableContinuationEmitProjectionReducer {
    #[inline]
    pub unsafe fn reduce(self) -> OpIndex {
        GraphEmitter::<StackBottom<AssemblerBytecodeHandlerReducer, List1_2>>::reduce_unreachable(&*self.this_)
    }

    #[inline]
    pub unsafe fn new(_this: Ptr<AssemblerOpInterfaceBytecodeHandlerReducer>) -> Self { Self { this_: _this } }
}

impl ReduceWordBinopContinuationEmitProjectionReducer {
    #[inline]
    pub unsafe fn new(_this: Ptr<AssemblerOpInterfaceBytecodeHandlerReducer>) -> Self { Self { this_: _this } }
}

impl UniformReducerAdapter<AssemblerOpInterfaceBytecodeHandlerReducer> {
    #[inline]
    pub unsafe fn reduce_allocate_word64(
        &self,
        args: V<Word64>,
        args_2: AllocationType,
        args_3: AllocationAlignment,
    ) -> OpIndex {
        self.p()
            .cast::<EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>>()
            .reduce_operation_allocate(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_branch_word32_3(
        &self,
        args: V<Word32>,
        args_2: Ptr<Block>,
        args_3: Ptr<Block>,
        args_4: BranchHint,
    ) -> OpIndex {
        self.p()
            .cast::<EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>>()
            .reduce_operation_branch(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_call_5(
        &self,
        args: V<CallTarget>,
        args_2: OptionalV<LazyFrameState>,
        args_3: Vector<OpIndex>,
        args_4: Ptr<TSCallDescriptor>,
        args_5: OpEffects,
    ) -> OpIndex {
        self.p()
            .cast::<EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>>()
            .reduce_operation_call_feedback_collector_reducer(args, args_2, args_3, args_4, args_5)
    }

    #[inline]
    pub unsafe fn reduce_comment_3(&self, args: Ptr<i8>) -> OpIndex {
        self.p()
            .cast::<EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>>()
            .reduce_operation_comment(args)
    }

    #[inline]
    pub unsafe fn reduce_float_unary_float(
        &self,
        args: V<Float>,
        args_2: FloatUnaryOpKind,
        args_3: FloatRepresentation,
    ) -> OpIndex {
        self.p()
            .cast::<EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>>()
            .reduce_operation_float_unary(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_frame_constant_3(&self, args: FrameConstantOpKind) -> OpIndex {
        self.p()
            .cast::<EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>>()
            .reduce_operation_frame_constant(args)
    }

    #[inline]
    pub unsafe fn reduce_frame_state_5(
        &self,
        args: Vector<OpIndex>,
        args_2: bool,
        args_3: Ptr<FrameStateData>,
    ) -> OpIndex {
        self.p()
            .cast::<EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>>()
            .reduce_operation_frame_state_feedback_collector_reducer(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_goto_3(&self, args: Ptr<Block>, args_2: bool) -> OpIndex {
        self.p()
            .cast::<EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>>()
            .reduce_operation_goto(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_load_3(
        &self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: LoadOpKind,
        args_4: MemoryRepresentation,
        args_5: RegisterRepresentation,
        args_6: i32,
        args_7: u8,
    ) -> OpIndex {
        self.p()
            .cast::<EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>>()
            .reduce_operation_load(args, args_2, args_3, args_4, args_5, args_6, args_7)
    }

    #[inline]
    pub unsafe fn reduce_load_external_pointer_word32(&self, args: V<Word32>, args_2: ExternalPointerTag) -> OpIndex {
        self.p()
            .cast::<EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>>()
            .reduce_operation_load_external_pointer(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_load_root_register_5(&self) -> OpIndex {
        self.p()
            .cast::<EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>>()
            .reduce_operation_load_root_register()
    }

    #[inline]
    pub unsafe fn reduce_make_tuple_any(&self, args: Vector<V<Any>>) -> OpIndex {
        self.p()
            .cast::<EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>>()
            .reduce_operation_make_tuple(args)
    }

    #[inline]
    pub unsafe fn reduce_overflow_checked_binop_word32(
        &self,
        args: V<Word32>,
        args_2: V<Word32>,
        args_3: OverflowCheckedBinopOpKind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        self.p()
            .cast::<EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>>()
            .reduce_operation_overflow_checked_binop(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_parameter_3(&self, args: i32, args_2: RegisterRepresentation, args_3: Ptr<i8>) -> OpIndex {
        self.p()
            .cast::<EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>>()
            .reduce_operation_parameter(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_pending_loop_phi_3(&self, args: OpIndex, args_2: RegisterRepresentation) -> OpIndex {
        self.p()
            .cast::<EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>>()
            .reduce_operation_pending_loop_phi(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_phi_3(&self, args: Vector<OpIndex>, args_2: RegisterRepresentation) -> OpIndex {
        self.p()
            .cast::<EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>>()
            .reduce_operation_phi(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_projection_any_3(&self, args: V<Any>, args_2: u16, args_3: RegisterRepresentation) -> OpIndex {
        self.p()
            .cast::<EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>>()
            .reduce_operation_projection(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_rtt_canon_fixed_array(&self, args: V<FixedArray>, args_2: ModuleTypeIndex) -> OpIndex {
        self.p()
            .cast::<EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>>()
            .reduce_operation_rtt_canon(args, args_2)
    }

    #[inline]
    pub unsafe fn reduce_store_3(
        &self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: OpIndex,
        args_4: LoadOpKind,
        args_5: MemoryRepresentation,
        args_6: WriteBarrierKind,
        args_7: optional_2<u8>,
        args_8: i32,
        args_9: u8,
        args_10: bool,
        args_11: TrustedPointerTag,
    ) -> OpIndex {
        self.p().cast::<EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>>().reduce_operation_store(
            args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10, args_11,
        )
    }

    #[inline]
    pub unsafe fn reduce_tagged_bitcast_op_index_3(
        &self,
        args: OpIndex,
        args_2: RegisterRepresentation,
        args_3: RegisterRepresentation,
        args_4: TaggedBitcastOpKind,
    ) -> OpIndex {
        self.p()
            .cast::<EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>>()
            .reduce_operation_tagged_bitcast(args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn reduce_tail_call_call_target(
        &self,
        args: V<CallTarget>,
        args_2: Vector<OpIndex>,
        args_3: Ptr<TSCallDescriptor>,
    ) -> OpIndex {
        self.p()
            .cast::<EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>>()
            .reduce_operation_tail_call(args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn reduce_unreachable_5(&self) -> OpIndex {
        self.p()
            .cast::<EmitProjectionReducer<AssemblerOpInterfaceBytecodeHandlerReducer>>()
            .reduce_operation_unreachable()
    }
}
