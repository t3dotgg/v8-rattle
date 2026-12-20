// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/uniform-reducer-adapter.h

use crate::include::v8_internal::ExternalPointerTag;
use crate::src::base::vector::{Vector_const_OpIndex, Vector_const_V_Any};
use crate::src::builtins::copies::src::compiler::turboshaft::assembler::{
    AssemblerOpInterface_4a7d, EmitProjectionReducer_5904, GraphEmitter_b11c, ReducerBase_d13f,
};
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::common::globals::{AllocationAlignment, AllocationType, BranchHint};
use crate::src::compiler::turboshaft::deopt_data::FrameStateData;
use crate::src::compiler::turboshaft::graph::Block;
use crate::src::compiler::turboshaft::index::{
    OpIndex, OptionalOpIndex, OptionalV_LazyFrameState, V_Any, V_CallTarget, V_FixedArray, V_Float, V_Float32,
    V_Float64, V_None_, V_Word, V_Word32, V_Word64,
};
use crate::src::compiler::turboshaft::operations::{
    ChangeOp_Assumption, ChangeOp_Kind, ComparisonOp_Kind, ConstantOp_Kind, ConstantOp_Storage, FloatBinopOp_Kind,
    FloatUnaryOp_Kind, FrameConstantOp_Kind, LoadOp_Kind, OpEffects, OverflowCheckedBinopOp_Kind, ShiftOp_Kind,
    TSCallDescriptor, TaggedBitcastOp_Kind, WordBinopOp_Kind,
};
use crate::src::compiler::turboshaft::representations::{
    FloatRepresentation, MemoryRepresentation, RegisterRepresentation, WordRepresentation,
};
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::copies::lib::__optional::optional::optional_AtomicMemoryOrder;
use crate::src::objects::tagged::Tagged_Smi;
use crate::src::sandbox::trusted_pointer_tag::TrustedPointerTag;
use crate::src::utils::boxed_float::{Float32, Float64};
use crate::src::wasm::value_type::ModuleTypeIndex;

// UniformReducerAdapter allows to handle all operations uniformly during a
// reduction by wiring all ReduceInputGraphXyz and ReduceXyz calls through
// a single ReduceInputGraphOperation and ReduceOperation, respectively.
//
// This is how to use the adapter with your reducer MyReducer, which can then
// be used in a ReducerStack like any other reducer):
//
// template <typename Next>
// class MyReducer : public UniformReducerAdapter<MyReducer, Next> {
//  public:
//   TURBOSHAFT_REDUCER_BOILERPLATE()
//   using Adapter = UniformReducerAdapter<MyReducer, Next>;
//
//   OpIndex ReduceInputGraphConstant(OpIndex ig_index, const ConstantOp& op) {
//     /* Handle ConstantOps separately */
//     /* ... */
//
//     /* Call Adapter::ReduceInputGraphConstant(index, op) to also run */
//     /* through the generic handling in ReduceInputGraphOperation */
//     return Next::ReduceInputGraphConstant(index, op);
//   }
//
//   template <typename Op, typename Continuation>
//   OpIndex ReduceInputGraphOperation(OpIndex ig_index, const Op& op) {
//     /* Handle all (other) operations uniformly */
//     /* ... */
//
//     /* Forward to next reducer using the Continuation object */
//     return Continuation{this}.ReduceInputGraph(ig_index, op);
//   }
//
//   OpIndex ReduceConstant(ConstantOp::Kind kind, ConstantOp::Storage st) {
//     /* Handle Constants separately */
//     /* ... */
//
//     /* Call Adapter::ReduceConstant(kind, st) to also run through the */
//     /* generic handling in ReduceOperation */
//     return Next::ReduceConstant(kind, st);
//   }
//
//   template <Opcode opcode, typename Continuation, typename... Args>
//   OpIndex ReduceOperation(Args... args) {
//     /* Handle all (other) operations uniformly */
//     /* ... */
//
//     /* Forward to next reducer using the Continuation object */
//     return Continuation{this}.Reduce(args...);
//   }
//
//  private:
//   /* ... */
// };
//
// NOTICE: Inside the ReduceXyz and ReduceInputGraphXyz callbacks of MyReducer,
// you need to make a choice:
//
//   A) Call Next::ReduceXyz (or Next::ReduceInputGraphXyz) to forward to the
//      next reducer in the stack. Then the uniform ReduceOperation (and
//      ReduceInputGraphOperation) of the current reducer is not visited for
//      OperationXyz.
//   B) Call Adapter::ReduceXyz (or Adapter::ReduceInputGraphXyz) to forward to
//      the uniform ReduceOperation (and ReduceInputGraphOperation) such that
//      OperationXyz is also processed by those (in addition to the special
//      handling in ReduceXyz and ReduceInputGraphXyz).
//
// For the above MyReducer, consider this CopyingPhase<R1, MyReducer, R2>.
// Then the ReduceInputGraph (RIG) and Reduce (R) implementations are visited as
// follows for Operations OpA and OpB (and all other operations that are not
// ConstantOp), when all reducers just forward to Next. For ConstantOp, the
// reduction is equivalent to any "normal" reducer that does not use a
// UniformReducerAdapter.
//
//
// InputGraph OpA                     OpB     ____________________________
//             |                       |     |  ___                       |
//             |                       |     | |   |                      |
//             v                       v     | |   v                      v
// R1        RIGOpA                  RIGOpB  | |  ROpA                   ROpB
//             |     __          __    |     | |   |    ___        ___    |
//             |    |  |        |  |   |     | |   |   |   |      |   |   |
//             |    |  v        v  |   |     | |   |   |   v      v   |   |
// MyReducer   |    | RIGOperation |   |     | |   |   |  ROperation  |   |
//             v    |      v       |   |     | |   v   |      v       |   v
// (Adapter) RIGOpA | Continuation | RIGOpB  | |  ROpA | Continuation |  ROpB
//             |____|  |        |  |___|     | |   |___|  |        |  |___|
//                     |        |            | |          |        |
//              _______|        |______      | |    ______|        |______
//             |                       |     | |   |                      |
//             |                       |     | |   |                      |
//             v                       v     | |   v                      v
// R2        RIGOpA                  RIGOpB  | |  ROpA                   ROpB
//             |                       |_____| |   |                      |
//             |_______________________________|   |                      |
//                                                 v                      v
// OutputGraph                                    OpA                    OpB
//
//
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniformReducerAdapter_7556 {
    pub base: AssemblerOpInterface_4a7d,
}

