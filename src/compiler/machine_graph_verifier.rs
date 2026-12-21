// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/machine-graph-verifier.cc, src/compiler/machine-graph-verifier.h

use crate::lib::ostream::{ostream, print_str};
use crate::lib::sstream::{ostringstream, stringstream};
use crate::lib::string::string;
use crate::src::base::logging::{check_eq, check_ge, unreachable, v8_fatal};
use crate::src::codegen::machine_type::{
    MachineRepresentation, MachineType, element_size_log2_of, is_any_compressed, is_any_tagged,
    print_machine_representation,
};
use crate::src::compiler::common_operator::{call_descriptor_of, parameter_index_of, phi_representation_of};
use crate::src::compiler::linkage::{CallDescriptor, Linkage};
use crate::src::compiler::machine_operator::{
    atomic_load_parameters_of, atomic_op_type, atomic_store_parameters_of, load_representation_of,
    store_pair_representation_of, store_representation_of, unaligned_store_representation_of,
};
use crate::src::compiler::node::Node;
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::operator::print_operator;
use crate::src::compiler::schedule::{BasicBlock, Schedule};
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::copies::lib::ostream::endl_plain;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

/// Verifies properties of a scheduled graph, such as that the nodes' inputs are
/// of the correct type.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineGraphVerifier {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineRepresentationInferrer {
    pub schedule: Ptr<Schedule>,
    pub linkage: Ptr<Linkage>,
    pub representation_vector: ZoneVector<MachineRepresentation>,
    pub current_block: Ptr<BasicBlock>,
}

impl MachineRepresentationInferrer {
    #[inline]
    pub unsafe fn new(schedule: Ptr<Schedule>, graph: Ptr<TFGraph>, linkage: Ptr<Linkage>, zone: Ptr<Zone>) -> Self {
        let this = Self {
            schedule,
            linkage,
            representation_vector: ZoneVector::with_size_and_def(graph.node_count(), MachineRepresentation::None, zone),
            current_block: Ptr::null(),
        };
        this.run();
        this
    }

    #[inline]
    pub unsafe fn call_descriptor(&self) -> Ptr<CallDescriptor> { self.linkage.get_incoming_descriptor() }

    #[inline]
    pub unsafe fn get_representation(&self, node: Ptr<Node>) -> MachineRepresentation {
        *self.representation_vector.at(node.id() as usize)
    }

    #[inline]
    pub unsafe fn promote_representation(&self, rep: MachineRepresentation) -> MachineRepresentation {
        match rep {
            MachineRepresentation::Word8 | MachineRepresentation::Word16 | MachineRepresentation::Word32 => {
                return MachineRepresentation::Word32;
            }
            MachineRepresentation::SandboxedPointer => {
                // A sandboxed pointer is a Word64 that uses an encoded representation
                // when stored on the heap.
                return MachineRepresentation::Word64;
            }
            _ => {}
        }
        rep
    }

