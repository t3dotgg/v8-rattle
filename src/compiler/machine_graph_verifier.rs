// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/machine-graph-verifier.cc, src/compiler/machine-graph-verifier.h

use crate::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::lib::sstream::{ostringstream, stringstream};
use crate::lib::string::string;
use crate::src::base::logging::{CmpEQImpl_i32_i32, V8_Fatal};
use crate::src::codegen::machine_type::{
    ElementSizeLog2Of, IsAnyCompressed, IsAnyTagged, MachineRepresentation, MachineType, machine_representation,
    op_shl_MachineRepresentation,
};
use crate::src::compiler::common_operator::{CallDescriptorOf, ParameterIndexOf, PhiRepresentationOf};
use crate::src::compiler::linkage::{CallDescriptor, Linkage};
use crate::src::compiler::machine_operator::{
    AtomicLoadParametersOf, AtomicOpType, AtomicStoreParametersOf, LoadRepresentationOf, StorePairRepresentationOf,
    StoreRepresentationOf, UnalignedStoreRepresentationOf,
};
use crate::src::compiler::node::Node;
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcode;
use crate::src::compiler::operator::{Operator, op_shl};
use crate::src::compiler::schedule::{BasicBlock, Schedule};
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::copies::base::logging::{CmpEQImpl_44dc, CmpGEImpl_i32_i32};
use crate::src::copies::lib::__ostream::basic_ostream::endl_i8_char_traits_i8;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{ZoneVector_MachineRepresentation, internal_ZoneVector_BasicBlock_ptr_6b328};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationInferrer {
    pub schedule_: *const Schedule,
    pub linkage_: *const Linkage,
    pub representation_vector_: ZoneVector_MachineRepresentation,
    pub current_block_: *mut BasicBlock,
}

impl MachineRepresentationInferrer {
    #[inline]
    pub unsafe fn new(
        schedule: *const Schedule,
        graph: *const TFGraph,
        linkage: *mut Linkage,
        zone: *mut Zone,
    ) -> Self {
        let mut this = Self {
            schedule_: schedule,
            linkage_: linkage,
            representation_vector_: ZoneVector_MachineRepresentation::new_usize(
                TFGraph::NodeCount(graph),
                machine_representation::kNone,
                zone,
            ),
            current_block_: std::ptr::null_mut::<BasicBlock>(),
        };
        Self::Run(&raw mut this);
        this
    }

    #[inline]
    pub unsafe fn call_descriptor(this: *const Self) -> *mut CallDescriptor {
        Linkage::GetIncomingDescriptor((*this).linkage_)
    }

    #[inline]
    pub unsafe fn GetRepresentation(this: *const Self, node: *const Node) -> MachineRepresentation {
        *ZoneVector_MachineRepresentation::at_const(&raw const (*this).representation_vector_, Node::id(node) as usize)
    }