impl UniformReducerAdapter_7556 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { AssemblerOpInterface_4a7d::ctor(this as *mut AssemblerOpInterface_4a7d); }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { AssemblerOpInterface_4a7d::dtor(this as *mut AssemblerOpInterface_4a7d); }

    #[inline]
    pub unsafe fn ReduceAllocate_V_Word64_bca9(
        this: *mut Self,
        args: V_Word64,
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
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniformReducerAdapter_7556_ReduceAllocateContinuation {
    pub this__: *mut AssemblerOpInterface_4a7d,
}

impl UniformReducerAdapter_7556_ReduceAllocateContinuation {
    #[inline]
    pub unsafe fn Reduce_V_Word64_5805(
        self,
        args: V_Word64,
        args_2: AllocationType,
        args_3: AllocationAlignment,
    ) -> OpIndex {
        GraphEmitter_b11c::ReduceAllocate_V_Word64_020c(self.this__ as *mut GraphEmitter_b11c, args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn new(_this: *mut AssemblerOpInterface_4a7d) -> Self { Self { this__: _this } }
}

impl UniformReducerAdapter_7556 {
    #[inline]
    pub unsafe fn ReduceBranch_V_Word32_b463(
        this: *mut Self,
        args: V_Word32,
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
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniformReducerAdapter_7556_ReduceBranchContinuation {
    pub this__: *mut AssemblerOpInterface_4a7d,
}

impl UniformReducerAdapter_7556_ReduceBranchContinuation {
    #[inline]
    pub unsafe fn Reduce_V_Word32_e88b(
        self,
        args: V_Word32,
        args_2: *mut Block,
        args_3: *mut Block,
        args_4: BranchHint,
    ) -> V_None_ {
        ReducerBase_d13f::ReduceBranch(self.this__ as *mut ReducerBase_d13f, args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn new(_this: *mut AssemblerOpInterface_4a7d) -> Self { Self { this__: _this } }
}

impl UniformReducerAdapter_7556 {
    #[inline]
    pub unsafe fn ReduceCall_V_CallTarget_2af9(
        this: *mut Self,
        args: V_CallTarget,
        args_2: OptionalV_LazyFrameState,
        args_3: Vector_const_OpIndex,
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
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniformReducerAdapter_7556_ReduceCallContinuation {
    pub this__: *mut AssemblerOpInterface_4a7d,
}

impl UniformReducerAdapter_7556_ReduceCallContinuation {
    #[inline]
    pub unsafe fn Reduce_V_CallTarget_2a11(
        self,
        args: V_CallTarget,
        args_2: OptionalV_LazyFrameState,
        args_3: Vector_const_OpIndex,
        args_4: *const TSCallDescriptor,
        args_5: OpEffects,
    ) -> V_Any {
        ReducerBase_d13f::ReduceCall(self.this__ as *mut ReducerBase_d13f, args, args_2, args_3, args_4, args_5)
    }

    #[inline]
    pub unsafe fn new(_this: *mut AssemblerOpInterface_4a7d) -> Self { Self { this__: _this } }
}

impl UniformReducerAdapter_7556 {
    #[inline]
    pub unsafe fn ReduceChange_V_Float64_Kind_0893(
        this: *mut Self,
        args: V_Float64,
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
    pub unsafe fn ReduceChange_V_Word32_Kind_a6cc(
        this: *mut Self,
        args: V_Word32,
        args_2: ChangeOp_Kind,
        args_3: ChangeOp_Assumption,
        args_4: WordRepresentation,
        args_5: FloatRepresentation,
    ) -> OpIndex {
        EmitProjectionReducer_5904::ReduceOperation_76_f5dd(
            this as *mut EmitProjectionReducer_5904,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        )
    }

    #[inline]
    pub unsafe fn ReduceChange_V_Word32_Kind_a5f3(
        this: *mut Self,
        args: V_Word32,
        args_2: ChangeOp_Kind,
        args_3: ChangeOp_Assumption,
        args_4: WordRepresentation,
        args_5: WordRepresentation,
    ) -> OpIndex {
        EmitProjectionReducer_5904::ReduceOperation_76_ffab(
            this as *mut EmitProjectionReducer_5904,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        )
    }

    #[inline]
    pub unsafe fn ReduceChange_V_Word64_Kind_6413(
        this: *mut Self,
        args: V_Word64,
        args_2: ChangeOp_Kind,
        args_3: ChangeOp_Assumption,
        args_4: WordRepresentation,
        args_5: FloatRepresentation,
    ) -> OpIndex {
        EmitProjectionReducer_5904::ReduceOperation_76_1520(
            this as *mut EmitProjectionReducer_5904,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        )
    }

    #[inline]
    pub unsafe fn ReduceChange_V_Word64_Kind_45ba(
        this: *mut Self,
        args: V_Word64,
        args_2: ChangeOp_Kind,
        args_3: ChangeOp_Assumption,
        args_4: WordRepresentation,
        args_5: WordRepresentation,
    ) -> OpIndex {
        EmitProjectionReducer_5904::ReduceOperation_76_33c6(
            this as *mut EmitProjectionReducer_5904,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniformReducerAdapter_7556_ReduceChangeContinuation {
    pub this__: *mut AssemblerOpInterface_4a7d,
}

impl UniformReducerAdapter_7556_ReduceChangeContinuation {
    #[inline]
    pub unsafe fn Reduce_V_Float64_Kind_7281(
        self,
        args: V_Float64,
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
    pub unsafe fn Reduce_V_Word32_Kind_36b0(
        self,
        args: V_Word32,
        args_2: ChangeOp_Kind,
        args_3: ChangeOp_Assumption,
        args_4: WordRepresentation,
        args_5: FloatRepresentation,
    ) -> OpIndex {
        GraphEmitter_b11c::ReduceChange_V_Word32_Kind_8941(
            self.this__ as *mut GraphEmitter_b11c,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        )
    }

    #[inline]
    pub unsafe fn Reduce_V_Word32_Kind_d376(
        self,
        args: V_Word32,
        args_2: ChangeOp_Kind,
        args_3: ChangeOp_Assumption,
        args_4: WordRepresentation,
        args_5: WordRepresentation,
    ) -> OpIndex {
        GraphEmitter_b11c::ReduceChange_V_Word32_Kind_84ee(
            self.this__ as *mut GraphEmitter_b11c,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        )
    }

    #[inline]
    pub unsafe fn Reduce_V_Word64_Kind_b193(
        self,
        args: V_Word64,
        args_2: ChangeOp_Kind,
        args_3: ChangeOp_Assumption,
        args_4: WordRepresentation,
        args_5: FloatRepresentation,
    ) -> OpIndex {
        GraphEmitter_b11c::ReduceChange_V_Word64_Kind_9814(
            self.this__ as *mut GraphEmitter_b11c,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        )
    }

    #[inline]
    pub unsafe fn Reduce_V_Word64_Kind_7465(
        self,
        args: V_Word64,
        args_2: ChangeOp_Kind,
        args_3: ChangeOp_Assumption,
        args_4: WordRepresentation,
        args_5: WordRepresentation,
    ) -> OpIndex {
        GraphEmitter_b11c::ReduceChange_V_Word64_Kind_6219(
            self.this__ as *mut GraphEmitter_b11c,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        )
    }

    #[inline]
    pub unsafe fn new(_this: *mut AssemblerOpInterface_4a7d) -> Self { Self { this__: _this } }
}

impl UniformReducerAdapter_7556 {
    #[inline]
    pub unsafe fn ReduceComment_const_i8_ptr(this: *mut Self, args: *const i8) -> OpIndex {
        EmitProjectionReducer_5904::ReduceOperation_112_ac63(this as *mut EmitProjectionReducer_5904, args)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniformReducerAdapter_7556_ReduceCommentContinuation {
    pub this__: *mut AssemblerOpInterface_4a7d,
}

impl UniformReducerAdapter_7556_ReduceCommentContinuation {
    #[inline]
    pub unsafe fn Reduce_const_i8_ptr(self, args: *const i8) -> OpIndex {
        GraphEmitter_b11c::ReduceComment_const_i8_ptr(self.this__ as *mut GraphEmitter_b11c, args)
    }

    #[inline]
    pub unsafe fn new(_this: *mut AssemblerOpInterface_4a7d) -> Self { Self { this__: _this } }
}

impl UniformReducerAdapter_7556 {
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
    pub unsafe fn ReduceComparison_V_Float32_038a(
        this: *mut Self,
        args: V_Float32,
        args_2: V_Float32,
        args_3: ComparisonOp_Kind,
        args_4: FloatRepresentation,
    ) -> OpIndex {
        EmitProjectionReducer_5904::ReduceOperation_75_fec9(
            this as *mut EmitProjectionReducer_5904,
            args,
            args_2,
            args_3,
            args_4,
        )
    }

    #[inline]
    pub unsafe fn ReduceComparison_V_Float64_054e(
        this: *mut Self,
        args: V_Float64,
        args_2: V_Float64,
        args_3: ComparisonOp_Kind,
        args_4: FloatRepresentation,
    ) -> OpIndex {
        EmitProjectionReducer_5904::ReduceOperation_75_fc49(
            this as *mut EmitProjectionReducer_5904,
            args,
            args_2,
            args_3,
            args_4,
        )
    }

    #[inline]
    pub unsafe fn ReduceComparison_V_Word32_1e4c(
        this: *mut Self,
        args: V_Word32,
        args_2: V_Word32,
        args_3: ComparisonOp_Kind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        EmitProjectionReducer_5904::ReduceOperation_75_6b45(
            this as *mut EmitProjectionReducer_5904,
            args,
            args_2,
            args_3,
            args_4,
        )
    }

    #[inline]
    pub unsafe fn ReduceComparison_V_Word64_b134(
        this: *mut Self,
        args: V_Word64,
        args_2: V_Word64,
        args_3: ComparisonOp_Kind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        EmitProjectionReducer_5904::ReduceOperation_75_53ab(
            this as *mut EmitProjectionReducer_5904,
            args,
            args_2,
            args_3,
            args_4,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniformReducerAdapter_7556_ReduceComparisonContinuation {
    pub this__: *mut AssemblerOpInterface_4a7d,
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
    pub unsafe fn Reduce_V_Float32_cb69(
        self,
        args: V_Float32,
        args_2: V_Float32,
        args_3: ComparisonOp_Kind,
        args_4: FloatRepresentation,
    ) -> OpIndex {
        GraphEmitter_b11c::ReduceComparison_V_Float32_72cd(
            self.this__ as *mut GraphEmitter_b11c,
            args,
            args_2,
            args_3,
            args_4,
        )
    }

    #[inline]
    pub unsafe fn Reduce_V_Float64_b2d1(
        self,
        args: V_Float64,
        args_2: V_Float64,
        args_3: ComparisonOp_Kind,
        args_4: FloatRepresentation,
    ) -> OpIndex {
        GraphEmitter_b11c::ReduceComparison_V_Float64_58dc(
            self.this__ as *mut GraphEmitter_b11c,
            args,
            args_2,
            args_3,
            args_4,
        )
    }

    #[inline]
    pub unsafe fn Reduce_V_Word32_1893(
        self,
        args: V_Word32,
        args_2: V_Word32,
        args_3: ComparisonOp_Kind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        GraphEmitter_b11c::ReduceComparison_V_Word32_ca69(
            self.this__ as *mut GraphEmitter_b11c,
            args,
            args_2,
            args_3,
            args_4,
        )
    }

    #[inline]
    pub unsafe fn Reduce_V_Word64_4e8a(
        self,
        args: V_Word64,
        args_2: V_Word64,
        args_3: ComparisonOp_Kind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        GraphEmitter_b11c::ReduceComparison_V_Word64_e6ce(
            self.this__ as *mut GraphEmitter_b11c,
            args,
            args_2,
            args_3,
            args_4,
        )
    }

    #[inline]
    pub unsafe fn new(_this: *mut AssemblerOpInterface_4a7d) -> Self { Self { this__: _this } }
}

impl UniformReducerAdapter_7556 {
    #[inline]
    pub unsafe fn ReduceConstant_Kind_usize(this: *mut Self, args: ConstantOp_Kind, args_2: usize) -> OpIndex {
        EmitProjectionReducer_5904::ReduceOperation_82_c21e(this as *mut EmitProjectionReducer_5904, args, args_2)
    }

    #[inline]
    pub unsafe fn ReduceConstant_Kind_ExternalReference(
        this: *mut Self,
        args: ConstantOp_Kind,
        args_2: ExternalReference,
    ) -> OpIndex {
        EmitProjectionReducer_5904::ReduceOperation_82_42e9(this as *mut EmitProjectionReducer_5904, args, args_2)
    }

    #[inline]
    pub unsafe fn ReduceConstant_Kind_Float32(this: *mut Self, args: ConstantOp_Kind, args_2: Float32) -> OpIndex {
        EmitProjectionReducer_5904::ReduceOperation_82_7a2d(this as *mut EmitProjectionReducer_5904, args, args_2)
    }

    #[inline]
    pub unsafe fn ReduceConstant_Kind_Float64(this: *mut Self, args: ConstantOp_Kind, args_2: Float64) -> OpIndex {
        EmitProjectionReducer_5904::ReduceOperation_82_8715(this as *mut EmitProjectionReducer_5904, args, args_2)
    }

    #[inline]
    pub unsafe fn ReduceConstant_Kind_Tagged_Smi(
        this: *mut Self,
        args: ConstantOp_Kind,
        args_2: Tagged_Smi,
    ) -> OpIndex {
        EmitProjectionReducer_5904::ReduceOperation_82_6d67(this as *mut EmitProjectionReducer_5904, args, args_2)
    }

    #[inline]
    pub unsafe fn ReduceConstant_Kind_Storage(
        this: *mut Self,
        args: ConstantOp_Kind,
        args_2: ConstantOp_Storage,
    ) -> OpIndex {
        EmitProjectionReducer_5904::ReduceOperation_82_67c1(this as *mut EmitProjectionReducer_5904, args, args_2)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniformReducerAdapter_7556_ReduceConstantContinuation {
    pub this__: *mut AssemblerOpInterface_4a7d,
}

impl UniformReducerAdapter_7556_ReduceConstantContinuation {
    #[inline]
    pub unsafe fn Reduce_Kind_usize(self, args: ConstantOp_Kind, args_2: usize) -> OpIndex {
        GraphEmitter_b11c::ReduceConstant_Kind_usize(self.this__ as *mut GraphEmitter_b11c, args, args_2)
    }

    #[inline]
    pub unsafe fn Reduce_Kind_ExternalReference(self, args: ConstantOp_Kind, args_2: ExternalReference) -> OpIndex {
        GraphEmitter_b11c::ReduceConstant_Kind_ExternalReference(self.this__ as *mut GraphEmitter_b11c, args, args_2)
    }

    #[inline]
    pub unsafe fn Reduce_Kind_Float32(self, args: ConstantOp_Kind, args_2: Float32) -> OpIndex {
        GraphEmitter_b11c::ReduceConstant_Kind_Float32(self.this__ as *mut GraphEmitter_b11c, args, args_2)
    }

    #[inline]
    pub unsafe fn Reduce_Kind_Float64(self, args: ConstantOp_Kind, args_2: Float64) -> OpIndex {
        GraphEmitter_b11c::ReduceConstant_Kind_Float64(self.this__ as *mut GraphEmitter_b11c, args, args_2)
    }

    #[inline]
    pub unsafe fn Reduce_Kind_Tagged_Smi(self, args: ConstantOp_Kind, args_2: Tagged_Smi) -> OpIndex {
        GraphEmitter_b11c::ReduceConstant_Kind_Tagged_Smi(self.this__ as *mut GraphEmitter_b11c, args, args_2)
    }

    #[inline]
    pub unsafe fn Reduce_Kind_Storage(self, args: ConstantOp_Kind, args_2: ConstantOp_Storage) -> OpIndex {
        GraphEmitter_b11c::ReduceConstant_Kind_Storage(self.this__ as *mut GraphEmitter_b11c, args, args_2)
    }

    #[inline]
    pub unsafe fn new(_this: *mut AssemblerOpInterface_4a7d) -> Self { Self { this__: _this } }
}

impl UniformReducerAdapter_7556 {
    #[inline]
    pub unsafe fn ReduceFloatBinop_V_Float32_a56b(
        this: *mut Self,
        args: V_Float32,
        args_2: V_Float32,
        args_3: FloatBinopOp_Kind,
        args_4: FloatRepresentation,
    ) -> OpIndex {
        EmitProjectionReducer_5904::ReduceOperation_65_720b(
            this as *mut EmitProjectionReducer_5904,
            args,
            args_2,
            args_3,
            args_4,
        )
    }

    #[inline]
    pub unsafe fn ReduceFloatBinop_V_Float64_de51(
        this: *mut Self,
        args: V_Float64,
        args_2: V_Float64,
        args_3: FloatBinopOp_Kind,
        args_4: FloatRepresentation,
    ) -> OpIndex {
        EmitProjectionReducer_5904::ReduceOperation_65_5ca3(
            this as *mut EmitProjectionReducer_5904,
            args,
            args_2,
            args_3,
            args_4,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniformReducerAdapter_7556_ReduceFloatBinopContinuation {
    pub this__: *mut AssemblerOpInterface_4a7d,
}

impl UniformReducerAdapter_7556_ReduceFloatBinopContinuation {
    #[inline]
    pub unsafe fn Reduce_V_Float32_f037(
        self,
        args: V_Float32,
        args_2: V_Float32,
        args_3: FloatBinopOp_Kind,
        args_4: FloatRepresentation,
    ) -> OpIndex {
        GraphEmitter_b11c::ReduceFloatBinop_V_Float32_bbc2(
            self.this__ as *mut GraphEmitter_b11c,
            args,
            args_2,
            args_3,
            args_4,
        )
    }

    #[inline]
    pub unsafe fn Reduce_V_Float64_077e(
        self,
        args: V_Float64,
        args_2: V_Float64,
        args_3: FloatBinopOp_Kind,
        args_4: FloatRepresentation,
    ) -> OpIndex {
        GraphEmitter_b11c::ReduceFloatBinop_V_Float64_d58e(
            self.this__ as *mut GraphEmitter_b11c,
            args,
            args_2,
            args_3,
            args_4,
        )
    }

    #[inline]
    pub unsafe fn new(_this: *mut AssemblerOpInterface_4a7d) -> Self { Self { this__: _this } }
}

impl UniformReducerAdapter_7556 {
    #[inline]
    pub unsafe fn ReduceFloatUnary_V_Float_Kind_FloatRepresentation(
        this: *mut Self,
        args: V_Float,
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
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniformReducerAdapter_7556_ReduceFloatUnaryContinuation {
    pub this__: *mut AssemblerOpInterface_4a7d,
}

impl UniformReducerAdapter_7556_ReduceFloatUnaryContinuation {
    #[inline]
    pub unsafe fn Reduce_V_Float_Kind_FloatRepresentation(
        self,
        args: V_Float,
        args_2: FloatUnaryOp_Kind,
        args_3: FloatRepresentation,
    ) -> OpIndex {
        GraphEmitter_b11c::ReduceFloatUnary_V_Float_Kind_FloatRepresentation(
            self.this__ as *mut GraphEmitter_b11c,
            args,
            args_2,
            args_3,
        )
    }

    #[inline]
    pub unsafe fn new(_this: *mut AssemblerOpInterface_4a7d) -> Self { Self { this__: _this } }
}

impl UniformReducerAdapter_7556 {
    #[inline]
    pub unsafe fn ReduceFrameConstant_Kind(this: *mut Self, args: FrameConstantOp_Kind) -> OpIndex {
        EmitProjectionReducer_5904::ReduceOperation_92_0bde(this as *mut EmitProjectionReducer_5904, args)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniformReducerAdapter_7556_ReduceFrameConstantContinuation {
    pub this__: *mut AssemblerOpInterface_4a7d,
}

impl UniformReducerAdapter_7556_ReduceFrameConstantContinuation {
    #[inline]
    pub unsafe fn Reduce_Kind(self, args: FrameConstantOp_Kind) -> OpIndex {
        GraphEmitter_b11c::ReduceFrameConstant_Kind(self.this__ as *mut GraphEmitter_b11c, args)
    }

    #[inline]
    pub unsafe fn new(_this: *mut AssemblerOpInterface_4a7d) -> Self { Self { this__: _this } }
}

impl UniformReducerAdapter_7556 {
    #[inline]
    pub unsafe fn ReduceFrameState_45c7(
        this: *mut Self,
        args: Vector_const_OpIndex,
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
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniformReducerAdapter_7556_ReduceFrameStateContinuation {
    pub this__: *mut AssemblerOpInterface_4a7d,
}

impl UniformReducerAdapter_7556_ReduceFrameStateContinuation {
    #[inline]
    pub unsafe fn Reduce_7506(
        self,
        args: Vector_const_OpIndex,
        args_2: bool,
        args_3: *const FrameStateData,
    ) -> OpIndex {
        GraphEmitter_b11c::ReduceFrameState_d4d0(self.this__ as *mut GraphEmitter_b11c, args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn new(_this: *mut AssemblerOpInterface_4a7d) -> Self { Self { this__: _this } }
}

impl UniformReducerAdapter_7556 {
    #[inline]
    pub unsafe fn ReduceGoto_Block_ptr_bool(this: *mut Self, args: *mut Block, args_2: bool) -> OpIndex {
        EmitProjectionReducer_5904::ReduceOperation_1_c90d(this as *mut EmitProjectionReducer_5904, args, args_2)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniformReducerAdapter_7556_ReduceGotoContinuation {
    pub this__: *mut AssemblerOpInterface_4a7d,
}

impl UniformReducerAdapter_7556_ReduceGotoContinuation {
    #[inline]
    pub unsafe fn Reduce_Block_ptr_bool(self, args: *mut Block, args_2: bool) -> V_None_ {
        ReducerBase_d13f::ReduceGoto(self.this__ as *mut ReducerBase_d13f, args, args_2)
    }

    #[inline]
    pub unsafe fn new(_this: *mut AssemblerOpInterface_4a7d) -> Self { Self { this__: _this } }
}

impl UniformReducerAdapter_7556 {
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
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniformReducerAdapter_7556_ReduceLoadContinuation {
    pub this__: *mut AssemblerOpInterface_4a7d,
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
    pub unsafe fn new(_this: *mut AssemblerOpInterface_4a7d) -> Self { Self { this__: _this } }
}

impl UniformReducerAdapter_7556 {
    #[inline]
    pub unsafe fn ReduceLoadExternalPointer_V_Word32_ExternalPointerTag(
        this: *mut Self,
        args: V_Word32,
        args_2: ExternalPointerTag,
    ) -> OpIndex {
        EmitProjectionReducer_5904::ReduceOperation_187_437a(this as *mut EmitProjectionReducer_5904, args, args_2)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniformReducerAdapter_7556_ReduceLoadExternalPointerContinuation {
    pub this__: *mut AssemblerOpInterface_4a7d,
}

impl UniformReducerAdapter_7556_ReduceLoadExternalPointerContinuation {
    #[inline]
    pub unsafe fn Reduce_V_Word32_ExternalPointerTag(self, args: V_Word32, args_2: ExternalPointerTag) -> OpIndex {
        GraphEmitter_b11c::ReduceLoadExternalPointer_V_Word32_ExternalPointerTag(
            self.this__ as *mut GraphEmitter_b11c,
            args,
            args_2,
        )
    }

    #[inline]
    pub unsafe fn new(_this: *mut AssemblerOpInterface_4a7d) -> Self { Self { this__: _this } }
}

impl UniformReducerAdapter_7556 {
    #[inline]
    pub unsafe fn ReduceLoadRootRegister(this: *mut Self) -> OpIndex {
        EmitProjectionReducer_5904::ReduceOperation_83_ed7c(this as *mut EmitProjectionReducer_5904)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniformReducerAdapter_7556_ReduceLoadRootRegisterContinuation {
    pub this__: *mut AssemblerOpInterface_4a7d,
}

impl UniformReducerAdapter_7556_ReduceLoadRootRegisterContinuation {
    #[inline]
    pub unsafe fn Reduce(self) -> OpIndex {
        GraphEmitter_b11c::ReduceLoadRootRegister(self.this__ as *mut GraphEmitter_b11c)
    }

    #[inline]
    pub unsafe fn new(_this: *mut AssemblerOpInterface_4a7d) -> Self { Self { this__: _this } }
}

impl UniformReducerAdapter_7556 {
    #[inline]
    pub unsafe fn ReduceMakeTuple_Vector_const_V_Any(this: *mut Self, args: Vector_const_V_Any) -> OpIndex {
        EmitProjectionReducer_5904::ReduceOperation_105_c879(this as *mut EmitProjectionReducer_5904, args)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniformReducerAdapter_7556_ReduceMakeTupleContinuation {
    pub this__: *mut AssemblerOpInterface_4a7d,
}

impl UniformReducerAdapter_7556_ReduceMakeTupleContinuation {
    #[inline]
    pub unsafe fn Reduce_Vector_const_V_Any(self, args: Vector_const_V_Any) -> OpIndex {
        GraphEmitter_b11c::ReduceMakeTuple_Vector_const_V_Any(self.this__ as *mut GraphEmitter_b11c, args)
    }

    #[inline]
    pub unsafe fn new(_this: *mut AssemblerOpInterface_4a7d) -> Self { Self { this__: _this } }
}

impl UniformReducerAdapter_7556 {
    #[inline]
    pub unsafe fn ReduceOverflowCheckedBinop_V_Word32_818d(
        this: *mut Self,
        args: V_Word32,
        args_2: V_Word32,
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
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniformReducerAdapter_7556_ReduceOverflowCheckedBinopContinuation {
    pub this__: *mut AssemblerOpInterface_4a7d,
}

impl UniformReducerAdapter_7556_ReduceOverflowCheckedBinopContinuation {
    #[inline]
    pub unsafe fn Reduce_V_Word32_57d9(
        self,
        args: V_Word32,
        args_2: V_Word32,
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
    pub unsafe fn new(_this: *mut AssemblerOpInterface_4a7d) -> Self { Self { this__: _this } }
}

impl UniformReducerAdapter_7556 {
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
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniformReducerAdapter_7556_ReduceParameterContinuation {
    pub this__: *mut AssemblerOpInterface_4a7d,
}

impl UniformReducerAdapter_7556_ReduceParameterContinuation {
    #[inline]
    pub unsafe fn Reduce_i32_6357(self, args: i32, args_2: RegisterRepresentation, args_3: *const i8) -> OpIndex {
        GraphEmitter_b11c::ReduceParameter_i32_55d0(self.this__ as *mut GraphEmitter_b11c, args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn new(_this: *mut AssemblerOpInterface_4a7d) -> Self { Self { this__: _this } }
}

impl UniformReducerAdapter_7556 {
    #[inline]
    pub unsafe fn ReducePendingLoopPhi_OpIndex_RegisterRepresentation(
        this: *mut Self,
        args: OpIndex,
        args_2: RegisterRepresentation,
    ) -> OpIndex {
        EmitProjectionReducer_5904::ReduceOperation_81_788a(this as *mut EmitProjectionReducer_5904, args, args_2)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniformReducerAdapter_7556_ReducePendingLoopPhiContinuation {
    pub this__: *mut AssemblerOpInterface_4a7d,
}

impl UniformReducerAdapter_7556_ReducePendingLoopPhiContinuation {
    #[inline]
    pub unsafe fn Reduce_OpIndex_RegisterRepresentation(
        self,
        args: OpIndex,
        args_2: RegisterRepresentation,
    ) -> OpIndex {
        ReducerBase_d13f::ReducePendingLoopPhi(self.this__ as *mut ReducerBase_d13f, args, args_2)
    }

    #[inline]
    pub unsafe fn new(_this: *mut AssemblerOpInterface_4a7d) -> Self { Self { this__: _this } }
}

impl UniformReducerAdapter_7556 {
    #[inline]
    pub unsafe fn ReducePhi_786e(
        this: *mut Self,
        args: Vector_const_OpIndex,
        args_2: RegisterRepresentation,
    ) -> OpIndex {
        EmitProjectionReducer_5904::ReduceOperation_100_76ff(this as *mut EmitProjectionReducer_5904, args, args_2)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniformReducerAdapter_7556_ReducePhiContinuation {
    pub this__: *mut AssemblerOpInterface_4a7d,
}

impl UniformReducerAdapter_7556_ReducePhiContinuation {
    #[inline]
    pub unsafe fn Reduce_dcb1(self, args: Vector_const_OpIndex, args_2: RegisterRepresentation) -> OpIndex {
        ReducerBase_d13f::ReducePhi(self.this__ as *mut ReducerBase_d13f, args, args_2)
    }

    #[inline]
    pub unsafe fn new(_this: *mut AssemblerOpInterface_4a7d) -> Self { Self { this__: _this } }
}

impl UniformReducerAdapter_7556 {
    #[inline]
    pub unsafe fn ReduceProjection_V_Any_u16_RegisterRepresentation(
        this: *mut Self,
        args: V_Any,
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
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniformReducerAdapter_7556_ReduceProjectionContinuation {
    pub this__: *mut AssemblerOpInterface_4a7d,
}

impl UniformReducerAdapter_7556_ReduceProjectionContinuation {
    #[inline]
    pub unsafe fn Reduce_V_Any_u16_RegisterRepresentation(
        self,
        args: V_Any,
        args_2: u16,
        args_3: RegisterRepresentation,
    ) -> OpIndex {
        GraphEmitter_b11c::ReduceProjection_V_Any_u16_RegisterRepresentation(
            self.this__ as *mut GraphEmitter_b11c,
            args,
            args_2,
            args_3,
        )
    }

    #[inline]
    pub unsafe fn new(_this: *mut AssemblerOpInterface_4a7d) -> Self { Self { this__: _this } }
}

impl UniformReducerAdapter_7556 {
    #[inline]
    pub unsafe fn ReduceRttCanon_V_FixedArray_ModuleTypeIndex(
        this: *mut Self,
        args: V_FixedArray,
        args_2: ModuleTypeIndex,
    ) -> OpIndex {
        EmitProjectionReducer_5904::ReduceOperation_18_7bf7(this as *mut EmitProjectionReducer_5904, args, args_2)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniformReducerAdapter_7556_ReduceRttCanonContinuation {
    pub this__: *mut AssemblerOpInterface_4a7d,
}

impl UniformReducerAdapter_7556_ReduceRttCanonContinuation {
    #[inline]
    pub unsafe fn Reduce_V_FixedArray_ModuleTypeIndex(self, args: V_FixedArray, args_2: ModuleTypeIndex) -> OpIndex {
        GraphEmitter_b11c::ReduceRttCanon_V_FixedArray_ModuleTypeIndex(
            self.this__ as *mut GraphEmitter_b11c,
            args,
            args_2,
        )
    }

    #[inline]
    pub unsafe fn new(_this: *mut AssemblerOpInterface_4a7d) -> Self { Self { this__: _this } }
}

impl UniformReducerAdapter_7556 {
    #[inline]
    pub unsafe fn ReduceShift_V_Word_V_Word32_de17(
        this: *mut Self,
        args: V_Word,
        args_2: V_Word32,
        args_3: ShiftOp_Kind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        EmitProjectionReducer_5904::ReduceOperation_74_8334(
            this as *mut EmitProjectionReducer_5904,
            args,
            args_2,
            args_3,
            args_4,
        )
    }

    #[inline]
    pub unsafe fn ReduceShift_V_Word32_f5a7(
        this: *mut Self,
        args: V_Word32,
        args_2: V_Word32,
        args_3: ShiftOp_Kind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        EmitProjectionReducer_5904::ReduceOperation_74_f4ba(
            this as *mut EmitProjectionReducer_5904,
            args,
            args_2,
            args_3,
            args_4,
        )
    }

    #[inline]
    pub unsafe fn ReduceShift_V_Word64_0400(
        this: *mut Self,
        args: V_Word64,
        args_2: V_Word32,
        args_3: ShiftOp_Kind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        EmitProjectionReducer_5904::ReduceOperation_74_1ef4(
            this as *mut EmitProjectionReducer_5904,
            args,
            args_2,
            args_3,
            args_4,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniformReducerAdapter_7556_ReduceShiftContinuation {
    pub this__: *mut AssemblerOpInterface_4a7d,
}

impl UniformReducerAdapter_7556_ReduceShiftContinuation {
    #[inline]
    pub unsafe fn Reduce_V_Word_V_Word32_34c9(
        self,
        args: V_Word,
        args_2: V_Word32,
        args_3: ShiftOp_Kind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        GraphEmitter_b11c::ReduceShift_V_Word_V_Word32_d015(
            self.this__ as *mut GraphEmitter_b11c,
            args,
            args_2,
            args_3,
            args_4,
        )
    }

    #[inline]
    pub unsafe fn Reduce_V_Word32_76e1(
        self,
        args: V_Word32,
        args_2: V_Word32,
        args_3: ShiftOp_Kind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        GraphEmitter_b11c::ReduceShift_V_Word32_2644(
            self.this__ as *mut GraphEmitter_b11c,
            args,
            args_2,
            args_3,
            args_4,
        )
    }

    #[inline]
    pub unsafe fn Reduce_V_Word64_f1f2(
        self,
        args: V_Word64,
        args_2: V_Word32,
        args_3: ShiftOp_Kind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        GraphEmitter_b11c::ReduceShift_V_Word64_edf4(
            self.this__ as *mut GraphEmitter_b11c,
            args,
            args_2,
            args_3,
            args_4,
        )
    }

    #[inline]
    pub unsafe fn new(_this: *mut AssemblerOpInterface_4a7d) -> Self { Self { this__: _this } }
}

impl UniformReducerAdapter_7556 {
    #[inline]
    pub unsafe fn ReduceStore_OpIndex_496a(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: OpIndex,
        args_4: LoadOp_Kind,
        args_5: MemoryRepresentation,
        args_6: WriteBarrierKind,
        args_7: optional_AtomicMemoryOrder,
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
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniformReducerAdapter_7556_ReduceStoreContinuation {
    pub this__: *mut AssemblerOpInterface_4a7d,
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
        args_7: optional_AtomicMemoryOrder,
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
    pub unsafe fn new(_this: *mut AssemblerOpInterface_4a7d) -> Self { Self { this__: _this } }
}

impl UniformReducerAdapter_7556 {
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
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniformReducerAdapter_7556_ReduceTaggedBitcastContinuation {
    pub this__: *mut AssemblerOpInterface_4a7d,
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
    pub unsafe fn new(_this: *mut AssemblerOpInterface_4a7d) -> Self { Self { this__: _this } }
}

impl UniformReducerAdapter_7556 {
    #[inline]
    pub unsafe fn ReduceTailCall_V_CallTarget_9069(
        this: *mut Self,
        args: V_CallTarget,
        args_2: Vector_const_OpIndex,
        args_3: *const TSCallDescriptor,
    ) -> OpIndex {
        EmitProjectionReducer_5904::ReduceOperation_2_583a(
            this as *mut EmitProjectionReducer_5904,
            args,
            args_2,
            args_3,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniformReducerAdapter_7556_ReduceTailCallContinuation {
    pub this__: *mut AssemblerOpInterface_4a7d,
}

impl UniformReducerAdapter_7556_ReduceTailCallContinuation {
    #[inline]
    pub unsafe fn Reduce_V_CallTarget_8dbf(
        self,
        args: V_CallTarget,
        args_2: Vector_const_OpIndex,
        args_3: *const TSCallDescriptor,
    ) -> OpIndex {
        GraphEmitter_b11c::ReduceTailCall_V_CallTarget_7bfe(self.this__ as *mut GraphEmitter_b11c, args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn new(_this: *mut AssemblerOpInterface_4a7d) -> Self { Self { this__: _this } }
}

impl UniformReducerAdapter_7556 {
    #[inline]
    pub unsafe fn ReduceUnreachable(this: *mut Self) -> OpIndex {
        EmitProjectionReducer_5904::ReduceOperation_3_ReduceUnreachableContinuation(
            this as *mut EmitProjectionReducer_5904,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniformReducerAdapter_7556_ReduceUnreachableContinuation {
    pub this__: *mut AssemblerOpInterface_4a7d,
}

impl UniformReducerAdapter_7556_ReduceUnreachableContinuation {
    #[inline]
    pub unsafe fn Reduce(self) -> OpIndex {
        GraphEmitter_b11c::ReduceUnreachable(self.this__ as *mut GraphEmitter_b11c)
    }

    #[inline]
    pub unsafe fn new(_this: *mut AssemblerOpInterface_4a7d) -> Self { Self { this__: _this } }
}

impl UniformReducerAdapter_7556 {
    #[inline]
    pub unsafe fn ReduceWordBinop_V_Word32_c84a(
        this: *mut Self,
        args: V_Word32,
        args_2: V_Word32,
        args_3: WordBinopOp_Kind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        EmitProjectionReducer_5904::ReduceOperation_64_77bf(
            this as *mut EmitProjectionReducer_5904,
            args,
            args_2,
            args_3,
            args_4,
        )
    }

    #[inline]
    pub unsafe fn ReduceWordBinop_V_Word64_b15e(
        this: *mut Self,
        args: V_Word64,
        args_2: V_Word64,
        args_3: WordBinopOp_Kind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        EmitProjectionReducer_5904::ReduceOperation_64_f406(
            this as *mut EmitProjectionReducer_5904,
            args,
            args_2,
            args_3,
            args_4,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniformReducerAdapter_7556_ReduceWordBinopContinuation {
    pub this__: *mut AssemblerOpInterface_4a7d,
}

impl UniformReducerAdapter_7556_ReduceWordBinopContinuation {
    #[inline]
    pub unsafe fn Reduce_V_Word32_d345(
        self,
        args: V_Word32,
        args_2: V_Word32,
        args_3: WordBinopOp_Kind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        GraphEmitter_b11c::ReduceWordBinop_V_Word32_5293(
            self.this__ as *mut GraphEmitter_b11c,
            args,
            args_2,
            args_3,
            args_4,
        )
    }

    #[inline]
    pub unsafe fn Reduce_V_Word64_bde2(
        self,
        args: V_Word64,
        args_2: V_Word64,
        args_3: WordBinopOp_Kind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        GraphEmitter_b11c::ReduceWordBinop_V_Word64_c34f(
            self.this__ as *mut GraphEmitter_b11c,
            args,
            args_2,
            args_3,
            args_4,
        )
    }

    #[inline]
    pub unsafe fn new(_this: *mut AssemblerOpInterface_4a7d) -> Self { Self { this__: _this } }
}