    #[inline]
    pub unsafe fn run(&self) {
        let blocks = self.schedule.all_blocks();
        for block in rt::values(blocks.begin(), blocks.end()) {
            self.m().current_block = block;
            let mut i: usize = 0;
            while i <= block.node_count() {
                let node: Ptr<Node> = if i < block.node_count() { block.node_at(i) } else { block.control_input() };
                if node.is_null() {
                    rt::dcheck!(block.node_count() == i);
                    break;
                }
                match node.opcode() {
                    IrOpcodeValue::Parameter => {
                        *self.representation_vector.index_mut(node.id() as usize).m() =
                            self.linkage.get_parameter_type(parameter_index_of(node.op())).representation();
                    }
                    IrOpcodeValue::Return => {
                        *self.representation_vector.index_mut(node.id() as usize).m() =
                            self.promote_representation(self.linkage.get_return_type(0).representation());
                    }
                    IrOpcodeValue::Projection => {
                        *self.representation_vector.index_mut(node.id() as usize).m() =
                            NodeProperties::get_projection_type(node);
                    }
                    IrOpcodeValue::TypedStateValues => {
                        *self.representation_vector.index_mut(node.id() as usize).m() = MachineRepresentation::None;
                    }
                    IrOpcodeValue::Word32AtomicLoad | IrOpcodeValue::Word64AtomicLoad => {
                        *self.representation_vector.index_mut(node.id() as usize).m() = self.promote_representation(
                            atomic_load_parameters_of(node.op()).representation().representation(),
                        );
                    }
                    IrOpcodeValue::Load
                    | IrOpcodeValue::LoadImmutable
                    | IrOpcodeValue::TrappingLoad
                    | IrOpcodeValue::LoadTrapOnNull => {
                        *self.representation_vector.index_mut(node.id() as usize).m() =
                            self.promote_representation(load_representation_of(node.op()).representation());
                    }
                    IrOpcodeValue::LoadFramePointer
                    | IrOpcodeValue::LoadParentFramePointer
                    | IrOpcodeValue::StackSlot
                    | IrOpcodeValue::LoadRootRegister
                    | IrOpcodeValue::LoadStackPointer => {
                        *self.representation_vector.index_mut(node.id() as usize).m() =
                            MachineType::PointerRepresentation();
                    }
                    IrOpcodeValue::UnalignedLoad => {
                        *self.representation_vector.index_mut(node.id() as usize).m() =
                            self.promote_representation(load_representation_of(node.op()).representation());
                    }
                    IrOpcodeValue::Phi => {
                        *self.representation_vector.index_mut(node.id() as usize).m() =
                            phi_representation_of(node.op());
                    }
                    IrOpcodeValue::Call => {
                        let call_descriptor = call_descriptor_of(node.op());
                        if call_descriptor.return_count() > 0 {
                            *self.representation_vector.index_mut(node.id() as usize).m() =
                                call_descriptor.get_return_type(0).representation();
                        } else {
                            *self.representation_vector.index_mut(node.id() as usize).m() =
                                MachineRepresentation::Tagged;
                        }
                    }
                    IrOpcodeValue::Word32AtomicStore | IrOpcodeValue::Word64AtomicStore => {
                        *self.representation_vector.index_mut(node.id() as usize).m() =
                            self.promote_representation(atomic_store_parameters_of(node.op()).representation());
                    }
                    IrOpcodeValue::Word32AtomicPairLoad
                    | IrOpcodeValue::Word32AtomicPairStore
                    | IrOpcodeValue::Word32AtomicPairAdd
                    | IrOpcodeValue::Word32AtomicPairSub
                    | IrOpcodeValue::Word32AtomicPairAnd
                    | IrOpcodeValue::Word32AtomicPairOr
                    | IrOpcodeValue::Word32AtomicPairXor
                    | IrOpcodeValue::Word32AtomicPairExchange
                    | IrOpcodeValue::Word32AtomicPairCompareExchange => {
                        *self.representation_vector.index_mut(node.id() as usize).m() = MachineRepresentation::Word32;
                    }
                    IrOpcodeValue::Word32AtomicExchange
                    | IrOpcodeValue::Word32AtomicCompareExchange
                    | IrOpcodeValue::Word32AtomicAdd
                    | IrOpcodeValue::Word32AtomicSub
                    | IrOpcodeValue::Word32AtomicAnd
                    | IrOpcodeValue::Word32AtomicOr
                    | IrOpcodeValue::Word32AtomicXor
                    | IrOpcodeValue::Word64AtomicExchange
                    | IrOpcodeValue::Word64AtomicCompareExchange
                    | IrOpcodeValue::Word64AtomicAdd
                    | IrOpcodeValue::Word64AtomicSub
                    | IrOpcodeValue::Word64AtomicAnd
                    | IrOpcodeValue::Word64AtomicOr
                    | IrOpcodeValue::Word64AtomicXor => {
                        *self.representation_vector.index_mut(node.id() as usize).m() =
                            self.promote_representation(atomic_op_type(node.op()).representation());
                    }
                    IrOpcodeValue::Store
                    | IrOpcodeValue::TrappingStore
                    | IrOpcodeValue::StoreTrapOnNull
                    | IrOpcodeValue::StoreTrustedPointer => {
                        *self.representation_vector.index_mut(node.id() as usize).m() =
                            self.promote_representation(store_representation_of(node.op()).representation());
                    }
                    IrOpcodeValue::UnalignedStore => {
                        *self.representation_vector.index_mut(node.id() as usize).m() =
                            self.promote_representation(*unaligned_store_representation_of(node.op()));
                    }
                    IrOpcodeValue::HeapConstant => {
                        *self.representation_vector.index_mut(node.id() as usize).m() =
                            MachineRepresentation::TaggedPointer;
                    }
                    IrOpcodeValue::NumberConstant
                    | IrOpcodeValue::ChangeBitToTagged
                    | IrOpcodeValue::IfException
                    | IrOpcodeValue::OsrValue
                    | IrOpcodeValue::ChangeInt32ToTagged
                    | IrOpcodeValue::ChangeUint32ToTagged
                    | IrOpcodeValue::BitcastWordToTagged
                    | IrOpcodeValue::TaggedIndexConstant => {
                        *self.representation_vector.index_mut(node.id() as usize).m() = MachineRepresentation::Tagged;
                    }
                    IrOpcodeValue::CompressedHeapConstant => {
                        *self.representation_vector.index_mut(node.id() as usize).m() =
                            MachineRepresentation::CompressedPointer;
                    }
                    IrOpcodeValue::ExternalConstant => {
                        *self.representation_vector.index_mut(node.id() as usize).m() =
                            MachineType::PointerRepresentation();
                    }
                    IrOpcodeValue::BitcastTaggedToWord | IrOpcodeValue::BitcastTaggedToWordForTagAndSmiBits => {
                        *self.representation_vector.index_mut(node.id() as usize).m() =
                            MachineType::PointerRepresentation();
                    }
                    IrOpcodeValue::BitcastWordToTaggedSigned => {
                        *self.representation_vector.index_mut(node.id() as usize).m() =
                            MachineRepresentation::TaggedSigned;
                    }
                    IrOpcodeValue::Word32Equal
                    | IrOpcodeValue::Int32LessThan
                    | IrOpcodeValue::Int32LessThanOrEqual
                    | IrOpcodeValue::Uint32LessThan
                    | IrOpcodeValue::Uint32LessThanOrEqual
                    | IrOpcodeValue::Word64Equal
                    | IrOpcodeValue::Int64LessThan
                    | IrOpcodeValue::Int64LessThanOrEqual
                    | IrOpcodeValue::Uint64LessThan
                    | IrOpcodeValue::Uint64LessThanOrEqual
                    | IrOpcodeValue::Float32Equal
                    | IrOpcodeValue::Float32LessThan
                    | IrOpcodeValue::Float32LessThanOrEqual
                    | IrOpcodeValue::Float64Equal
                    | IrOpcodeValue::Float64LessThan
                    | IrOpcodeValue::Float64LessThanOrEqual
                    | IrOpcodeValue::ChangeTaggedToBit
                    | IrOpcodeValue::StackPointerGreaterThan => {
                        *self.representation_vector.index_mut(node.id() as usize).m() = MachineRepresentation::Bit;
                    }
                    IrOpcodeValue::TruncateInt64ToInt32
                    | IrOpcodeValue::TruncateFloat32ToInt32
                    | IrOpcodeValue::TruncateFloat32ToUint32
                    | IrOpcodeValue::BitcastFloat32ToInt32
                    | IrOpcodeValue::I32x4ExtractLane
                    | IrOpcodeValue::I16x8ExtractLaneU
                    | IrOpcodeValue::I16x8ExtractLaneS
                    | IrOpcodeValue::I8x16ExtractLaneU
                    | IrOpcodeValue::I8x16ExtractLaneS
                    | IrOpcodeValue::I8x16BitMask
                    | IrOpcodeValue::Int32Constant
                    | IrOpcodeValue::RelocatableInt32Constant
                    | IrOpcodeValue::TruncateFloat64ToWord32
                    | IrOpcodeValue::TruncateFloat64ToUint32
                    | IrOpcodeValue::ChangeFloat64ToInt32
                    | IrOpcodeValue::ChangeFloat64ToUint32
                    | IrOpcodeValue::RoundFloat64ToInt32
                    | IrOpcodeValue::Float64ExtractLowWord32
                    | IrOpcodeValue::Float64ExtractHighWord32
                    | IrOpcodeValue::Word32Popcnt
                    | IrOpcodeValue::Word32Clz
                    | IrOpcodeValue::Word32Ctz
                    | IrOpcodeValue::Int32AbsWithOverflow
                    | IrOpcodeValue::Word32ReverseBits
                    | IrOpcodeValue::Word32ReverseBytes
                    | IrOpcodeValue::Word32And
                    | IrOpcodeValue::Word32Or
                    | IrOpcodeValue::Word32Xor
                    | IrOpcodeValue::Word32Shl
                    | IrOpcodeValue::Word32Shr
                    | IrOpcodeValue::Word32Sar
                    | IrOpcodeValue::Word32Rol
                    | IrOpcodeValue::Word32Ror
                    | IrOpcodeValue::Int32Add
                    | IrOpcodeValue::Int32AddWithOverflow
                    | IrOpcodeValue::Int32Sub
                    | IrOpcodeValue::Int32SubWithOverflow
                    | IrOpcodeValue::Int32Mul
                    | IrOpcodeValue::Int32MulWithOverflow
                    | IrOpcodeValue::Int32MulHigh
                    | IrOpcodeValue::Int32Div
                    | IrOpcodeValue::Int32Mod
                    | IrOpcodeValue::Uint32Div
                    | IrOpcodeValue::Uint32Mod
                    | IrOpcodeValue::Uint32MulHigh => {
                        *self.representation_vector.index_mut(node.id() as usize).m() = MachineRepresentation::Word32;
                    }
                    IrOpcodeValue::ChangeInt32ToInt64
                    | IrOpcodeValue::ChangeUint32ToUint64
                    | IrOpcodeValue::Int64Constant
                    | IrOpcodeValue::RelocatableInt64Constant
                    | IrOpcodeValue::BitcastFloat64ToInt64
                    | IrOpcodeValue::ChangeFloat64ToInt64
                    | IrOpcodeValue::ChangeFloat64ToUint64
                    | IrOpcodeValue::TruncateFloat64ToInt64
                    | IrOpcodeValue::Word64Popcnt
                    | IrOpcodeValue::Word64Ctz
                    | IrOpcodeValue::Word64Clz
                    | IrOpcodeValue::Word64And
                    | IrOpcodeValue::Word64Or
                    | IrOpcodeValue::Word64Xor
                    | IrOpcodeValue::Word64Shl
                    | IrOpcodeValue::Word64Shr
                    | IrOpcodeValue::Word64Sar
                    | IrOpcodeValue::Word64Rol
                    | IrOpcodeValue::Word64Ror
                    | IrOpcodeValue::Word64RolLowerable
                    | IrOpcodeValue::Word64RorLowerable
                    | IrOpcodeValue::Int64Add
                    | IrOpcodeValue::Int64AddWithOverflow
                    | IrOpcodeValue::Int64Sub
                    | IrOpcodeValue::Int64SubWithOverflow
                    | IrOpcodeValue::Int64Mul
                    | IrOpcodeValue::Int64MulHigh
                    | IrOpcodeValue::Int64MulWithOverflow
                    | IrOpcodeValue::Int64Div
                    | IrOpcodeValue::Int64Mod
                    | IrOpcodeValue::Uint64Div
                    | IrOpcodeValue::Uint64Mod
                    | IrOpcodeValue::Uint64MulHigh => {
                        *self.representation_vector.index_mut(node.id() as usize).m() = MachineRepresentation::Word64;
                    }
                    IrOpcodeValue::RoundInt32ToFloat32
                    | IrOpcodeValue::RoundUint32ToFloat32
                    | IrOpcodeValue::RoundInt64ToFloat32
                    | IrOpcodeValue::RoundUint64ToFloat32
                    | IrOpcodeValue::BitcastInt32ToFloat32
                    | IrOpcodeValue::Float32Constant
                    | IrOpcodeValue::TruncateFloat64ToFloat32
                    | IrOpcodeValue::Float32Add
                    | IrOpcodeValue::Float32Sub
                    | IrOpcodeValue::Float32Mul
                    | IrOpcodeValue::Float32Div
                    | IrOpcodeValue::Float32Max
                    | IrOpcodeValue::Float32Min
                    | IrOpcodeValue::Float32Abs
                    | IrOpcodeValue::Float32Neg
                    | IrOpcodeValue::Float32RoundDown
                    | IrOpcodeValue::Float32RoundTiesEven
                    | IrOpcodeValue::Float32RoundTruncate
                    | IrOpcodeValue::Float32RoundUp
                    | IrOpcodeValue::Float32Sqrt => {
                        *self.representation_vector.index_mut(node.id() as usize).m() = MachineRepresentation::Float32;
                    }
                    IrOpcodeValue::RoundInt64ToFloat64
                    | IrOpcodeValue::RoundUint64ToFloat64
                    | IrOpcodeValue::BitcastInt64ToFloat64
                    | IrOpcodeValue::ChangeFloat32ToFloat64
                    | IrOpcodeValue::ChangeInt32ToFloat64
                    | IrOpcodeValue::ChangeUint32ToFloat64
                    | IrOpcodeValue::Float64InsertLowWord32
                    | IrOpcodeValue::Float64InsertHighWord32
                    | IrOpcodeValue::Float64Constant
                    | IrOpcodeValue::Float64SilenceNaN
                    | IrOpcodeValue::Float64Atan2
                    | IrOpcodeValue::Float64Max
                    | IrOpcodeValue::Float64Min
                    | IrOpcodeValue::Float64Add
                    | IrOpcodeValue::Float64Sub
                    | IrOpcodeValue::Float64Mul
                    | IrOpcodeValue::Float64Div
                    | IrOpcodeValue::Float64Mod
                    | IrOpcodeValue::Float64Pow
                    | IrOpcodeValue::Float64Abs
                    | IrOpcodeValue::Float64Acos
                    | IrOpcodeValue::Float64Acosh
                    | IrOpcodeValue::Float64Asin
                    | IrOpcodeValue::Float64Asinh
                    | IrOpcodeValue::Float64Atan
                    | IrOpcodeValue::Float64Atanh
                    | IrOpcodeValue::Float64Cbrt
                    | IrOpcodeValue::Float64Cos
                    | IrOpcodeValue::Float64Cosh
                    | IrOpcodeValue::Float64Exp
                    | IrOpcodeValue::Float64Expm1
                    | IrOpcodeValue::Float64Log
                    | IrOpcodeValue::Float64Log1p
                    | IrOpcodeValue::Float64Log10
                    | IrOpcodeValue::Float64Log2
                    | IrOpcodeValue::Float64Neg
                    | IrOpcodeValue::Float64RoundDown
                    | IrOpcodeValue::Float64RoundTiesAway
                    | IrOpcodeValue::Float64RoundTiesEven
                    | IrOpcodeValue::Float64RoundTruncate
                    | IrOpcodeValue::Float64RoundUp
                    | IrOpcodeValue::Float64Sin
                    | IrOpcodeValue::Float64Sinh
                    | IrOpcodeValue::Float64Sqrt
                    | IrOpcodeValue::Float64Tan
                    | IrOpcodeValue::Float64Tanh => {
                        *self.representation_vector.index_mut(node.id() as usize).m() = MachineRepresentation::Float64;
                    }
                    IrOpcodeValue::I32x4ReplaceLane
                    | IrOpcodeValue::I32x4Splat
                    | IrOpcodeValue::I8x16Splat
                    | IrOpcodeValue::I8x16Eq => {
                        *self.representation_vector.index_mut(node.id() as usize).m() = MachineRepresentation::Simd128;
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
    pub schedule: Ptr<Schedule>,
    pub inferrer: Ptr<MachineRepresentationInferrer>,
    pub is_stub: bool,
    pub name: Ptr<i8>,
    pub current_block: Ptr<BasicBlock>,
}

impl MachineRepresentationChecker {
    #[inline]
    pub unsafe fn new(
        schedule: Ptr<Schedule>,
        inferrer: Ptr<MachineRepresentationInferrer>,
        is_stub: bool,
        name: Ptr<i8>,
    ) -> Self {
        Self { schedule, inferrer, is_stub, name, current_block: Ptr::null() }
    }

    #[inline]
    pub unsafe fn run(&self) {
        let blocks = self.schedule.all_blocks();
        for block in rt::values(blocks.begin(), blocks.end()) {
            self.m().current_block = block;
            let mut i: usize = 0;
            while i <= block.node_count() {
                let node: Ptr<Node> = if i < block.node_count() { block.node_at(i) } else { block.control_input() };
                if node.is_null() {
                    rt::dcheck!(block.node_count() == i);
                    break;
                }
                let on = node.opcode();
                match on {
                    IrOpcodeValue::Call | IrOpcodeValue::TailCall => {
                        self.check_call_inputs(node);
                    }
                    IrOpcodeValue::ChangeBitToTagged => {
                        let _cmp =
                            matches!(self.inferrer.get_representation(node.input_at(0)), MachineRepresentation::Bit);
                        rt::check!(
                            _cmp,
                            v8_fatal,
                            c"MachineRepresentation::kBit == inferrer_->GetRepresentation(node->InputAt(0))"
                        );
                    }
                    IrOpcodeValue::ChangeTaggedToBit => {
                        let _cmp =
                            matches!(self.inferrer.get_representation(node.input_at(0)), MachineRepresentation::Tagged);
                        rt::check!(
                            _cmp,
                            v8_fatal,
                            c"MachineRepresentation::kTagged == inferrer_->GetRepresentation(node->InputAt(0))"
                        );
                    }
                    IrOpcodeValue::RoundInt64ToFloat64
                    | IrOpcodeValue::RoundUint64ToFloat64
                    | IrOpcodeValue::RoundInt64ToFloat32
                    | IrOpcodeValue::RoundUint64ToFloat32
                    | IrOpcodeValue::TruncateInt64ToInt32
                    | IrOpcodeValue::BitcastInt64ToFloat64
                    | IrOpcodeValue::Word64Ctz
                    | IrOpcodeValue::Word64Clz
                    | IrOpcodeValue::Word64Popcnt => {
                        self.check_value_input_for_int64_op(node, 0);
                    }
                    IrOpcodeValue::BitcastWordToTagged | IrOpcodeValue::BitcastWordToTaggedSigned => {
                        self.check_value_input_representation_is(node, 0, MachineType::PointerRepresentation());
                    }
                    IrOpcodeValue::BitcastTaggedToWord | IrOpcodeValue::BitcastTaggedToWordForTagAndSmiBits => {
                        self.check_value_input_is_compressed_or_tagged(node, 0);
                    }
                    IrOpcodeValue::TruncateFloat64ToWord32
                    | IrOpcodeValue::TruncateFloat64ToUint32
                    | IrOpcodeValue::TruncateFloat64ToFloat32
                    | IrOpcodeValue::ChangeFloat64ToInt32
                    | IrOpcodeValue::ChangeFloat64ToUint32
                    | IrOpcodeValue::RoundFloat64ToInt32
                    | IrOpcodeValue::Float64ExtractLowWord32
                    | IrOpcodeValue::Float64ExtractHighWord32
                    | IrOpcodeValue::BitcastFloat64ToInt64
                    | IrOpcodeValue::TryTruncateFloat64ToInt64
                    | IrOpcodeValue::TryTruncateFloat64ToInt32
                    | IrOpcodeValue::TryTruncateFloat64ToUint32 => {
                        self.check_value_input_for_float64_op(node, 0);
                    }
                    IrOpcodeValue::Word64Equal => {
                        if Self::is64() && !true {
                            self.check_value_input_is_tagged_or_pointer(node, 0);
                            self.check_value_input_is_tagged_or_pointer(node, 1);
                            if !self.is_stub {
                                self.check_value_input_representation_is(
                                    node,
                                    1,
                                    self.inferrer.get_representation(node.input_at(0)),
                                );
                            }
                        } else {
                            self.check_value_input_for_int64_op(node, 0);
                            self.check_value_input_for_int64_op(node, 1);
                        }
                    }
                    IrOpcodeValue::Int64LessThan
                    | IrOpcodeValue::Int64LessThanOrEqual
                    | IrOpcodeValue::Uint64LessThan
                    | IrOpcodeValue::Uint64LessThanOrEqual => {
                        self.check_value_input_for_int64_op(node, 0);
                        self.check_value_input_for_int64_op(node, 1);
                    }
                    IrOpcodeValue::I32x4ExtractLane
                    | IrOpcodeValue::I16x8ExtractLaneU
                    | IrOpcodeValue::I16x8ExtractLaneS
                    | IrOpcodeValue::I8x16BitMask
                    | IrOpcodeValue::I8x16ExtractLaneU
                    | IrOpcodeValue::I8x16ExtractLaneS => {
                        self.check_value_input_representation_is(node, 0, MachineRepresentation::Simd128);
                    }
                    IrOpcodeValue::I32x4ReplaceLane => {
                        self.check_value_input_representation_is(node, 0, MachineRepresentation::Simd128);
                        self.check_value_input_for_int32_op(node, 1);
                    }
                    IrOpcodeValue::I32x4Splat | IrOpcodeValue::I8x16Splat => {
                        self.check_value_input_for_int32_op(node, 0);
                    }
                    IrOpcodeValue::I8x16Eq => {
                        self.check_value_input_representation_is(node, 0, MachineRepresentation::Simd128);
                        self.check_value_input_representation_is(node, 1, MachineRepresentation::Simd128);
                    }
                    IrOpcodeValue::ChangeInt32ToTagged
                    | IrOpcodeValue::ChangeUint32ToTagged
                    | IrOpcodeValue::ChangeInt32ToFloat64
                    | IrOpcodeValue::ChangeUint32ToFloat64
                    | IrOpcodeValue::RoundInt32ToFloat32
                    | IrOpcodeValue::RoundUint32ToFloat32
                    | IrOpcodeValue::BitcastInt32ToFloat32
                    | IrOpcodeValue::ChangeInt32ToInt64
                    | IrOpcodeValue::ChangeUint32ToUint64
                    | IrOpcodeValue::Word32Popcnt
                    | IrOpcodeValue::Word32Clz
                    | IrOpcodeValue::Word32Ctz
                    | IrOpcodeValue::Int32AbsWithOverflow
                    | IrOpcodeValue::Word32ReverseBits
                    | IrOpcodeValue::Word32ReverseBytes => {
                        self.check_value_input_for_int32_op(node, 0);
                    }
                    // Allow tagged pointers to be compared directly, and range checked.
                    IrOpcodeValue::Word32Equal
                    | IrOpcodeValue::Uint32LessThan
                    | IrOpcodeValue::Uint32LessThanOrEqual => {
                        if Self::is32() {
                            self.check_value_input_is_tagged_or_pointer(node, 0);
                            self.check_value_input_is_tagged_or_pointer(node, 1);
                            if !self.is_stub {
                                self.check_value_input_representation_is(
                                    node,
                                    1,
                                    self.inferrer.get_representation(node.input_at(0)),
                                );
                            }
                        } else {
                            self.check_value_input_is_compressed_or_tagged_or_int32(node, 0);
                            self.check_value_input_is_compressed_or_tagged_or_int32(node, 1);
                        }
                    }
                    IrOpcodeValue::Int32LessThan
                    | IrOpcodeValue::Int32LessThanOrEqual
                    | IrOpcodeValue::Word32And
                    | IrOpcodeValue::Word32Or
                    | IrOpcodeValue::Word32Xor
                    | IrOpcodeValue::Word32Shl
                    | IrOpcodeValue::Word32Shr
                    | IrOpcodeValue::Word32Sar
                    | IrOpcodeValue::Word32Rol
                    | IrOpcodeValue::Word32Ror
                    | IrOpcodeValue::Int32Add
                    | IrOpcodeValue::Int32AddWithOverflow
                    | IrOpcodeValue::Int32Sub
                    | IrOpcodeValue::Int32SubWithOverflow
                    | IrOpcodeValue::Int32Mul
                    | IrOpcodeValue::Int32MulWithOverflow
                    | IrOpcodeValue::Int32MulHigh
                    | IrOpcodeValue::Int32Div
                    | IrOpcodeValue::Int32Mod
                    | IrOpcodeValue::Uint32Div
                    | IrOpcodeValue::Uint32Mod
                    | IrOpcodeValue::Uint32MulHigh => {
                        self.check_value_input_for_int32_op(node, 0);
                        self.check_value_input_for_int32_op(node, 1);
                    }
                    IrOpcodeValue::Word64And
                    | IrOpcodeValue::Word64Or
                    | IrOpcodeValue::Word64Xor
                    | IrOpcodeValue::Word64Shl
                    | IrOpcodeValue::Word64Shr
                    | IrOpcodeValue::Word64Sar
                    | IrOpcodeValue::Word64Rol
                    | IrOpcodeValue::Word64Ror
                    | IrOpcodeValue::Word64RolLowerable
                    | IrOpcodeValue::Word64RorLowerable
                    | IrOpcodeValue::Int64Add
                    | IrOpcodeValue::Int64AddWithOverflow
                    | IrOpcodeValue::Int64Sub
                    | IrOpcodeValue::Int64SubWithOverflow
                    | IrOpcodeValue::Int64Mul
                    | IrOpcodeValue::Int64MulHigh
                    | IrOpcodeValue::Int64MulWithOverflow
                    | IrOpcodeValue::Int64Div
                    | IrOpcodeValue::Int64Mod
                    | IrOpcodeValue::Uint64Div
                    | IrOpcodeValue::Uint64Mod
                    | IrOpcodeValue::Uint64MulHigh => {
                        self.check_value_input_for_int64_op(node, 0);
                        self.check_value_input_for_int64_op(node, 1);
                    }
                    IrOpcodeValue::Float32Equal
                    | IrOpcodeValue::Float32LessThan
                    | IrOpcodeValue::Float32LessThanOrEqual
                    | IrOpcodeValue::Float32Add
                    | IrOpcodeValue::Float32Sub
                    | IrOpcodeValue::Float32Mul
                    | IrOpcodeValue::Float32Div
                    | IrOpcodeValue::Float32Max
                    | IrOpcodeValue::Float32Min => {
                        self.check_value_input_for_float32_op(node, 0);
                        self.check_value_input_for_float32_op(node, 1);
                    }
                    IrOpcodeValue::ChangeFloat32ToFloat64
                    | IrOpcodeValue::TruncateFloat32ToInt32
                    | IrOpcodeValue::TruncateFloat32ToUint32
                    | IrOpcodeValue::BitcastFloat32ToInt32
                    | IrOpcodeValue::Float32Abs
                    | IrOpcodeValue::Float32Neg
                    | IrOpcodeValue::Float32RoundDown
                    | IrOpcodeValue::Float32RoundTiesEven
                    | IrOpcodeValue::Float32RoundTruncate
                    | IrOpcodeValue::Float32RoundUp
                    | IrOpcodeValue::Float32Sqrt => {
                        self.check_value_input_for_float32_op(node, 0);
                    }
                    IrOpcodeValue::Float64Equal
                    | IrOpcodeValue::Float64LessThan
                    | IrOpcodeValue::Float64LessThanOrEqual
                    | IrOpcodeValue::Float64Atan2
                    | IrOpcodeValue::Float64Max
                    | IrOpcodeValue::Float64Min
                    | IrOpcodeValue::Float64Add
                    | IrOpcodeValue::Float64Sub
                    | IrOpcodeValue::Float64Mul
                    | IrOpcodeValue::Float64Div
                    | IrOpcodeValue::Float64Mod
                    | IrOpcodeValue::Float64Pow => {
                        self.check_value_input_for_float64_op(node, 0);
                        self.check_value_input_for_float64_op(node, 1);
                    }
                    IrOpcodeValue::Float64SilenceNaN
                    | IrOpcodeValue::ChangeFloat64ToInt64
                    | IrOpcodeValue::ChangeFloat64ToUint64
                    | IrOpcodeValue::TruncateFloat64ToInt64
                    | IrOpcodeValue::Float64Abs
                    | IrOpcodeValue::Float64Acos
                    | IrOpcodeValue::Float64Acosh
                    | IrOpcodeValue::Float64Asin
                    | IrOpcodeValue::Float64Asinh
                    | IrOpcodeValue::Float64Atan
                    | IrOpcodeValue::Float64Atanh
                    | IrOpcodeValue::Float64Cbrt
                    | IrOpcodeValue::Float64Cos
                    | IrOpcodeValue::Float64Cosh
                    | IrOpcodeValue::Float64Exp
                    | IrOpcodeValue::Float64Expm1
                    | IrOpcodeValue::Float64Log
                    | IrOpcodeValue::Float64Log1p
                    | IrOpcodeValue::Float64Log10
                    | IrOpcodeValue::Float64Log2
                    | IrOpcodeValue::Float64Neg
                    | IrOpcodeValue::Float64RoundDown
                    | IrOpcodeValue::Float64RoundTiesAway
                    | IrOpcodeValue::Float64RoundTiesEven
                    | IrOpcodeValue::Float64RoundTruncate
                    | IrOpcodeValue::Float64RoundUp
                    | IrOpcodeValue::Float64Sin
                    | IrOpcodeValue::Float64Sinh
                    | IrOpcodeValue::Float64Sqrt
                    | IrOpcodeValue::Float64Tan
                    | IrOpcodeValue::Float64Tanh => {
                        self.check_value_input_for_float64_op(node, 0);
                    }
                    IrOpcodeValue::Float64InsertLowWord32 | IrOpcodeValue::Float64InsertHighWord32 => {
                        self.check_value_input_for_float64_op(node, 0);
                        self.check_value_input_for_int32_op(node, 1);
                    }
                    IrOpcodeValue::Int32PairAdd | IrOpcodeValue::Int32PairSub => {
                        let mut j: i32 = 0;
                        while j < node.op().value_input_count() {
                            self.check_value_input_for_int32_op(node, j);
                            j += 1;
                        }
                    }
                    IrOpcodeValue::Parameter | IrOpcodeValue::Projection => {}
                    IrOpcodeValue::AbortCSADcheck => {
                        self.check_value_input_is_tagged(node, 0);
                    }
                    IrOpcodeValue::Load
                    | IrOpcodeValue::UnalignedLoad
                    | IrOpcodeValue::LoadImmutable
                    | IrOpcodeValue::Word32AtomicLoad
                    | IrOpcodeValue::Word32AtomicPairLoad
                    | IrOpcodeValue::Word64AtomicLoad => {
                        self.check_value_input_is_tagged_or_pointer(node, 0);
                        self.check_value_input_representation_is(node, 1, MachineType::PointerRepresentation());
                    }
                    IrOpcodeValue::Word32AtomicPairAdd
                    | IrOpcodeValue::Word32AtomicPairSub
                    | IrOpcodeValue::Word32AtomicPairAnd
                    | IrOpcodeValue::Word32AtomicPairOr
                    | IrOpcodeValue::Word32AtomicPairXor
                    | IrOpcodeValue::Word32AtomicPairStore
                    | IrOpcodeValue::Word32AtomicPairExchange
                    | IrOpcodeValue::Store
                    | IrOpcodeValue::StoreTrustedPointer
                    | IrOpcodeValue::UnalignedStore
                    | IrOpcodeValue::Word32AtomicStore
                    | IrOpcodeValue::Word32AtomicExchange
                    | IrOpcodeValue::Word32AtomicAdd
                    | IrOpcodeValue::Word32AtomicSub
                    | IrOpcodeValue::Word32AtomicAnd
                    | IrOpcodeValue::Word32AtomicOr
                    | IrOpcodeValue::Word32AtomicXor
                    | IrOpcodeValue::Word64AtomicStore
                    | IrOpcodeValue::Word64AtomicExchange
                    | IrOpcodeValue::Word64AtomicAdd
                    | IrOpcodeValue::Word64AtomicSub
                    | IrOpcodeValue::Word64AtomicAnd
                    | IrOpcodeValue::Word64AtomicOr
                    | IrOpcodeValue::Word64AtomicXor => {
                        if matches!(
                            on,
                            IrOpcodeValue::Word32AtomicPairAdd
                                | IrOpcodeValue::Word32AtomicPairSub
                                | IrOpcodeValue::Word32AtomicPairAnd
                                | IrOpcodeValue::Word32AtomicPairOr
                                | IrOpcodeValue::Word32AtomicPairXor
                                | IrOpcodeValue::Word32AtomicPairStore
                                | IrOpcodeValue::Word32AtomicPairExchange
                        ) {
                            self.check_value_input_representation_is(node, 3, MachineRepresentation::Word32);
                        }
                        self.check_value_input_is_tagged_or_pointer(node, 0);
                        self.check_value_input_representation_is(node, 1, MachineType::PointerRepresentation());
                        match self.inferrer.get_representation(node) {
                            MachineRepresentation::Tagged
                            | MachineRepresentation::TaggedPointer
                            | MachineRepresentation::TaggedSigned
                            | MachineRepresentation::TrustedPointer => {
                                if (matches!(node.opcode(), IrOpcodeValue::Store)
                                    && is_any_tagged(store_representation_of(node.op()).representation()))
                                    || (matches!(node.opcode(), IrOpcodeValue::Word32AtomicStore)
                                        && is_any_tagged(atomic_store_parameters_of(node.op()).representation()))
                                {
                                    self.check_value_input_is_compressed_or_tagged(node, 2);
                                } else {
                                    self.check_value_input_is_tagged(node, 2);
                                }
                            }
                            _ => {
                                self.check_value_input_representation_is(
                                    node,
                                    2,
                                    self.inferrer.get_representation(node),
                                );
                            }
                        }
                    }
                    IrOpcodeValue::StorePair => {
                        self.check_value_input_is_tagged_or_pointer(node, 0);
                        self.check_value_input_representation_is(node, 1, MachineType::PointerRepresentation());
                        let check_input = move |rep: MachineRepresentation, input: i32| match rep {
                            MachineRepresentation::Tagged
                            | MachineRepresentation::TaggedPointer
                            | MachineRepresentation::TaggedSigned
                            | MachineRepresentation::TrustedPointer => {
                                self.check_value_input_is_compressed_or_tagged(node, input);
                            }
                            _ => {
                                self.check_value_input_representation_is(node, input, rep);
                            }
                        };
                        let rep = *store_pair_representation_of(node.op());
                        check_ge!(
                            element_size_log2_of(rep.first.representation()),
                            2,
                            c"ElementSizeLog2Of(rep.first.representation()) >= 2"
                        );
                        check_eq!(element_size_log2_of(rep.first.representation()), element_size_log2_of(rep.second.representation()), c"ElementSizeLog2Of(rep.first.representation()) == ElementSizeLog2Of(rep.second.representation())");
                        check_input(rep.first.representation(), 2);
                        check_input(rep.second.representation(), 3);
                    }
                    IrOpcodeValue::Word32AtomicPairCompareExchange
                    | IrOpcodeValue::Word32AtomicCompareExchange
                    | IrOpcodeValue::Word64AtomicCompareExchange => {
                        if on == IrOpcodeValue::Word32AtomicPairCompareExchange {
                            self.check_value_input_representation_is(node, 4, MachineRepresentation::Word32);
                            self.check_value_input_representation_is(node, 5, MachineRepresentation::Word32);
                        }
                        self.check_value_input_is_tagged_or_pointer(node, 0);
                        self.check_value_input_representation_is(node, 1, MachineType::PointerRepresentation());
                        match self.inferrer.get_representation(node) {
                            MachineRepresentation::Tagged
                            | MachineRepresentation::TaggedPointer
                            | MachineRepresentation::TaggedSigned => {
                                self.check_value_input_is_tagged(node, 2);
                                self.check_value_input_is_tagged(node, 3);
                            }
                            _ => {
                                self.check_value_input_representation_is(
                                    node,
                                    2,
                                    self.inferrer.get_representation(node),
                                );
                                self.check_value_input_representation_is(
                                    node,
                                    3,
                                    self.inferrer.get_representation(node),
                                );
                            }
                        }
                    }
                    IrOpcodeValue::Phi => match self.inferrer.get_representation(node) {
                        MachineRepresentation::Tagged | MachineRepresentation::TaggedPointer => {
                            let mut j: i32 = 0;
                            while j < node.op().value_input_count() {
                                self.check_value_input_is_tagged(node, j);
                                j += 1;
                            }
                        }
                        MachineRepresentation::TaggedSigned => {
                            let mut j: i32 = 0;
                            while j < node.op().value_input_count() {
                                self.check_value_input_is_compressed_or_tagged(node, j);
                                j += 1;
                            }
                        }
                        MachineRepresentation::Compressed | MachineRepresentation::CompressedPointer => {
                            let mut j: i32 = 0;
                            while j < node.op().value_input_count() {
                                self.check_value_input_is_compressed_or_tagged(node, j);
                                j += 1;
                            }
                        }
                        MachineRepresentation::Word32 => {
                            let mut j: i32 = 0;
                            while j < node.op().value_input_count() {
                                self.check_value_input_for_int32_op(node, j);
                                j += 1;
                            }
                        }
                        _ => {
                            let mut j: i32 = 0;
                            while j < node.op().value_input_count() {
                                self.check_value_input_representation_is(
                                    node,
                                    j,
                                    self.inferrer.get_representation(node),
                                );
                                j += 1;
                            }
                        }
                    },
                    IrOpcodeValue::Branch | IrOpcodeValue::Switch => {
                        self.check_value_input_for_int32_op(node, 0);
                    }
                    IrOpcodeValue::Return => {
                        // TODO(ishell): enable once the pop count parameter type becomes
                        // MachineType::pointer_representation(). Currently it's int32 or
                        // word-size.
                        // check_value_input_representation_is(
                        //     node, 0, MachineType::pointer_representation());  // Pop count
                        let return_count = self.inferrer.call_descriptor().return_count();
                        for j in 0..return_count {
                            let type_ = self.inferrer.call_descriptor().get_return_type(j);
                            let input_index = (j + 1) as i32;
                            match type_.representation() {
                                MachineRepresentation::Tagged
                                | MachineRepresentation::TaggedPointer
                                | MachineRepresentation::TaggedSigned => {
                                    self.check_value_input_is_tagged(node, input_index);
                                }
                                MachineRepresentation::Word32 => {
                                    self.check_value_input_for_int32_op(node, input_index);
                                }
                                _ => {
                                    self.check_value_input_representation_is(node, input_index, type_.representation());
                                }
                            }
                        }
                    }
                    IrOpcodeValue::SetStackPointer | IrOpcodeValue::StackPointerGreaterThan => {
                        self.check_value_input_representation_is(node, 0, MachineType::PointerRepresentation());
                    }
                    IrOpcodeValue::Throw
                    | IrOpcodeValue::TypedStateValues
                    | IrOpcodeValue::FrameState
                    | IrOpcodeValue::MajorGCForCompilerTesting
                    | IrOpcodeValue::StaticAssert => {}
                    _ => {
                        if node.op().value_input_count() != 0 {
                            rt::object!(str_ = stringstream::construct());
                            print_str(
                                print_operator(
                                    print_str(
                                        print_str(
                                            str_.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                                            c"Node #".p(),
                                        )
                                        .shl_u32(node.id()),
                                        c":".p(),
                                    ),
                                    node.op(),
                                ),
                                c" in the machine graph is not being checked.".p(),
                            );
                            self.print_debug_help(
                                str_.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                                node,
                            );
                            {
                                rt::temp!(t, string);
                                str_.str(t.p());
                                v8_fatal(c"%s".p(), rt::va!(t.live().c_str()))
                            }
                        }
                    }
                }
                i = i.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn is32() -> bool { matches!(MachineType::PointerRepresentation(), MachineRepresentation::Word32) }

    #[inline]
    pub unsafe fn is64() -> bool { matches!(MachineType::PointerRepresentation(), MachineRepresentation::Word64) }

    #[inline]
    pub unsafe fn check_value_input_representation_is(
        &self,
        node: Ptr<Node>,
        index: i32,
        representation: MachineRepresentation,
    ) {
        let input = node.input_at(index);
        let input_representation = self.inferrer.get_representation(input);
        if input_representation != representation {
            rt::object!(str_ = stringstream::construct());
            print_str(
                print_machine_representation(
                    print_str(
                        print_machine_representation(
                            print_str(
                                print_operator(
                                    print_str(
                                        print_str(
                                            print_operator(
                                                print_str(
                                                    print_str(
                                                        str_.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                                                        c"TypeError: node #".p(),
                                                    )
                                                    .shl_u32(node.id()),
                                                    c":".p(),
                                                ),
                                                node.op(),
                                            ),
                                            c" uses node #".p(),
                                        )
                                        .shl_u32(input.id()),
                                        c":".p(),
                                    ),
                                    input.op(),
                                ),
                                c":".p(),
                            ),
                            input_representation,
                        ),
                        c" which doesn't have a ".p(),
                    ),
                    representation,
                ),
                c" representation.".p(),
            );
            self.print_debug_help(str_.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), node);
            {
                rt::temp!(t, string);
                str_.str(t.p());
                v8_fatal(c"%s".p(), rt::va!(t.live().c_str()))
            }
        }
    }

    #[inline]
    pub unsafe fn check_value_input_is_tagged(&self, node: Ptr<Node>, index: i32) {
        let input = node.input_at(index);
        match self.inferrer.get_representation(input) {
            MachineRepresentation::Tagged
            | MachineRepresentation::TaggedPointer
            | MachineRepresentation::TaggedSigned => return,
            _ => {}
        }
        rt::object!(str_ = ostringstream::construct());
        print_str(
            print_operator(
                print_str(
                    print_str(
                        print_operator(
                            print_str(print_str(str_.cast(), c"TypeError: node #".p()).shl_u32(node.id()), c":".p()),
                            node.op(),
                        ),
                        c" uses node #".p(),
                    )
                    .shl_u32(input.id()),
                    c":".p(),
                ),
                input.op(),
            ),
            c" which doesn't have a tagged representation.".p(),
        );
        self.print_debug_help(str_.cast(), node);
        {
            rt::temp!(t, string);
            str_.str(t.p());
            v8_fatal(c"%s".p(), rt::va!(t.live().c_str()))
        }
    }

    #[inline]
    pub unsafe fn check_value_input_is_compressed_or_tagged(&self, node: Ptr<Node>, index: i32) {
        let input = node.input_at(index);
        match self.inferrer.get_representation(input) {
            MachineRepresentation::Compressed
            | MachineRepresentation::CompressedPointer
            | MachineRepresentation::Tagged
            | MachineRepresentation::TaggedPointer
            | MachineRepresentation::TaggedSigned => return,
            _ => {}
        }
        rt::object!(str_ = ostringstream::construct());
        print_str(
            print_operator(
                print_str(
                    print_str(
                        print_operator(
                            print_str(print_str(str_.cast(), c"TypeError: node #".p()).shl_u32(node.id()), c":".p()),
                            node.op(),
                        ),
                        c" uses node #".p(),
                    )
                    .shl_u32(input.id()),
                    c":".p(),
                ),
                input.op(),
            ),
            c" which doesn't have a compressed or tagged representation.".p(),
        );
        self.print_debug_help(str_.cast(), node);
        {
            rt::temp!(t, string);
            str_.str(t.p());
            v8_fatal(c"%s".p(), rt::va!(t.live().c_str()))
        }
    }

    #[inline]
    pub unsafe fn check_value_input_is_compressed_or_tagged_or_int32(&self, node: Ptr<Node>, index: i32) {
        let input = node.input_at(index);
        match self.inferrer.get_representation(input) {
            MachineRepresentation::Compressed | MachineRepresentation::CompressedPointer => return,
            MachineRepresentation::Tagged
            | MachineRepresentation::TaggedPointer
            | MachineRepresentation::TaggedSigned => return,
            MachineRepresentation::Bit
            | MachineRepresentation::Word8
            | MachineRepresentation::Word16
            | MachineRepresentation::Word32 => return,
            _ => {}
        }
        rt::object!(str_ = ostringstream::construct());
        print_str(
            print_operator(
                print_str(
                    print_str(
                        print_operator(
                            print_str(print_str(str_.cast(), c"TypeError: node #".p()).shl_u32(node.id()), c":".p()),
                            node.op(),
                        ),
                        c" uses node #".p(),
                    )
                    .shl_u32(input.id()),
                    c":".p(),
                ),
                input.op(),
            ),
            c" which doesn't have a compressed, tagged, or int32 representation.".p(),
        );
        self.print_debug_help(str_.cast(), node);
        {
            rt::temp!(t, string);
            str_.str(t.p());
            v8_fatal(c"%s".p(), rt::va!(t.live().c_str()))
        }
    }

    #[inline]
    pub unsafe fn check_value_input_is_tagged_or_pointer(&self, node: Ptr<Node>, index: i32) {
        let input = node.input_at(index);
        let rep = self.inferrer.get_representation(input);
        match rep {
            MachineRepresentation::Tagged
            | MachineRepresentation::TaggedPointer
            | MachineRepresentation::TaggedSigned => return,
            MachineRepresentation::Bit
            | MachineRepresentation::Word8
            | MachineRepresentation::Word16
            | MachineRepresentation::Word32 => {
                if Self::is32() {
                    return;
                }
            }
            MachineRepresentation::Word64 => {
                if Self::is64() {
                    return;
                }
            }
            _ => {}
        }
        match node.opcode() {
            IrOpcodeValue::Load
            | IrOpcodeValue::TrappingLoad
            | IrOpcodeValue::LoadTrapOnNull
            | IrOpcodeValue::UnalignedLoad
            | IrOpcodeValue::LoadImmutable => {
                if matches!(rep, MachineRepresentation::Compressed | MachineRepresentation::CompressedPointer) {
                    if index == 0 {
                        return;
                    }
                }
            }
            _ => {}
        }
        if self.inferrer.get_representation(input) != MachineType::PointerRepresentation() {
            rt::object!(str_ = ostringstream::construct());
            print_str(
                print_operator(
                    print_str(
                        print_str(
                            print_operator(
                                print_str(
                                    print_str(str_.cast(), c"TypeError: node #".p()).shl_u32(node.id()),
                                    c":".p(),
                                ),
                                node.op(),
                            ),
                            c" uses node #".p(),
                        )
                        .shl_u32(input.id()),
                        c":".p(),
                    ),
                    input.op(),
                ),
                c" which doesn't have a tagged or pointer representation.".p(),
            );
            self.print_debug_help(str_.cast(), node);
            {
                rt::temp!(t, string);
                str_.str(t.p());
                v8_fatal(c"%s".p(), rt::va!(t.live().c_str()))
            }
        }
    }

    #[inline]
    pub unsafe fn check_value_input_for_int32_op(&self, node: Ptr<Node>, index: i32) {
        let input = node.input_at(index);
        match self.inferrer.get_representation(input) {
            MachineRepresentation::Bit
            | MachineRepresentation::Word8
            | MachineRepresentation::Word16
            | MachineRepresentation::Word32 => return,
            MachineRepresentation::None => {
                rt::object!(str_ = ostringstream::construct());
                print_str(
                    print_operator(
                        print_str(print_str(str_.cast(), c"TypeError: node #".p()).shl_u32(input.id()), c":".p()),
                        input.op(),
                    ),
                    c" is untyped.".p(),
                );
                self.print_debug_help(str_.cast(), node);
                {
                    rt::temp!(t, string);
                    str_.str(t.p());
                    v8_fatal(c"%s".p(), rt::va!(t.live().c_str()))
                }
            }
            _ => {}
        }
        rt::object!(str_ = ostringstream::construct());
        print_str(
            print_operator(
                print_str(
                    print_str(
                        print_operator(
                            print_str(print_str(str_.cast(), c"TypeError: node #".p()).shl_u32(node.id()), c":".p()),
                            node.op(),
                        ),
                        c" uses node #".p(),
                    )
                    .shl_u32(input.id()),
                    c":".p(),
                ),
                input.op(),
            ),
            c" which doesn't have an int32-compatible representation.".p(),
        );
        self.print_debug_help(str_.cast(), node);
        {
            rt::temp!(t, string);
            str_.str(t.p());
            v8_fatal(c"%s".p(), rt::va!(t.live().c_str()))
        }
    }

    #[inline]
    pub unsafe fn check_value_input_for_int64_op(&self, node: Ptr<Node>, index: i32) {
        let input = node.input_at(index);
        let input_representation = self.inferrer.get_representation(input);
        match input_representation {
            MachineRepresentation::Word64 => return,
            MachineRepresentation::None => {
                rt::object!(str_ = ostringstream::construct());
                print_str(
                    print_operator(
                        print_str(print_str(str_.cast(), c"TypeError: node #".p()).shl_u32(input.id()), c":".p()),
                        input.op(),
                    ),
                    c" is untyped.".p(),
                );
                self.print_debug_help(str_.cast(), node);
                {
                    rt::temp!(t, string);
                    str_.str(t.p());
                    v8_fatal(c"%s".p(), rt::va!(t.live().c_str()))
                }
            }
            _ => {}
        }
        rt::object!(str_ = ostringstream::construct());
        print_str(
            print_machine_representation(
                print_str(
                    print_operator(
                        print_str(
                            print_str(
                                print_operator(
                                    print_str(
                                        print_str(str_.cast(), c"TypeError: node #".p()).shl_u32(node.id()),
                                        c":".p(),
                                    ),
                                    node.op(),
                                ),
                                c" uses node #".p(),
                            )
                            .shl_u32(input.id()),
                            c":".p(),
                        ),
                        input.op(),
                    ),
                    c":".p(),
                ),
                input_representation,
            ),
            c" which doesn't have a kWord64 representation.".p(),
        );
        self.print_debug_help(str_.cast(), node);
        {
            rt::temp!(t, string);
            str_.str(t.p());
            v8_fatal(c"%s".p(), rt::va!(t.live().c_str()))
        }
    }

    #[inline]
    pub unsafe fn check_value_input_for_float32_op(&self, node: Ptr<Node>, index: i32) {
        let input = node.input_at(index);
        if matches!(self.inferrer.get_representation(input), MachineRepresentation::Float32) {
            return;
        }
        rt::object!(str_ = ostringstream::construct());
        print_str(
            print_operator(
                print_str(
                    print_str(
                        print_operator(
                            print_str(print_str(str_.cast(), c"TypeError: node #".p()).shl_u32(node.id()), c":".p()),
                            node.op(),
                        ),
                        c" uses node #".p(),
                    )
                    .shl_u32(input.id()),
                    c":".p(),
                ),
                input.op(),
            ),
            c" which doesn't have a kFloat32 representation.".p(),
        );
        self.print_debug_help(str_.cast(), node);
        {
            rt::temp!(t, string);
            str_.str(t.p());
            v8_fatal(c"%s".p(), rt::va!(t.live().c_str()))
        }
    }

    #[inline]
    pub unsafe fn check_value_input_for_float64_op(&self, node: Ptr<Node>, index: i32) {
        let input = node.input_at(index);
        if matches!(self.inferrer.get_representation(input), MachineRepresentation::Float64) {
            return;
        }
        rt::object!(str_ = ostringstream::construct());
        print_str(
            print_operator(
                print_str(
                    print_str(
                        print_operator(
                            print_str(print_str(str_.cast(), c"TypeError: node #".p()).shl_u32(node.id()), c":".p()),
                            node.op(),
                        ),
                        c" uses node #".p(),
                    )
                    .shl_u32(input.id()),
                    c":".p(),
                ),
                input.op(),
            ),
            c" which doesn't have a kFloat64 representation.".p(),
        );
        self.print_debug_help(str_.cast(), node);
        {
            rt::temp!(t, string);
            str_.str(t.p());
            v8_fatal(c"%s".p(), rt::va!(t.live().c_str()))
        }
    }

    #[inline]
    pub unsafe fn check_call_inputs(&self, node: Ptr<Node>) {
        let call_descriptor = call_descriptor_of(node.op());
        rt::object!(str_ = ostringstream::construct());
        let mut should_log_error = false;
        let mut i: usize = 0;
        while i < call_descriptor.input_count() {
            let input = node.input_at(i as i32);
            let input_type = self.inferrer.get_representation(input);
            let expected_input_type = call_descriptor.get_input_type(i).representation();
            if !self.is_compatible(expected_input_type, input_type) {
                if !should_log_error {
                    should_log_error = true;
                    print_str(
                        print_operator(
                            print_str(print_str(str_.cast(), c"TypeError: node #".p()).shl_u32(node.id()), c":".p()),
                            node.op(),
                        ),
                        c" has wrong type for:".p(),
                    )
                    .shl(Some(endl_plain));
                } else {
                    str_.cast::<ostream>().shl(Some(endl_plain));
                }
                print_str(
                    print_machine_representation(
                        print_str(
                            print_machine_representation(
                                print_str(
                                    print_operator(
                                        print_str(
                                            print_str(print_str(str_.cast(), c" * input ".p()).shl_usize(i), c" (".p())
                                                .shl_u32(input.id()),
                                            c":".p(),
                                        ),
                                        input.op(),
                                    ),
                                    c") has a ".p(),
                                ),
                                input_type,
                            ),
                            c" representation (expected: ".p(),
                        ),
                        expected_input_type,
                    ),
                    c").".p(),
                );
            }
            i += 1;
        }
        if should_log_error {
            self.print_debug_help(str_.cast(), node);
            {
                rt::temp!(t, string);
                str_.str(t.p());
                v8_fatal(c"%s".p(), rt::va!(t.live().c_str()))
            }
        }
    }

    #[inline]
    pub unsafe fn is_compatible(&self, expected: MachineRepresentation, actual: MachineRepresentation) -> bool {
        match expected {
            MachineRepresentation::Tagged => is_any_tagged(actual),
            MachineRepresentation::Compressed => is_any_compressed(actual),
            MachineRepresentation::MapWord
            | MachineRepresentation::TaggedSigned
            | MachineRepresentation::TaggedPointer => {
                // TODO(turbofan): At the moment, the machine graph doesn't contain
                // reliable information if a node is TaggedSigned, TaggedPointer or
                // Tagged, and often this is context-dependent. We should at least
                // check for obvious violations: TaggedSigned where we expect
                // TaggedPointer and the other way around, but at the moment, this
                // happens in dead code.
                is_any_tagged(actual)
            }
            MachineRepresentation::CompressedPointer
            | MachineRepresentation::ProtectedPointer
            | MachineRepresentation::TrustedPointer
            | MachineRepresentation::SandboxedPointer
            | MachineRepresentation::Float16RawBits
            | MachineRepresentation::Float16
            | MachineRepresentation::Float32
            | MachineRepresentation::Float64
            | MachineRepresentation::Simd128
            | MachineRepresentation::Simd256
            | MachineRepresentation::Bit
            | MachineRepresentation::Word8
            | MachineRepresentation::Word16
            | MachineRepresentation::Word64 => expected == actual,
            MachineRepresentation::Word32 => matches!(
                actual,
                MachineRepresentation::Bit
                    | MachineRepresentation::Word8
                    | MachineRepresentation::Word16
                    | MachineRepresentation::Word32
            ),
            MachineRepresentation::None => unreachable!(),
        }
    }

    #[inline]
    pub unsafe fn print_debug_help(&self, out: Ptr<ostream>, node: Ptr<Node>) {}
}

impl MachineGraphVerifier {
    pub unsafe fn run(
        graph: Ptr<TFGraph>,
        schedule: Ptr<Schedule>,
        linkage: Ptr<Linkage>,
        is_stub: bool,
        name: Ptr<i8>,
        temp_zone: Ptr<Zone>,
    ) {
        let mut representation_inferrer = MachineRepresentationInferrer::new(schedule, graph, linkage, temp_zone);
        let checker = MachineRepresentationChecker::new(schedule, representation_inferrer.p(), is_stub, name);
        checker.run();
    }
}