    #[inline]
    pub unsafe fn PromoteRepresentation(this: *mut Self, rep: MachineRepresentation) -> MachineRepresentation {
        match rep {
            machine_representation::kWord8 | machine_representation::kWord16 | machine_representation::kWord32 => {
                return machine_representation::kWord32;
            }
            machine_representation::kSandboxedPointer => {
                // A sandboxed pointer is a Word64 that uses an encoded representation
                // when stored on the heap.
                return machine_representation::kWord64;
            }
            _ => {}
        }
        rep
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        let blocks = Schedule::all_blocks((*this).schedule_);
        let range_1: *const internal_ZoneVector_BasicBlock_ptr_6b328 = blocks;
        for block in rt::values(
            internal_ZoneVector_BasicBlock_ptr_6b328::begin_const(range_1),
            internal_ZoneVector_BasicBlock_ptr_6b328::end_const(range_1),
        ) {
            (*this).current_block_ = block;
            let mut i: usize = 0;
            while i <= BasicBlock::NodeCount(block) {
                let node = if i < BasicBlock::NodeCount(block) {
                    BasicBlock::NodeAt(block, i)
                } else {
                    BasicBlock::control_input(block)
                } as *const Node;
                if node.is_null() {
                    break;
                }
                match Node::opcode(node) {
                    IrOpcode::kParameter => {
                        *ZoneVector_MachineRepresentation::op_index(
                            &raw mut (*this).representation_vector_,
                            Node::id(node) as usize,
                        ) = Linkage::GetParameterType((*this).linkage_, ParameterIndexOf(Node::op(node)))
                            .representation();
                    }
                    IrOpcode::kReturn => {
                        *ZoneVector_MachineRepresentation::op_index(
                            &raw mut (*this).representation_vector_,
                            Node::id(node) as usize,
                        ) = Self::PromoteRepresentation(
                            this,
                            Linkage::GetReturnType((*this).linkage_, 0).representation(),
                        );
                    }
                    IrOpcode::kProjection => {
                        *ZoneVector_MachineRepresentation::op_index(
                            &raw mut (*this).representation_vector_,
                            Node::id(node) as usize,
                        ) = NodeProperties::GetProjectionType(node);
                    }
                    IrOpcode::kTypedStateValues => {
                        *ZoneVector_MachineRepresentation::op_index(
                            &raw mut (*this).representation_vector_,
                            Node::id(node) as usize,
                        ) = machine_representation::kNone;
                    }
                    IrOpcode::kWord32AtomicLoad | IrOpcode::kWord64AtomicLoad => {
                        *ZoneVector_MachineRepresentation::op_index(
                            &raw mut (*this).representation_vector_,
                            Node::id(node) as usize,
                        ) = Self::PromoteRepresentation(
                            this,
                            AtomicLoadParametersOf(Node::op(node)).representation().representation(),
                        );
                    }
                    IrOpcode::kLoad
                    | IrOpcode::kLoadImmutable
                    | IrOpcode::kTrappingLoad
                    | IrOpcode::kLoadTrapOnNull => {
                        *ZoneVector_MachineRepresentation::op_index(
                            &raw mut (*this).representation_vector_,
                            Node::id(node) as usize,
                        ) = Self::PromoteRepresentation(this, LoadRepresentationOf(Node::op(node)).representation());
                    }
                    IrOpcode::kLoadFramePointer
                    | IrOpcode::kLoadParentFramePointer
                    | IrOpcode::kStackSlot
                    | IrOpcode::kLoadRootRegister
                    | IrOpcode::kLoadStackPointer => {
                        *ZoneVector_MachineRepresentation::op_index(
                            &raw mut (*this).representation_vector_,
                            Node::id(node) as usize,
                        ) = MachineType::PointerRepresentation();
                    }
                    IrOpcode::kUnalignedLoad => {
                        *ZoneVector_MachineRepresentation::op_index(
                            &raw mut (*this).representation_vector_,
                            Node::id(node) as usize,
                        ) = Self::PromoteRepresentation(this, LoadRepresentationOf(Node::op(node)).representation());
                    }
                    IrOpcode::kPhi => {
                        *ZoneVector_MachineRepresentation::op_index(
                            &raw mut (*this).representation_vector_,
                            Node::id(node) as usize,
                        ) = PhiRepresentationOf(Node::op(node));
                    }
                    IrOpcode::kCall => {
                        let call_descriptor = CallDescriptorOf(Node::op(node));
                        if CallDescriptor::ReturnCount(call_descriptor) > 0 {
                            *ZoneVector_MachineRepresentation::op_index(
                                &raw mut (*this).representation_vector_,
                                Node::id(node) as usize,
                            ) = CallDescriptor::GetReturnType(call_descriptor, 0).representation();
                        } else {
                            *ZoneVector_MachineRepresentation::op_index(
                                &raw mut (*this).representation_vector_,
                                Node::id(node) as usize,
                            ) = machine_representation::kTagged;
                        }
                    }
                    IrOpcode::kWord32AtomicStore | IrOpcode::kWord64AtomicStore => {
                        *ZoneVector_MachineRepresentation::op_index(
                            &raw mut (*this).representation_vector_,
                            Node::id(node) as usize,
                        ) = Self::PromoteRepresentation(
                            this,
                            (*AtomicStoreParametersOf(Node::op(node))).representation(),
                        );
                    }
                    IrOpcode::kWord32AtomicPairLoad
                    | IrOpcode::kWord32AtomicPairStore
                    | IrOpcode::kWord32AtomicPairAdd
                    | IrOpcode::kWord32AtomicPairSub
                    | IrOpcode::kWord32AtomicPairAnd
                    | IrOpcode::kWord32AtomicPairOr
                    | IrOpcode::kWord32AtomicPairXor
                    | IrOpcode::kWord32AtomicPairExchange
                    | IrOpcode::kWord32AtomicPairCompareExchange => {
                        *ZoneVector_MachineRepresentation::op_index(
                            &raw mut (*this).representation_vector_,
                            Node::id(node) as usize,
                        ) = machine_representation::kWord32;
                    }
                    IrOpcode::kWord32AtomicExchange
                    | IrOpcode::kWord32AtomicCompareExchange
                    | IrOpcode::kWord32AtomicAdd
                    | IrOpcode::kWord32AtomicSub
                    | IrOpcode::kWord32AtomicAnd
                    | IrOpcode::kWord32AtomicOr
                    | IrOpcode::kWord32AtomicXor
                    | IrOpcode::kWord64AtomicExchange
                    | IrOpcode::kWord64AtomicCompareExchange
                    | IrOpcode::kWord64AtomicAdd
                    | IrOpcode::kWord64AtomicSub
                    | IrOpcode::kWord64AtomicAnd
                    | IrOpcode::kWord64AtomicOr
                    | IrOpcode::kWord64AtomicXor => {
                        *ZoneVector_MachineRepresentation::op_index(
                            &raw mut (*this).representation_vector_,
                            Node::id(node) as usize,
                        ) = Self::PromoteRepresentation(this, AtomicOpType(Node::op(node)).representation());
                    }
                    IrOpcode::kStore
                    | IrOpcode::kTrappingStore
                    | IrOpcode::kStoreTrapOnNull
                    | IrOpcode::kStoreTrustedPointer => {
                        *ZoneVector_MachineRepresentation::op_index(
                            &raw mut (*this).representation_vector_,
                            Node::id(node) as usize,
                        ) = Self::PromoteRepresentation(
                            this,
                            (*StoreRepresentationOf(Node::op(node))).representation(),
                        );
                    }
                    IrOpcode::kUnalignedStore => {
                        *ZoneVector_MachineRepresentation::op_index(
                            &raw mut (*this).representation_vector_,
                            Node::id(node) as usize,
                        ) = Self::PromoteRepresentation(this, *UnalignedStoreRepresentationOf(Node::op(node)));
                    }
                    IrOpcode::kHeapConstant => {
                        *ZoneVector_MachineRepresentation::op_index(
                            &raw mut (*this).representation_vector_,
                            Node::id(node) as usize,
                        ) = machine_representation::kTaggedPointer;
                    }
                    IrOpcode::kNumberConstant
                    | IrOpcode::kChangeBitToTagged
                    | IrOpcode::kIfException
                    | IrOpcode::kOsrValue
                    | IrOpcode::kChangeInt32ToTagged
                    | IrOpcode::kChangeUint32ToTagged
                    | IrOpcode::kBitcastWordToTagged
                    | IrOpcode::kTaggedIndexConstant => {
                        *ZoneVector_MachineRepresentation::op_index(
                            &raw mut (*this).representation_vector_,
                            Node::id(node) as usize,
                        ) = machine_representation::kTagged;
                    }
                    IrOpcode::kCompressedHeapConstant => {
                        *ZoneVector_MachineRepresentation::op_index(
                            &raw mut (*this).representation_vector_,
                            Node::id(node) as usize,
                        ) = machine_representation::kCompressedPointer;
                    }
                    IrOpcode::kExternalConstant => {
                        *ZoneVector_MachineRepresentation::op_index(
                            &raw mut (*this).representation_vector_,
                            Node::id(node) as usize,
                        ) = MachineType::PointerRepresentation();
                    }
                    IrOpcode::kBitcastTaggedToWord | IrOpcode::kBitcastTaggedToWordForTagAndSmiBits => {
                        *ZoneVector_MachineRepresentation::op_index(
                            &raw mut (*this).representation_vector_,
                            Node::id(node) as usize,
                        ) = MachineType::PointerRepresentation();
                    }
                    IrOpcode::kBitcastWordToTaggedSigned => {
                        *ZoneVector_MachineRepresentation::op_index(
                            &raw mut (*this).representation_vector_,
                            Node::id(node) as usize,
                        ) = machine_representation::kTaggedSigned;
                    }
                    IrOpcode::kWord32Equal
                    | IrOpcode::kInt32LessThan
                    | IrOpcode::kInt32LessThanOrEqual
                    | IrOpcode::kUint32LessThan
                    | IrOpcode::kUint32LessThanOrEqual
                    | IrOpcode::kWord64Equal
                    | IrOpcode::kInt64LessThan
                    | IrOpcode::kInt64LessThanOrEqual
                    | IrOpcode::kUint64LessThan
                    | IrOpcode::kUint64LessThanOrEqual
                    | IrOpcode::kFloat32Equal
                    | IrOpcode::kFloat32LessThan
                    | IrOpcode::kFloat32LessThanOrEqual
                    | IrOpcode::kFloat64Equal
                    | IrOpcode::kFloat64LessThan
                    | IrOpcode::kFloat64LessThanOrEqual
                    | IrOpcode::kChangeTaggedToBit
                    | IrOpcode::kStackPointerGreaterThan => {
                        *ZoneVector_MachineRepresentation::op_index(
                            &raw mut (*this).representation_vector_,
                            Node::id(node) as usize,
                        ) = machine_representation::kBit;
                    }
                    IrOpcode::kTruncateInt64ToInt32
                    | IrOpcode::kTruncateFloat32ToInt32
                    | IrOpcode::kTruncateFloat32ToUint32
                    | IrOpcode::kBitcastFloat32ToInt32
                    | IrOpcode::kI32x4ExtractLane
                    | IrOpcode::kI16x8ExtractLaneU
                    | IrOpcode::kI16x8ExtractLaneS
                    | IrOpcode::kI8x16ExtractLaneU
                    | IrOpcode::kI8x16ExtractLaneS
                    | IrOpcode::kI8x16BitMask
                    | IrOpcode::kInt32Constant
                    | IrOpcode::kRelocatableInt32Constant
                    | IrOpcode::kTruncateFloat64ToWord32
                    | IrOpcode::kTruncateFloat64ToUint32
                    | IrOpcode::kChangeFloat64ToInt32
                    | IrOpcode::kChangeFloat64ToUint32
                    | IrOpcode::kRoundFloat64ToInt32
                    | IrOpcode::kFloat64ExtractLowWord32
                    | IrOpcode::kFloat64ExtractHighWord32
                    | IrOpcode::kWord32Popcnt
                    | IrOpcode::kWord32Clz
                    | IrOpcode::kWord32Ctz
                    | IrOpcode::kInt32AbsWithOverflow
                    | IrOpcode::kWord32ReverseBits
                    | IrOpcode::kWord32ReverseBytes
                    | IrOpcode::kWord32And
                    | IrOpcode::kWord32Or
                    | IrOpcode::kWord32Xor
                    | IrOpcode::kWord32Shl
                    | IrOpcode::kWord32Shr
                    | IrOpcode::kWord32Sar
                    | IrOpcode::kWord32Rol
                    | IrOpcode::kWord32Ror
                    | IrOpcode::kInt32Add
                    | IrOpcode::kInt32AddWithOverflow
                    | IrOpcode::kInt32Sub
                    | IrOpcode::kInt32SubWithOverflow
                    | IrOpcode::kInt32Mul
                    | IrOpcode::kInt32MulWithOverflow
                    | IrOpcode::kInt32MulHigh
                    | IrOpcode::kInt32Div
                    | IrOpcode::kInt32Mod
                    | IrOpcode::kUint32Div
                    | IrOpcode::kUint32Mod
                    | IrOpcode::kUint32MulHigh => {
                        *ZoneVector_MachineRepresentation::op_index(
                            &raw mut (*this).representation_vector_,
                            Node::id(node) as usize,
                        ) = machine_representation::kWord32;
                    }
                    IrOpcode::kChangeInt32ToInt64
                    | IrOpcode::kChangeUint32ToUint64
                    | IrOpcode::kInt64Constant
                    | IrOpcode::kRelocatableInt64Constant
                    | IrOpcode::kBitcastFloat64ToInt64
                    | IrOpcode::kChangeFloat64ToInt64
                    | IrOpcode::kChangeFloat64ToUint64
                    | IrOpcode::kTruncateFloat64ToInt64
                    | IrOpcode::kWord64Popcnt
                    | IrOpcode::kWord64Ctz
                    | IrOpcode::kWord64Clz
                    | IrOpcode::kWord64And
                    | IrOpcode::kWord64Or
                    | IrOpcode::kWord64Xor
                    | IrOpcode::kWord64Shl
                    | IrOpcode::kWord64Shr
                    | IrOpcode::kWord64Sar
                    | IrOpcode::kWord64Rol
                    | IrOpcode::kWord64Ror
                    | IrOpcode::kWord64RolLowerable
                    | IrOpcode::kWord64RorLowerable
                    | IrOpcode::kInt64Add
                    | IrOpcode::kInt64AddWithOverflow
                    | IrOpcode::kInt64Sub
                    | IrOpcode::kInt64SubWithOverflow
                    | IrOpcode::kInt64Mul
                    | IrOpcode::kInt64MulHigh
                    | IrOpcode::kInt64MulWithOverflow
                    | IrOpcode::kInt64Div
                    | IrOpcode::kInt64Mod
                    | IrOpcode::kUint64Div
                    | IrOpcode::kUint64Mod
                    | IrOpcode::kUint64MulHigh => {
                        *ZoneVector_MachineRepresentation::op_index(
                            &raw mut (*this).representation_vector_,
                            Node::id(node) as usize,
                        ) = machine_representation::kWord64;
                    }
                    IrOpcode::kRoundInt32ToFloat32
                    | IrOpcode::kRoundUint32ToFloat32
                    | IrOpcode::kRoundInt64ToFloat32
                    | IrOpcode::kRoundUint64ToFloat32
                    | IrOpcode::kBitcastInt32ToFloat32
                    | IrOpcode::kFloat32Constant
                    | IrOpcode::kTruncateFloat64ToFloat32
                    | IrOpcode::kFloat32Add
                    | IrOpcode::kFloat32Sub
                    | IrOpcode::kFloat32Mul
                    | IrOpcode::kFloat32Div
                    | IrOpcode::kFloat32Max
                    | IrOpcode::kFloat32Min
                    | IrOpcode::kFloat32Abs
                    | IrOpcode::kFloat32Neg
                    | IrOpcode::kFloat32RoundDown
                    | IrOpcode::kFloat32RoundTiesEven
                    | IrOpcode::kFloat32RoundTruncate
                    | IrOpcode::kFloat32RoundUp
                    | IrOpcode::kFloat32Sqrt => {
                        *ZoneVector_MachineRepresentation::op_index(
                            &raw mut (*this).representation_vector_,
                            Node::id(node) as usize,
                        ) = machine_representation::kFloat32;
                    }
                    IrOpcode::kRoundInt64ToFloat64
                    | IrOpcode::kRoundUint64ToFloat64
                    | IrOpcode::kBitcastInt64ToFloat64
                    | IrOpcode::kChangeFloat32ToFloat64
                    | IrOpcode::kChangeInt32ToFloat64
                    | IrOpcode::kChangeUint32ToFloat64
                    | IrOpcode::kFloat64InsertLowWord32
                    | IrOpcode::kFloat64InsertHighWord32
                    | IrOpcode::kFloat64Constant
                    | IrOpcode::kFloat64SilenceNaN
                    | IrOpcode::kFloat64Atan2
                    | IrOpcode::kFloat64Max
                    | IrOpcode::kFloat64Min
                    | IrOpcode::kFloat64Add
                    | IrOpcode::kFloat64Sub
                    | IrOpcode::kFloat64Mul
                    | IrOpcode::kFloat64Div
                    | IrOpcode::kFloat64Mod
                    | IrOpcode::kFloat64Pow
                    | IrOpcode::kFloat64Abs
                    | IrOpcode::kFloat64Acos
                    | IrOpcode::kFloat64Acosh
                    | IrOpcode::kFloat64Asin
                    | IrOpcode::kFloat64Asinh
                    | IrOpcode::kFloat64Atan
                    | IrOpcode::kFloat64Atanh
                    | IrOpcode::kFloat64Cbrt
                    | IrOpcode::kFloat64Cos
                    | IrOpcode::kFloat64Cosh
                    | IrOpcode::kFloat64Exp
                    | IrOpcode::kFloat64Expm1
                    | IrOpcode::kFloat64Log
                    | IrOpcode::kFloat64Log1p
                    | IrOpcode::kFloat64Log10
                    | IrOpcode::kFloat64Log2
                    | IrOpcode::kFloat64Neg
                    | IrOpcode::kFloat64RoundDown
                    | IrOpcode::kFloat64RoundTiesAway
                    | IrOpcode::kFloat64RoundTiesEven
                    | IrOpcode::kFloat64RoundTruncate
                    | IrOpcode::kFloat64RoundUp
                    | IrOpcode::kFloat64Sin
                    | IrOpcode::kFloat64Sinh
                    | IrOpcode::kFloat64Sqrt
                    | IrOpcode::kFloat64Tan
                    | IrOpcode::kFloat64Tanh => {
                        *ZoneVector_MachineRepresentation::op_index(
                            &raw mut (*this).representation_vector_,
                            Node::id(node) as usize,
                        ) = machine_representation::kFloat64;
                    }
                    IrOpcode::kI32x4ReplaceLane
                    | IrOpcode::kI32x4Splat
                    | IrOpcode::kI8x16Splat
                    | IrOpcode::kI8x16Eq => {
                        *ZoneVector_MachineRepresentation::op_index(
                            &raw mut (*this).representation_vector_,
                            Node::id(node) as usize,
                        ) = machine_representation::kSimd128;
                    }
                    _ => {}
                }
                i = i.wrapping_add(1);
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationChecker {
    pub schedule_: *const Schedule,
    pub inferrer_: *const MachineRepresentationInferrer,
    pub is_stub_: bool,
    pub name_: *const i8,
    pub current_block_: *mut BasicBlock,
}

impl MachineRepresentationChecker {
    #[inline]
    pub unsafe fn new(
        schedule: *const Schedule,
        inferrer: *const MachineRepresentationInferrer,
        is_stub: bool,
        name: *const i8,
    ) -> Self {
        Self {
            schedule_: schedule,
            inferrer_: inferrer,
            is_stub_: is_stub,
            name_: name,
            current_block_: std::ptr::null_mut::<BasicBlock>(),
        }
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        let blocks = Schedule::all_blocks((*this).schedule_);
        let range_1: *const internal_ZoneVector_BasicBlock_ptr_6b328 = blocks;
        for block in rt::values(
            internal_ZoneVector_BasicBlock_ptr_6b328::begin_const(range_1),
            internal_ZoneVector_BasicBlock_ptr_6b328::end_const(range_1),
        ) {
            (*this).current_block_ = block;
            let mut i: usize = 0;
            while i <= BasicBlock::NodeCount(block) {
                let mut node = if i < BasicBlock::NodeCount(block) {
                    BasicBlock::NodeAt(block, i)
                } else {
                    BasicBlock::control_input(block)
                } as *const Node;
                if node.is_null() {
                    break;
                }
                let on_2 = Node::opcode(node);
                match on_2 {
                    IrOpcode::kCall | IrOpcode::kTailCall => {
                        Self::CheckCallInputs(this, node);
                    }
                    IrOpcode::kChangeBitToTagged => {
                        let _cmp = CmpEQImpl_44dc(
                            machine_representation::kBit,
                            MachineRepresentationInferrer::GetRepresentation((*this).inferrer_, Node::InputAt(node, 0)),
                        );
                        rt::check!(
                            _cmp,
                            V8_Fatal,
                            c"MachineRepresentation::kBit == inferrer_->GetRepresentation(node->InputAt(0))"
                        );
                    }
                    IrOpcode::kChangeTaggedToBit => {
                        let _cmp = CmpEQImpl_44dc(
                            machine_representation::kTagged,
                            MachineRepresentationInferrer::GetRepresentation((*this).inferrer_, Node::InputAt(node, 0)),
                        );
                        rt::check!(
                            _cmp,
                            V8_Fatal,
                            c"MachineRepresentation::kTagged == inferrer_->GetRepresentation(node->InputAt(0))"
                        );
                    }
                    IrOpcode::kRoundInt64ToFloat64
                    | IrOpcode::kRoundUint64ToFloat64
                    | IrOpcode::kRoundInt64ToFloat32
                    | IrOpcode::kRoundUint64ToFloat32
                    | IrOpcode::kTruncateInt64ToInt32
                    | IrOpcode::kBitcastInt64ToFloat64
                    | IrOpcode::kWord64Ctz
                    | IrOpcode::kWord64Clz
                    | IrOpcode::kWord64Popcnt => {
                        Self::CheckValueInputForInt64Op(this, node, 0);
                    }
                    IrOpcode::kBitcastWordToTagged | IrOpcode::kBitcastWordToTaggedSigned => {
                        Self::CheckValueInputRepresentationIs(this, node, 0, MachineType::PointerRepresentation());
                    }
                    IrOpcode::kBitcastTaggedToWord | IrOpcode::kBitcastTaggedToWordForTagAndSmiBits => {
                        Self::CheckValueInputIsCompressedOrTagged(this, node, 0);
                    }
                    IrOpcode::kTruncateFloat64ToWord32
                    | IrOpcode::kTruncateFloat64ToUint32
                    | IrOpcode::kTruncateFloat64ToFloat32
                    | IrOpcode::kChangeFloat64ToInt32
                    | IrOpcode::kChangeFloat64ToUint32
                    | IrOpcode::kRoundFloat64ToInt32
                    | IrOpcode::kFloat64ExtractLowWord32
                    | IrOpcode::kFloat64ExtractHighWord32
                    | IrOpcode::kBitcastFloat64ToInt64
                    | IrOpcode::kTryTruncateFloat64ToInt64
                    | IrOpcode::kTryTruncateFloat64ToInt32
                    | IrOpcode::kTryTruncateFloat64ToUint32 => {
                        Self::CheckValueInputForFloat64Op(this, node, 0);
                    }
                    IrOpcode::kWord64Equal => {
                        Self::CheckValueInputForInt64Op(this, node, 0);
                        Self::CheckValueInputForInt64Op(this, node, 1);
                    }
                    IrOpcode::kInt64LessThan
                    | IrOpcode::kInt64LessThanOrEqual
                    | IrOpcode::kUint64LessThan
                    | IrOpcode::kUint64LessThanOrEqual => {
                        Self::CheckValueInputForInt64Op(this, node, 0);
                        Self::CheckValueInputForInt64Op(this, node, 1);
                    }
                    IrOpcode::kI32x4ExtractLane
                    | IrOpcode::kI16x8ExtractLaneU
                    | IrOpcode::kI16x8ExtractLaneS
                    | IrOpcode::kI8x16BitMask
                    | IrOpcode::kI8x16ExtractLaneU
                    | IrOpcode::kI8x16ExtractLaneS => {
                        Self::CheckValueInputRepresentationIs(this, node, 0, machine_representation::kSimd128);
                    }
                    IrOpcode::kI32x4ReplaceLane => {
                        Self::CheckValueInputRepresentationIs(this, node, 0, machine_representation::kSimd128);
                        Self::CheckValueInputForInt32Op(this, node, 1);
                    }
                    IrOpcode::kI32x4Splat | IrOpcode::kI8x16Splat => {
                        Self::CheckValueInputForInt32Op(this, node, 0);
                    }
                    IrOpcode::kI8x16Eq => {
                        Self::CheckValueInputRepresentationIs(this, node, 0, machine_representation::kSimd128);
                        Self::CheckValueInputRepresentationIs(this, node, 1, machine_representation::kSimd128);
                    }
                    IrOpcode::kChangeInt32ToTagged
                    | IrOpcode::kChangeUint32ToTagged
                    | IrOpcode::kChangeInt32ToFloat64
                    | IrOpcode::kChangeUint32ToFloat64
                    | IrOpcode::kRoundInt32ToFloat32
                    | IrOpcode::kRoundUint32ToFloat32
                    | IrOpcode::kBitcastInt32ToFloat32
                    | IrOpcode::kChangeInt32ToInt64
                    | IrOpcode::kChangeUint32ToUint64
                    | IrOpcode::kWord32Popcnt
                    | IrOpcode::kWord32Clz
                    | IrOpcode::kWord32Ctz
                    | IrOpcode::kInt32AbsWithOverflow
                    | IrOpcode::kWord32ReverseBits
                    | IrOpcode::kWord32ReverseBytes => {
                        Self::CheckValueInputForInt32Op(this, node, 0);
                    }
                    IrOpcode::kWord32Equal | IrOpcode::kUint32LessThan | IrOpcode::kUint32LessThanOrEqual => {
                        if Self::Is32() {
                            Self::CheckValueInputIsTaggedOrPointer(this, node, 0);
                            Self::CheckValueInputIsTaggedOrPointer(this, node, 1);
                            if !(*this).is_stub_ {
                                Self::CheckValueInputRepresentationIs(
                                    this,
                                    node,
                                    1,
                                    MachineRepresentationInferrer::GetRepresentation(
                                        (*this).inferrer_,
                                        Node::InputAt(node, 0),
                                    ),
                                );
                            }
                        } else {
                            Self::CheckValueInputIsCompressedOrTaggedOrInt32(this, node, 0);
                            Self::CheckValueInputIsCompressedOrTaggedOrInt32(this, node, 1);
                        }
                    }
                    IrOpcode::kInt32LessThan
                    | IrOpcode::kInt32LessThanOrEqual
                    | IrOpcode::kWord32And
                    | IrOpcode::kWord32Or
                    | IrOpcode::kWord32Xor
                    | IrOpcode::kWord32Shl
                    | IrOpcode::kWord32Shr
                    | IrOpcode::kWord32Sar
                    | IrOpcode::kWord32Rol
                    | IrOpcode::kWord32Ror
                    | IrOpcode::kInt32Add
                    | IrOpcode::kInt32AddWithOverflow
                    | IrOpcode::kInt32Sub
                    | IrOpcode::kInt32SubWithOverflow
                    | IrOpcode::kInt32Mul
                    | IrOpcode::kInt32MulWithOverflow
                    | IrOpcode::kInt32MulHigh
                    | IrOpcode::kInt32Div
                    | IrOpcode::kInt32Mod
                    | IrOpcode::kUint32Div
                    | IrOpcode::kUint32Mod
                    | IrOpcode::kUint32MulHigh => {
                        Self::CheckValueInputForInt32Op(this, node, 0);
                        Self::CheckValueInputForInt32Op(this, node, 1);
                    }
                    IrOpcode::kWord64And
                    | IrOpcode::kWord64Or
                    | IrOpcode::kWord64Xor
                    | IrOpcode::kWord64Shl
                    | IrOpcode::kWord64Shr
                    | IrOpcode::kWord64Sar
                    | IrOpcode::kWord64Rol
                    | IrOpcode::kWord64Ror
                    | IrOpcode::kWord64RolLowerable
                    | IrOpcode::kWord64RorLowerable
                    | IrOpcode::kInt64Add
                    | IrOpcode::kInt64AddWithOverflow
                    | IrOpcode::kInt64Sub
                    | IrOpcode::kInt64SubWithOverflow
                    | IrOpcode::kInt64Mul
                    | IrOpcode::kInt64MulHigh
                    | IrOpcode::kInt64MulWithOverflow
                    | IrOpcode::kInt64Div
                    | IrOpcode::kInt64Mod
                    | IrOpcode::kUint64Div
                    | IrOpcode::kUint64Mod
                    | IrOpcode::kUint64MulHigh => {
                        Self::CheckValueInputForInt64Op(this, node, 0);
                        Self::CheckValueInputForInt64Op(this, node, 1);
                    }
                    IrOpcode::kFloat32Equal
                    | IrOpcode::kFloat32LessThan
                    | IrOpcode::kFloat32LessThanOrEqual
                    | IrOpcode::kFloat32Add
                    | IrOpcode::kFloat32Sub
                    | IrOpcode::kFloat32Mul
                    | IrOpcode::kFloat32Div
                    | IrOpcode::kFloat32Max
                    | IrOpcode::kFloat32Min => {
                        Self::CheckValueInputForFloat32Op(this, node, 0);
                        Self::CheckValueInputForFloat32Op(this, node, 1);
                    }
                    IrOpcode::kChangeFloat32ToFloat64
                    | IrOpcode::kTruncateFloat32ToInt32
                    | IrOpcode::kTruncateFloat32ToUint32
                    | IrOpcode::kBitcastFloat32ToInt32
                    | IrOpcode::kFloat32Abs
                    | IrOpcode::kFloat32Neg
                    | IrOpcode::kFloat32RoundDown
                    | IrOpcode::kFloat32RoundTiesEven
                    | IrOpcode::kFloat32RoundTruncate
                    | IrOpcode::kFloat32RoundUp
                    | IrOpcode::kFloat32Sqrt => {
                        Self::CheckValueInputForFloat32Op(this, node, 0);
                    }
                    IrOpcode::kFloat64Equal
                    | IrOpcode::kFloat64LessThan
                    | IrOpcode::kFloat64LessThanOrEqual
                    | IrOpcode::kFloat64Atan2
                    | IrOpcode::kFloat64Max
                    | IrOpcode::kFloat64Min
                    | IrOpcode::kFloat64Add
                    | IrOpcode::kFloat64Sub
                    | IrOpcode::kFloat64Mul
                    | IrOpcode::kFloat64Div
                    | IrOpcode::kFloat64Mod
                    | IrOpcode::kFloat64Pow => {
                        Self::CheckValueInputForFloat64Op(this, node, 0);
                        Self::CheckValueInputForFloat64Op(this, node, 1);
                    }
                    IrOpcode::kFloat64SilenceNaN
                    | IrOpcode::kChangeFloat64ToInt64
                    | IrOpcode::kChangeFloat64ToUint64
                    | IrOpcode::kTruncateFloat64ToInt64
                    | IrOpcode::kFloat64Abs
                    | IrOpcode::kFloat64Acos
                    | IrOpcode::kFloat64Acosh
                    | IrOpcode::kFloat64Asin
                    | IrOpcode::kFloat64Asinh
                    | IrOpcode::kFloat64Atan
                    | IrOpcode::kFloat64Atanh
                    | IrOpcode::kFloat64Cbrt
                    | IrOpcode::kFloat64Cos
                    | IrOpcode::kFloat64Cosh
                    | IrOpcode::kFloat64Exp
                    | IrOpcode::kFloat64Expm1
                    | IrOpcode::kFloat64Log
                    | IrOpcode::kFloat64Log1p
                    | IrOpcode::kFloat64Log10
                    | IrOpcode::kFloat64Log2
                    | IrOpcode::kFloat64Neg
                    | IrOpcode::kFloat64RoundDown
                    | IrOpcode::kFloat64RoundTiesAway
                    | IrOpcode::kFloat64RoundTiesEven
                    | IrOpcode::kFloat64RoundTruncate
                    | IrOpcode::kFloat64RoundUp
                    | IrOpcode::kFloat64Sin
                    | IrOpcode::kFloat64Sinh
                    | IrOpcode::kFloat64Sqrt
                    | IrOpcode::kFloat64Tan
                    | IrOpcode::kFloat64Tanh => {
                        Self::CheckValueInputForFloat64Op(this, node, 0);
                    }
                    IrOpcode::kFloat64InsertLowWord32 | IrOpcode::kFloat64InsertHighWord32 => {
                        Self::CheckValueInputForFloat64Op(this, node, 0);
                        Self::CheckValueInputForInt32Op(this, node, 1);
                    }
                    IrOpcode::kInt32PairAdd | IrOpcode::kInt32PairSub => {
                        let mut j: i32 = 0;
                        while j < Operator::ValueInputCount(Node::op(node)) {
                            Self::CheckValueInputForInt32Op(this, node, j);
                            j = j.wrapping_add(1);
                        }
                    }
                    IrOpcode::kParameter | IrOpcode::kProjection => {}
                    IrOpcode::kAbortCSADcheck => {
                        Self::CheckValueInputIsTagged(this, node, 0);
                    }
                    IrOpcode::kLoad
                    | IrOpcode::kUnalignedLoad
                    | IrOpcode::kLoadImmutable
                    | IrOpcode::kWord32AtomicLoad
                    | IrOpcode::kWord32AtomicPairLoad
                    | IrOpcode::kWord64AtomicLoad => {
                        Self::CheckValueInputIsTaggedOrPointer(this, node, 0);
                        Self::CheckValueInputRepresentationIs(this, node, 1, MachineType::PointerRepresentation());
                    }
                    IrOpcode::kWord32AtomicPairAdd
                    | IrOpcode::kWord32AtomicPairSub
                    | IrOpcode::kWord32AtomicPairAnd
                    | IrOpcode::kWord32AtomicPairOr
                    | IrOpcode::kWord32AtomicPairXor
                    | IrOpcode::kWord32AtomicPairStore
                    | IrOpcode::kWord32AtomicPairExchange
                    | IrOpcode::kStore
                    | IrOpcode::kStoreTrustedPointer
                    | IrOpcode::kUnalignedStore
                    | IrOpcode::kWord32AtomicStore
                    | IrOpcode::kWord32AtomicExchange
                    | IrOpcode::kWord32AtomicAdd
                    | IrOpcode::kWord32AtomicSub
                    | IrOpcode::kWord32AtomicAnd
                    | IrOpcode::kWord32AtomicOr
                    | IrOpcode::kWord32AtomicXor
                    | IrOpcode::kWord64AtomicStore
                    | IrOpcode::kWord64AtomicExchange
                    | IrOpcode::kWord64AtomicAdd
                    | IrOpcode::kWord64AtomicSub
                    | IrOpcode::kWord64AtomicAnd
                    | IrOpcode::kWord64AtomicOr
                    | IrOpcode::kWord64AtomicXor => {
                        if matches!(
                            on_2,
                            IrOpcode::kWord32AtomicPairAdd
                                | IrOpcode::kWord32AtomicPairSub
                                | IrOpcode::kWord32AtomicPairAnd
                                | IrOpcode::kWord32AtomicPairOr
                                | IrOpcode::kWord32AtomicPairXor
                                | IrOpcode::kWord32AtomicPairStore
                                | IrOpcode::kWord32AtomicPairExchange
                        ) {
                            Self::CheckValueInputRepresentationIs(this, node, 3, machine_representation::kWord32);
                        }
                        Self::CheckValueInputIsTaggedOrPointer(this, node, 0);
                        Self::CheckValueInputRepresentationIs(this, node, 1, MachineType::PointerRepresentation());
                        match MachineRepresentationInferrer::GetRepresentation((*this).inferrer_, node) {
                            machine_representation::kTagged
                            | machine_representation::kTaggedPointer
                            | machine_representation::kTaggedSigned
                            | machine_representation::kTrustedPointer => {
                                if (Node::opcode(node) as i32 == IrOpcode::kStore as i32
                                    && IsAnyTagged((*StoreRepresentationOf(Node::op(node))).representation()))
                                    || (Node::opcode(node) as i32 == IrOpcode::kWord32AtomicStore as i32
                                        && IsAnyTagged((*AtomicStoreParametersOf(Node::op(node))).representation()))
                                {
                                    Self::CheckValueInputIsCompressedOrTagged(this, node, 2);
                                } else {
                                    Self::CheckValueInputIsTagged(this, node, 2);
                                }
                            }
                            _ => {
                                Self::CheckValueInputRepresentationIs(
                                    this,
                                    node,
                                    2,
                                    MachineRepresentationInferrer::GetRepresentation((*this).inferrer_, node),
                                );
                            }
                        }
                    }
                    IrOpcode::kStorePair => {
                        Self::CheckValueInputIsTaggedOrPointer(this, node, 0);
                        Self::CheckValueInputRepresentationIs(this, node, 1, MachineType::PointerRepresentation());
                        let CheckInput = MachineRepresentationChecker_Run_Lambda { this_: this, node: &raw mut node };
                        let rep = *StorePairRepresentationOf(Node::op(node));
                        let _cmp = CmpGEImpl_i32_i32(ElementSizeLog2Of(rep.base.first.representation()), 2);
                        rt::check!(_cmp, V8_Fatal, c"ElementSizeLog2Of(rep.first.representation()) >= 2");
                        let _cmp = CmpEQImpl_i32_i32(
                            ElementSizeLog2Of(rep.base.first.representation()),
                            ElementSizeLog2Of(rep.base.second.representation()),
                        );
                        rt::check!(_cmp, V8_Fatal, c"ElementSizeLog2Of(rep.first.representation()) == ElementSizeLog2Of(rep.second.representation())");
                        MachineRepresentationChecker_Run_Lambda::call(
                            &raw const CheckInput,
                            rep.base.first.representation(),
                            2,
                        );
                        MachineRepresentationChecker_Run_Lambda::call(
                            &raw const CheckInput,
                            rep.base.second.representation(),
                            3,
                        );
                    }
                    IrOpcode::kWord32AtomicPairCompareExchange
                    | IrOpcode::kWord32AtomicCompareExchange
                    | IrOpcode::kWord64AtomicCompareExchange => {
                        if on_2 == IrOpcode::kWord32AtomicPairCompareExchange {
                            Self::CheckValueInputRepresentationIs(this, node, 4, machine_representation::kWord32);
                            Self::CheckValueInputRepresentationIs(this, node, 5, machine_representation::kWord32);
                        }
                        Self::CheckValueInputIsTaggedOrPointer(this, node, 0);
                        Self::CheckValueInputRepresentationIs(this, node, 1, MachineType::PointerRepresentation());
                        match MachineRepresentationInferrer::GetRepresentation((*this).inferrer_, node) {
                            machine_representation::kTagged
                            | machine_representation::kTaggedPointer
                            | machine_representation::kTaggedSigned => {
                                Self::CheckValueInputIsTagged(this, node, 2);
                                Self::CheckValueInputIsTagged(this, node, 3);
                            }
                            _ => {
                                Self::CheckValueInputRepresentationIs(
                                    this,
                                    node,
                                    2,
                                    MachineRepresentationInferrer::GetRepresentation((*this).inferrer_, node),
                                );
                                Self::CheckValueInputRepresentationIs(
                                    this,
                                    node,
                                    3,
                                    MachineRepresentationInferrer::GetRepresentation((*this).inferrer_, node),
                                );
                            }
                        }
                    }
                    IrOpcode::kPhi => match MachineRepresentationInferrer::GetRepresentation((*this).inferrer_, node) {
                        machine_representation::kTagged | machine_representation::kTaggedPointer => {
                            let mut j: i32 = 0;
                            while j < Operator::ValueInputCount(Node::op(node)) {
                                Self::CheckValueInputIsTagged(this, node, j);
                                j = j.wrapping_add(1);
                            }
                        }
                        machine_representation::kTaggedSigned => {
                            let mut j: i32 = 0;
                            while j < Operator::ValueInputCount(Node::op(node)) {
                                Self::CheckValueInputIsCompressedOrTagged(this, node, j);
                                j = j.wrapping_add(1);
                            }
                        }
                        machine_representation::kCompressed | machine_representation::kCompressedPointer => {
                            let mut j: i32 = 0;
                            while j < Operator::ValueInputCount(Node::op(node)) {
                                Self::CheckValueInputIsCompressedOrTagged(this, node, j);
                                j = j.wrapping_add(1);
                            }
                        }
                        machine_representation::kWord32 => {
                            let mut j: i32 = 0;
                            while j < Operator::ValueInputCount(Node::op(node)) {
                                Self::CheckValueInputForInt32Op(this, node, j);
                                j = j.wrapping_add(1);
                            }
                        }
                        _ => {
                            let mut j: i32 = 0;
                            while j < Operator::ValueInputCount(Node::op(node)) {
                                Self::CheckValueInputRepresentationIs(
                                    this,
                                    node,
                                    j,
                                    MachineRepresentationInferrer::GetRepresentation((*this).inferrer_, node),
                                );
                                j = j.wrapping_add(1);
                            }
                        }
                    },
                    IrOpcode::kBranch | IrOpcode::kSwitch => {
                        Self::CheckValueInputForInt32Op(this, node, 0);
                    }
                    IrOpcode::kReturn => {
                        // TODO(ishell): enable once the pop count parameter type becomes
                        // MachineType::PointerRepresentation(). Currently it's int32 or
                        // word-size.
                        // CheckValueInputRepresentationIs(
                        //     node, 0, MachineType::PointerRepresentation());  // Pop count
                        let return_count = CallDescriptor::ReturnCount(MachineRepresentationInferrer::call_descriptor(
                            (*this).inferrer_,
                        ));
                        for j in 0..return_count {
                            let type_ = CallDescriptor::GetReturnType(
                                MachineRepresentationInferrer::call_descriptor((*this).inferrer_),
                                j,
                            );
                            let input_index = j.wrapping_add(1) as i32;
                            match type_.representation() {
                                machine_representation::kTagged
                                | machine_representation::kTaggedPointer
                                | machine_representation::kTaggedSigned => {
                                    Self::CheckValueInputIsTagged(this, node, input_index);
                                }
                                machine_representation::kWord32 => {
                                    Self::CheckValueInputForInt32Op(this, node, input_index);
                                }
                                _ => {
                                    Self::CheckValueInputRepresentationIs(
                                        this,
                                        node,
                                        input_index,
                                        type_.representation(),
                                    );
                                }
                            }
                        }
                    }
                    IrOpcode::kSetStackPointer | IrOpcode::kStackPointerGreaterThan => {
                        Self::CheckValueInputRepresentationIs(this, node, 0, MachineType::PointerRepresentation());
                    }
                    IrOpcode::kThrow
                    | IrOpcode::kTypedStateValues
                    | IrOpcode::kFrameState
                    | IrOpcode::kMajorGCForCompilerTesting
                    | IrOpcode::kStaticAssert => {}
                    _ => {
                        if Operator::ValueInputCount(Node::op(node)) != 0 {
                            rt::large!(str_, stringstream);
                            stringstream::ctor(str_);
                            let _str = rt::guard(str_);
                            op_shl_char_traits_i8_i8_ptr(
                                op_shl(
                                    op_shl_char_traits_i8_i8_ptr(
                                        ostream::op_shl_u32(
                                            op_shl_char_traits_i8_i8_ptr(
                                                (str_ as *mut u8).add(16) as *mut ostream,
                                                c"Node #".as_ptr(),
                                            ),
                                            Node::id(node),
                                        ),
                                        c":".as_ptr(),
                                    ),
                                    Node::op(node),
                                ),
                                c" in the machine graph is not being checked.".as_ptr(),
                            );
                            Self::PrintDebugHelp(this, (str_ as *mut u8).add(16) as *mut ostream, node);
                            {
                                rt::temp!(t_1, string);
                                V8_Fatal(
                                    c"%s".as_ptr(),
                                    rt::va!(string::c_str({
                                        stringstream::str__const(t_1.p(), str_);
                                        t_1.live()
                                    })),
                                )
                            }
                        }
                    }
                }
                i = i.wrapping_add(1);
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationChecker_Run_Lambda {
    pub this_: *mut MachineRepresentationChecker,
    pub node: *mut *const Node,
}

impl MachineRepresentationChecker_Run_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, rep: MachineRepresentation, input: i32) {
        match rep {
            machine_representation::kTagged
            | machine_representation::kTaggedPointer
            | machine_representation::kTaggedSigned
            | machine_representation::kTrustedPointer => {
                MachineRepresentationChecker::CheckValueInputIsCompressedOrTagged((*this).this_, *(*this).node, input);
            }
            _ => {
                MachineRepresentationChecker::CheckValueInputRepresentationIs((*this).this_, *(*this).node, input, rep);
            }
        }
    }
}

impl MachineRepresentationChecker {
    #[inline]
    pub unsafe fn Is32() -> bool { MachineType::PointerRepresentation() == machine_representation::kWord32 }

    #[inline]
    pub unsafe fn Is64() -> bool { MachineType::PointerRepresentation() == machine_representation::kWord64 }

    #[inline]
    pub unsafe fn CheckValueInputRepresentationIs(
        this: *mut Self,
        node: *const Node,
        index: i32,
        representation: MachineRepresentation,
    ) {
        let input = Node::InputAt(node, index) as *const Node;
        let input_representation = MachineRepresentationInferrer::GetRepresentation((*this).inferrer_, input);
        if input_representation != representation {
            rt::large!(str_, stringstream);
            stringstream::ctor(str_);
            let _str = rt::guard(str_);
            op_shl_char_traits_i8_i8_ptr(
                op_shl_MachineRepresentation(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_MachineRepresentation(
                            op_shl_char_traits_i8_i8_ptr(
                                op_shl(
                                    op_shl_char_traits_i8_i8_ptr(
                                        ostream::op_shl_u32(
                                            op_shl_char_traits_i8_i8_ptr(
                                                op_shl(
                                                    op_shl_char_traits_i8_i8_ptr(
                                                        ostream::op_shl_u32(
                                                            op_shl_char_traits_i8_i8_ptr(
                                                                (str_ as *mut u8).add(16) as *mut ostream,
                                                                c"TypeError: node #".as_ptr(),
                                                            ),
                                                            Node::id(node),
                                                        ),
                                                        c":".as_ptr(),
                                                    ),
                                                    Node::op(node),
                                                ),
                                                c" uses node #".as_ptr(),
                                            ),
                                            Node::id(input),
                                        ),
                                        c":".as_ptr(),
                                    ),
                                    Node::op(input),
                                ),
                                c":".as_ptr(),
                            ),
                            input_representation,
                        ),
                        c" which doesn't have a ".as_ptr(),
                    ),
                    representation,
                ),
                c" representation.".as_ptr(),
            );
            Self::PrintDebugHelp(this, (str_ as *mut u8).add(16) as *mut ostream, node);
            {
                rt::temp!(t_1, string);
                V8_Fatal(
                    c"%s".as_ptr(),
                    rt::va!(string::c_str({
                        stringstream::str__const(t_1.p(), str_);
                        t_1.live()
                    })),
                )
            }
        }
    }

    #[inline]
    pub unsafe fn CheckValueInputIsTagged(this: *mut Self, node: *const Node, index: i32) {
        let input = Node::InputAt(node, index) as *const Node;
        match MachineRepresentationInferrer::GetRepresentation((*this).inferrer_, input) {
            machine_representation::kTagged
            | machine_representation::kTaggedPointer
            | machine_representation::kTaggedSigned => return,
            _ => {}
        }
        rt::large!(str_, ostringstream);
        ostringstream::ctor(str_);
        let _str = rt::guard(str_);
        op_shl_char_traits_i8_i8_ptr(
            op_shl(
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_u32(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl(
                                op_shl_char_traits_i8_i8_ptr(
                                    ostream::op_shl_u32(
                                        op_shl_char_traits_i8_i8_ptr(
                                            str_ as *mut ostream,
                                            c"TypeError: node #".as_ptr(),
                                        ),
                                        Node::id(node),
                                    ),
                                    c":".as_ptr(),
                                ),
                                Node::op(node),
                            ),
                            c" uses node #".as_ptr(),
                        ),
                        Node::id(input),
                    ),
                    c":".as_ptr(),
                ),
                Node::op(input),
            ),
            c" which doesn't have a tagged representation.".as_ptr(),
        );
        Self::PrintDebugHelp(this, str_ as *mut ostream, node);
        {
            rt::temp!(t_1, string);
            V8_Fatal(
                c"%s".as_ptr(),
                rt::va!(string::c_str({
                    ostringstream::str__const(t_1.p(), str_);
                    t_1.live()
                })),
            )
        }
    }

    #[inline]
    pub unsafe fn CheckValueInputIsCompressedOrTagged(this: *mut Self, node: *const Node, index: i32) {
        let input = Node::InputAt(node, index) as *const Node;
        match MachineRepresentationInferrer::GetRepresentation((*this).inferrer_, input) {
            machine_representation::kCompressed
            | machine_representation::kCompressedPointer
            | machine_representation::kTagged
            | machine_representation::kTaggedPointer
            | machine_representation::kTaggedSigned => return,
            _ => {}
        }
        rt::large!(str_, ostringstream);
        ostringstream::ctor(str_);
        let _str = rt::guard(str_);
        op_shl_char_traits_i8_i8_ptr(
            op_shl(
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_u32(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl(
                                op_shl_char_traits_i8_i8_ptr(
                                    ostream::op_shl_u32(
                                        op_shl_char_traits_i8_i8_ptr(
                                            str_ as *mut ostream,
                                            c"TypeError: node #".as_ptr(),
                                        ),
                                        Node::id(node),
                                    ),
                                    c":".as_ptr(),
                                ),
                                Node::op(node),
                            ),
                            c" uses node #".as_ptr(),
                        ),
                        Node::id(input),
                    ),
                    c":".as_ptr(),
                ),
                Node::op(input),
            ),
            c" which doesn't have a compressed or tagged representation.".as_ptr(),
        );
        Self::PrintDebugHelp(this, str_ as *mut ostream, node);
        {
            rt::temp!(t_1, string);
            V8_Fatal(
                c"%s".as_ptr(),
                rt::va!(string::c_str({
                    ostringstream::str__const(t_1.p(), str_);
                    t_1.live()
                })),
            )
        }
    }

    #[inline]
    pub unsafe fn CheckValueInputIsCompressedOrTaggedOrInt32(this: *mut Self, node: *const Node, index: i32) {
        let input = Node::InputAt(node, index) as *const Node;
        match MachineRepresentationInferrer::GetRepresentation((*this).inferrer_, input) {
            machine_representation::kCompressed | machine_representation::kCompressedPointer => return,
            machine_representation::kTagged
            | machine_representation::kTaggedPointer
            | machine_representation::kTaggedSigned => return,
            machine_representation::kBit
            | machine_representation::kWord8
            | machine_representation::kWord16
            | machine_representation::kWord32 => return,
            _ => {}
        }
        rt::large!(str_, ostringstream);
        ostringstream::ctor(str_);
        let _str = rt::guard(str_);
        op_shl_char_traits_i8_i8_ptr(
            op_shl(
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_u32(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl(
                                op_shl_char_traits_i8_i8_ptr(
                                    ostream::op_shl_u32(
                                        op_shl_char_traits_i8_i8_ptr(
                                            str_ as *mut ostream,
                                            c"TypeError: node #".as_ptr(),
                                        ),
                                        Node::id(node),
                                    ),
                                    c":".as_ptr(),
                                ),
                                Node::op(node),
                            ),
                            c" uses node #".as_ptr(),
                        ),
                        Node::id(input),
                    ),
                    c":".as_ptr(),
                ),
                Node::op(input),
            ),
            c" which doesn't have a compressed, tagged, or int32 representation.".as_ptr(),
        );
        Self::PrintDebugHelp(this, str_ as *mut ostream, node);
        {
            rt::temp!(t_1, string);
            V8_Fatal(
                c"%s".as_ptr(),
                rt::va!(string::c_str({
                    ostringstream::str__const(t_1.p(), str_);
                    t_1.live()
                })),
            )
        }
    }

    #[inline]
    pub unsafe fn CheckValueInputIsTaggedOrPointer(this: *mut Self, node: *const Node, index: i32) {
        let input = Node::InputAt(node, index) as *const Node;
        let rep = MachineRepresentationInferrer::GetRepresentation((*this).inferrer_, input);
        match rep {
            machine_representation::kTagged
            | machine_representation::kTaggedPointer
            | machine_representation::kTaggedSigned => return,
            machine_representation::kBit
            | machine_representation::kWord8
            | machine_representation::kWord16
            | machine_representation::kWord32 => {
                if Self::Is32() {
                    return;
                }
            }
            machine_representation::kWord64 => {
                if Self::Is64() {
                    return;
                }
            }
            _ => {}
        }
        match Node::opcode(node) {
            IrOpcode::kLoad
            | IrOpcode::kTrappingLoad
            | IrOpcode::kLoadTrapOnNull
            | IrOpcode::kUnalignedLoad
            | IrOpcode::kLoadImmutable => {
                if rep == machine_representation::kCompressed || rep == machine_representation::kCompressedPointer {
                    if index == 0 {
                        return;
                    }
                }
            }
            _ => {}
        }
        if MachineRepresentationInferrer::GetRepresentation((*this).inferrer_, input)
            != MachineType::PointerRepresentation()
        {
            rt::large!(str_, ostringstream);
            ostringstream::ctor(str_);
            let _str = rt::guard(str_);
            op_shl_char_traits_i8_i8_ptr(
                op_shl(
                    op_shl_char_traits_i8_i8_ptr(
                        ostream::op_shl_u32(
                            op_shl_char_traits_i8_i8_ptr(
                                op_shl(
                                    op_shl_char_traits_i8_i8_ptr(
                                        ostream::op_shl_u32(
                                            op_shl_char_traits_i8_i8_ptr(
                                                str_ as *mut ostream,
                                                c"TypeError: node #".as_ptr(),
                                            ),
                                            Node::id(node),
                                        ),
                                        c":".as_ptr(),
                                    ),
                                    Node::op(node),
                                ),
                                c" uses node #".as_ptr(),
                            ),
                            Node::id(input),
                        ),
                        c":".as_ptr(),
                    ),
                    Node::op(input),
                ),
                c" which doesn't have a tagged or pointer representation.".as_ptr(),
            );
            Self::PrintDebugHelp(this, str_ as *mut ostream, node);
            {
                rt::temp!(t_1, string);
                V8_Fatal(
                    c"%s".as_ptr(),
                    rt::va!(string::c_str({
                        ostringstream::str__const(t_1.p(), str_);
                        t_1.live()
                    })),
                )
            }
        }
    }

    #[inline]
    pub unsafe fn CheckValueInputForInt32Op(this: *mut Self, node: *const Node, index: i32) {
        let input = Node::InputAt(node, index) as *const Node;
        match MachineRepresentationInferrer::GetRepresentation((*this).inferrer_, input) {
            machine_representation::kBit
            | machine_representation::kWord8
            | machine_representation::kWord16
            | machine_representation::kWord32 => return,
            machine_representation::kNone => {
                rt::large!(str_, ostringstream);
                ostringstream::ctor(str_);
                let _str = rt::guard(str_);
                op_shl_char_traits_i8_i8_ptr(
                    op_shl(
                        op_shl_char_traits_i8_i8_ptr(
                            ostream::op_shl_u32(
                                op_shl_char_traits_i8_i8_ptr(str_ as *mut ostream, c"TypeError: node #".as_ptr()),
                                Node::id(input),
                            ),
                            c":".as_ptr(),
                        ),
                        Node::op(input),
                    ),
                    c" is untyped.".as_ptr(),
                );
                Self::PrintDebugHelp(this, str_ as *mut ostream, node);
                {
                    rt::temp!(t_1, string);
                    V8_Fatal(
                        c"%s".as_ptr(),
                        rt::va!(string::c_str({
                            ostringstream::str__const(t_1.p(), str_);
                            t_1.live()
                        })),
                    )
                }
            }
            _ => {}
        }
        rt::large!(str_, ostringstream);
        ostringstream::ctor(str_);
        let _str_2 = rt::guard(str_);
        op_shl_char_traits_i8_i8_ptr(
            op_shl(
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_u32(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl(
                                op_shl_char_traits_i8_i8_ptr(
                                    ostream::op_shl_u32(
                                        op_shl_char_traits_i8_i8_ptr(
                                            str_ as *mut ostream,
                                            c"TypeError: node #".as_ptr(),
                                        ),
                                        Node::id(node),
                                    ),
                                    c":".as_ptr(),
                                ),
                                Node::op(node),
                            ),
                            c" uses node #".as_ptr(),
                        ),
                        Node::id(input),
                    ),
                    c":".as_ptr(),
                ),
                Node::op(input),
            ),
            c" which doesn't have an int32-compatible representation.".as_ptr(),
        );
        Self::PrintDebugHelp(this, str_ as *mut ostream, node);
        {
            rt::temp!(t_2, string);
            V8_Fatal(
                c"%s".as_ptr(),
                rt::va!(string::c_str({
                    ostringstream::str__const(t_2.p(), str_);
                    t_2.live()
                })),
            )
        }
    }

    #[inline]
    pub unsafe fn CheckValueInputForInt64Op(this: *mut Self, node: *const Node, index: i32) {
        let input = Node::InputAt(node, index) as *const Node;
        let input_representation = MachineRepresentationInferrer::GetRepresentation((*this).inferrer_, input);
        match input_representation {
            machine_representation::kWord64 => return,
            machine_representation::kNone => {
                rt::large!(str_, ostringstream);
                ostringstream::ctor(str_);
                let _str = rt::guard(str_);
                op_shl_char_traits_i8_i8_ptr(
                    op_shl(
                        op_shl_char_traits_i8_i8_ptr(
                            ostream::op_shl_u32(
                                op_shl_char_traits_i8_i8_ptr(str_ as *mut ostream, c"TypeError: node #".as_ptr()),
                                Node::id(input),
                            ),
                            c":".as_ptr(),
                        ),
                        Node::op(input),
                    ),
                    c" is untyped.".as_ptr(),
                );
                Self::PrintDebugHelp(this, str_ as *mut ostream, node);
                {
                    rt::temp!(t_1, string);
                    V8_Fatal(
                        c"%s".as_ptr(),
                        rt::va!(string::c_str({
                            ostringstream::str__const(t_1.p(), str_);
                            t_1.live()
                        })),
                    )
                }
            }
            _ => {}
        }
        rt::large!(str_, ostringstream);
        ostringstream::ctor(str_);
        let _str_2 = rt::guard(str_);
        op_shl_char_traits_i8_i8_ptr(
            op_shl_MachineRepresentation(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl(
                        op_shl_char_traits_i8_i8_ptr(
                            ostream::op_shl_u32(
                                op_shl_char_traits_i8_i8_ptr(
                                    op_shl(
                                        op_shl_char_traits_i8_i8_ptr(
                                            ostream::op_shl_u32(
                                                op_shl_char_traits_i8_i8_ptr(
                                                    str_ as *mut ostream,
                                                    c"TypeError: node #".as_ptr(),
                                                ),
                                                Node::id(node),
                                            ),
                                            c":".as_ptr(),
                                        ),
                                        Node::op(node),
                                    ),
                                    c" uses node #".as_ptr(),
                                ),
                                Node::id(input),
                            ),
                            c":".as_ptr(),
                        ),
                        Node::op(input),
                    ),
                    c":".as_ptr(),
                ),
                input_representation,
            ),
            c" which doesn't have a kWord64 representation.".as_ptr(),
        );
        Self::PrintDebugHelp(this, str_ as *mut ostream, node);
        {
            rt::temp!(t_2, string);
            V8_Fatal(
                c"%s".as_ptr(),
                rt::va!(string::c_str({
                    ostringstream::str__const(t_2.p(), str_);
                    t_2.live()
                })),
            )
        }
    }

    #[inline]
    pub unsafe fn CheckValueInputForFloat32Op(this: *mut Self, node: *const Node, index: i32) {
        let input = Node::InputAt(node, index) as *const Node;
        if machine_representation::kFloat32
            == MachineRepresentationInferrer::GetRepresentation((*this).inferrer_, input)
        {
            return;
        }
        rt::large!(str_, ostringstream);
        ostringstream::ctor(str_);
        let _str = rt::guard(str_);
        op_shl_char_traits_i8_i8_ptr(
            op_shl(
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_u32(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl(
                                op_shl_char_traits_i8_i8_ptr(
                                    ostream::op_shl_u32(
                                        op_shl_char_traits_i8_i8_ptr(
                                            str_ as *mut ostream,
                                            c"TypeError: node #".as_ptr(),
                                        ),
                                        Node::id(node),
                                    ),
                                    c":".as_ptr(),
                                ),
                                Node::op(node),
                            ),
                            c" uses node #".as_ptr(),
                        ),
                        Node::id(input),
                    ),
                    c":".as_ptr(),
                ),
                Node::op(input),
            ),
            c" which doesn't have a kFloat32 representation.".as_ptr(),
        );
        Self::PrintDebugHelp(this, str_ as *mut ostream, node);
        {
            rt::temp!(t_1, string);
            V8_Fatal(
                c"%s".as_ptr(),
                rt::va!(string::c_str({
                    ostringstream::str__const(t_1.p(), str_);
                    t_1.live()
                })),
            )
        }
    }

    #[inline]
    pub unsafe fn CheckValueInputForFloat64Op(this: *mut Self, node: *const Node, index: i32) {
        let input = Node::InputAt(node, index) as *const Node;
        if machine_representation::kFloat64
            == MachineRepresentationInferrer::GetRepresentation((*this).inferrer_, input)
        {
            return;
        }
        rt::large!(str_, ostringstream);
        ostringstream::ctor(str_);
        let _str = rt::guard(str_);
        op_shl_char_traits_i8_i8_ptr(
            op_shl(
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_u32(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl(
                                op_shl_char_traits_i8_i8_ptr(
                                    ostream::op_shl_u32(
                                        op_shl_char_traits_i8_i8_ptr(
                                            str_ as *mut ostream,
                                            c"TypeError: node #".as_ptr(),
                                        ),
                                        Node::id(node),
                                    ),
                                    c":".as_ptr(),
                                ),
                                Node::op(node),
                            ),
                            c" uses node #".as_ptr(),
                        ),
                        Node::id(input),
                    ),
                    c":".as_ptr(),
                ),
                Node::op(input),
            ),
            c" which doesn't have a kFloat64 representation.".as_ptr(),
        );
        Self::PrintDebugHelp(this, str_ as *mut ostream, node);
        {
            rt::temp!(t_1, string);
            V8_Fatal(
                c"%s".as_ptr(),
                rt::va!(string::c_str({
                    ostringstream::str__const(t_1.p(), str_);
                    t_1.live()
                })),
            )
        }
    }

    #[inline]
    pub unsafe fn CheckCallInputs(this: *mut Self, node: *const Node) {
        let call_descriptor = CallDescriptorOf(Node::op(node));
        rt::large!(str_, ostringstream);
        ostringstream::ctor(str_);
        let _str = rt::guard(str_);
        let mut should_log_error: bool = false;
        let mut i: usize = 0;
        while i < CallDescriptor::InputCount(call_descriptor) {
            let input = Node::InputAt(node, i as i32) as *const Node;
            let input_type = MachineRepresentationInferrer::GetRepresentation((*this).inferrer_, input);
            let expected_input_type: MachineRepresentation =
                CallDescriptor::GetInputType(call_descriptor, i).representation();
            if !Self::IsCompatible(this, expected_input_type, input_type) {
                if !should_log_error {
                    should_log_error = true;
                    ostream::__Cr_op_shl_fn_54236(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl(
                                op_shl_char_traits_i8_i8_ptr(
                                    ostream::op_shl_u32(
                                        op_shl_char_traits_i8_i8_ptr(
                                            str_ as *mut ostream,
                                            c"TypeError: node #".as_ptr(),
                                        ),
                                        Node::id(node),
                                    ),
                                    c":".as_ptr(),
                                ),
                                Node::op(node),
                            ),
                            c" has wrong type for:".as_ptr(),
                        ),
                        Some(endl_i8_char_traits_i8),
                    );
                } else {
                    ostream::__Cr_op_shl_fn_54236(str_ as *mut ostream, Some(endl_i8_char_traits_i8));
                }
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_MachineRepresentation(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_MachineRepresentation(
                                op_shl_char_traits_i8_i8_ptr(
                                    op_shl(
                                        op_shl_char_traits_i8_i8_ptr(
                                            ostream::op_shl_u32(
                                                op_shl_char_traits_i8_i8_ptr(
                                                    ostream::op_shl_usize(
                                                        op_shl_char_traits_i8_i8_ptr(
                                                            str_ as *mut ostream,
                                                            c" * input ".as_ptr(),
                                                        ),
                                                        i,
                                                    ),
                                                    c" (".as_ptr(),
                                                ),
                                                Node::id(input),
                                            ),
                                            c":".as_ptr(),
                                        ),
                                        Node::op(input),
                                    ),
                                    c") has a ".as_ptr(),
                                ),
                                input_type,
                            ),
                            c" representation (expected: ".as_ptr(),
                        ),
                        expected_input_type,
                    ),
                    c").".as_ptr(),
                );
            }
            i = i.wrapping_add(1);
        }
        if should_log_error {
            Self::PrintDebugHelp(this, str_ as *mut ostream, node);
            {
                rt::temp!(t_1, string);
                V8_Fatal(
                    c"%s".as_ptr(),
                    rt::va!(string::c_str({
                        ostringstream::str__const(t_1.p(), str_);
                        t_1.live()
                    })),
                )
            }
        }
    }

    #[inline]
    pub unsafe fn IsCompatible(
        this: *mut Self,
        expected: MachineRepresentation,
        actual: MachineRepresentation,
    ) -> bool {
        match expected {
            machine_representation::kTagged => return IsAnyTagged(actual),
            machine_representation::kCompressed => return IsAnyCompressed(actual),
            machine_representation::kMapWord
            | machine_representation::kTaggedSigned
            | machine_representation::kTaggedPointer => {
                // TODO(turbofan): At the moment, the machine graph doesn't contain
                // reliable information if a node is kTaggedSigned, kTaggedPointer or
                // kTagged, and often this is context-dependent. We should at least
                // check for obvious violations: kTaggedSigned where we expect
                // kTaggedPointer and the other way around, but at the moment, this
                // happens in dead code.
                return IsAnyTagged(actual);
            }
            machine_representation::kCompressedPointer
            | machine_representation::kProtectedPointer
            | machine_representation::kTrustedPointer
            | machine_representation::kSandboxedPointer
            | machine_representation::kFloat16RawBits
            | machine_representation::kFloat16
            | machine_representation::kFloat32
            | machine_representation::kFloat64
            | machine_representation::kSimd128
            | machine_representation::kSimd256
            | machine_representation::kBit
            | machine_representation::kWord8
            | machine_representation::kWord16
            | machine_representation::kWord64 => return expected == actual,
            machine_representation::kWord32 => {
                return actual == machine_representation::kBit
                    || actual == machine_representation::kWord8
                    || actual == machine_representation::kWord16
                    || actual == machine_representation::kWord32;
            }
            machine_representation::kNone => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        false
    }

    #[inline]
    pub unsafe fn PrintDebugHelp(this: *mut Self, out: *mut ostream, node: *const Node) {}
}

impl MachineGraphVerifier {
    pub unsafe fn Run(
        graph: *mut TFGraph,
        schedule: *const Schedule,
        linkage: *mut Linkage,
        is_stub: bool,
        name: *const i8,
        temp_zone: *mut Zone,
    ) {
        let representation_inferrer = MachineRepresentationInferrer::new(schedule, graph, linkage, temp_zone);
        let mut checker =
            MachineRepresentationChecker::new(schedule, &raw const representation_inferrer, is_stub, name);
        MachineRepresentationChecker::Run(&raw mut checker);
    }
}

// Verifies properties of a scheduled graph, such as that the nodes' inputs are
// of the correct type.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineGraphVerifier {
    pub _empty: u8,
}
