// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/machine-graph-verifier.cc, src/compiler/machine-graph-verifier.h

use crate::lib::ostream::{basic_ostream, print_str};
use crate::lib::sstream::{basic_ostringstream, basic_stringstream};
use crate::lib::string::basic_string;
use crate::src::base::logging::{check_eq, check_ge, fatal, fatal_2, unreachable, v8_fatal};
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
use crate::src::compiler::operator::{Operator, print_operator};
use crate::src::compiler::schedule::{BasicBlock, Schedule};
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::copies::base::logging::cmp_eq_impl_machine_representation;
use crate::src::copies::lib::ostream::endl;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;
use rt::offset_of;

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
    pub schedule: *const Schedule,
    pub linkage: *const Linkage,
    pub representation_vector: ZoneVector<MachineRepresentation>,
    pub current_block: *mut BasicBlock,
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
            schedule,
            linkage: linkage,
            representation_vector: ZoneVector::<MachineRepresentation>::with_size_and_def_2(
                TFGraph::node_count(graph),
                MachineRepresentation::None,
                zone,
            ),
            current_block: std::ptr::null_mut::<BasicBlock>(),
        };
        Self::run(&raw mut this);
        this
    }

    #[inline]
    pub unsafe fn call_descriptor(this: *const Self) -> *mut CallDescriptor {
        Linkage::get_incoming_descriptor((*this).linkage)
    }

    #[inline]
    pub unsafe fn get_representation(this: *const Self, node: *const Node) -> MachineRepresentation {
        *ZoneVector::<MachineRepresentation>::at_const(
            &raw const (*this).representation_vector,
            Node::id(node) as usize,
        )
    }

    #[inline]
    pub unsafe fn promote_representation(this: *mut Self, rep: MachineRepresentation) -> MachineRepresentation {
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
    pub unsafe fn run(this: *mut Self) {
        let blocks = Schedule::all_blocks((*this).schedule);
        for block in rt::values(
            ZoneVector::<*mut BasicBlock>::begin_const(blocks),
            ZoneVector::<*mut BasicBlock>::end_const(blocks),
        ) {
            (*this).current_block = block;
            let mut i: usize = 0;
            while i <= BasicBlock::node_count(block) {
                let node = if i < BasicBlock::node_count(block) {
                    BasicBlock::node_at(block, i)
                } else {
                    BasicBlock::control_input(block)
                } as *const Node;
                if node.is_null() {
                    break;
                }
                match Node::opcode(node) {
                    IrOpcodeValue::Parameter => {
                        *ZoneVector::<MachineRepresentation>::index(
                            &raw mut (*this).representation_vector,
                            Node::id(node) as usize,
                        ) = Linkage::get_parameter_type((*this).linkage, parameter_index_of(Node::op(node)))
                            .representation();
                    }
                    IrOpcodeValue::Return => {
                        *ZoneVector::<MachineRepresentation>::index(
                            &raw mut (*this).representation_vector,
                            Node::id(node) as usize,
                        ) = Self::promote_representation(
                            this,
                            Linkage::get_return_type((*this).linkage, 0).representation(),
                        );
                    }
                    IrOpcodeValue::Projection => {
                        *ZoneVector::<MachineRepresentation>::index(
                            &raw mut (*this).representation_vector,
                            Node::id(node) as usize,
                        ) = NodeProperties::get_projection_type(node);
                    }
                    IrOpcodeValue::TypedStateValues => {
                        *ZoneVector::<MachineRepresentation>::index(
                            &raw mut (*this).representation_vector,
                            Node::id(node) as usize,
                        ) = MachineRepresentation::None;
                    }
                    IrOpcodeValue::Word32AtomicLoad | IrOpcodeValue::Word64AtomicLoad => {
                        *ZoneVector::<MachineRepresentation>::index(
                            &raw mut (*this).representation_vector,
                            Node::id(node) as usize,
                        ) = Self::promote_representation(
                            this,
                            atomic_load_parameters_of(Node::op(node)).representation().representation(),
                        );
                    }
                    IrOpcodeValue::Load
                    | IrOpcodeValue::LoadImmutable
                    | IrOpcodeValue::TrappingLoad
                    | IrOpcodeValue::LoadTrapOnNull => {
                        *ZoneVector::<MachineRepresentation>::index(
                            &raw mut (*this).representation_vector,
                            Node::id(node) as usize,
                        ) = Self::promote_representation(this, load_representation_of(Node::op(node)).representation());
                    }
                    IrOpcodeValue::LoadFramePointer
                    | IrOpcodeValue::LoadParentFramePointer
                    | IrOpcodeValue::StackSlot
                    | IrOpcodeValue::LoadRootRegister
                    | IrOpcodeValue::LoadStackPointer => {
                        *ZoneVector::<MachineRepresentation>::index(
                            &raw mut (*this).representation_vector,
                            Node::id(node) as usize,
                        ) = MachineType::PointerRepresentation();
                    }
                    IrOpcodeValue::UnalignedLoad => {
                        *ZoneVector::<MachineRepresentation>::index(
                            &raw mut (*this).representation_vector,
                            Node::id(node) as usize,
                        ) = Self::promote_representation(this, load_representation_of(Node::op(node)).representation());
                    }
                    IrOpcodeValue::Phi => {
                        *ZoneVector::<MachineRepresentation>::index(
                            &raw mut (*this).representation_vector,
                            Node::id(node) as usize,
                        ) = phi_representation_of(Node::op(node));
                    }
                    IrOpcodeValue::Call => {
                        let call_descriptor = call_descriptor_of(Node::op(node));
                        if CallDescriptor::return_count(call_descriptor) > 0 {
                            *ZoneVector::<MachineRepresentation>::index(
                                &raw mut (*this).representation_vector,
                                Node::id(node) as usize,
                            ) = CallDescriptor::get_return_type(call_descriptor, 0).representation();
                        } else {
                            *ZoneVector::<MachineRepresentation>::index(
                                &raw mut (*this).representation_vector,
                                Node::id(node) as usize,
                            ) = MachineRepresentation::Tagged;
                        }
                    }
                    IrOpcodeValue::Word32AtomicStore | IrOpcodeValue::Word64AtomicStore => {
                        *ZoneVector::<MachineRepresentation>::index(
                            &raw mut (*this).representation_vector,
                            Node::id(node) as usize,
                        ) = Self::promote_representation(
                            this,
                            (*atomic_store_parameters_of(Node::op(node))).representation(),
                        );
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
                        *ZoneVector::<MachineRepresentation>::index(
                            &raw mut (*this).representation_vector,
                            Node::id(node) as usize,
                        ) = MachineRepresentation::Word32;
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
                        *ZoneVector::<MachineRepresentation>::index(
                            &raw mut (*this).representation_vector,
                            Node::id(node) as usize,
                        ) = Self::promote_representation(this, atomic_op_type(Node::op(node)).representation());
                    }
                    IrOpcodeValue::Store
                    | IrOpcodeValue::TrappingStore
                    | IrOpcodeValue::StoreTrapOnNull
                    | IrOpcodeValue::StoreTrustedPointer => {
                        *ZoneVector::<MachineRepresentation>::index(
                            &raw mut (*this).representation_vector,
                            Node::id(node) as usize,
                        ) = Self::promote_representation(
                            this,
                            (*store_representation_of(Node::op(node))).representation(),
                        );
                    }
                    IrOpcodeValue::UnalignedStore => {
                        *ZoneVector::<MachineRepresentation>::index(
                            &raw mut (*this).representation_vector,
                            Node::id(node) as usize,
                        ) = Self::promote_representation(this, *unaligned_store_representation_of(Node::op(node)));
                    }
                    IrOpcodeValue::HeapConstant => {
                        *ZoneVector::<MachineRepresentation>::index(
                            &raw mut (*this).representation_vector,
                            Node::id(node) as usize,
                        ) = MachineRepresentation::TaggedPointer;
                    }
                    IrOpcodeValue::NumberConstant
                    | IrOpcodeValue::ChangeBitToTagged
                    | IrOpcodeValue::IfException
                    | IrOpcodeValue::OsrValue
                    | IrOpcodeValue::ChangeInt32ToTagged
                    | IrOpcodeValue::ChangeUint32ToTagged
                    | IrOpcodeValue::BitcastWordToTagged
                    | IrOpcodeValue::TaggedIndexConstant => {
                        *ZoneVector::<MachineRepresentation>::index(
                            &raw mut (*this).representation_vector,
                            Node::id(node) as usize,
                        ) = MachineRepresentation::Tagged;
                    }
                    IrOpcodeValue::CompressedHeapConstant => {
                        *ZoneVector::<MachineRepresentation>::index(
                            &raw mut (*this).representation_vector,
                            Node::id(node) as usize,
                        ) = MachineRepresentation::CompressedPointer;
                    }
                    IrOpcodeValue::ExternalConstant => {
                        *ZoneVector::<MachineRepresentation>::index(
                            &raw mut (*this).representation_vector,
                            Node::id(node) as usize,
                        ) = MachineType::PointerRepresentation();
                    }
                    IrOpcodeValue::BitcastTaggedToWord | IrOpcodeValue::BitcastTaggedToWordForTagAndSmiBits => {
                        *ZoneVector::<MachineRepresentation>::index(
                            &raw mut (*this).representation_vector,
                            Node::id(node) as usize,
                        ) = MachineType::PointerRepresentation();
                    }
                    IrOpcodeValue::BitcastWordToTaggedSigned => {
                        *ZoneVector::<MachineRepresentation>::index(
                            &raw mut (*this).representation_vector,
                            Node::id(node) as usize,
                        ) = MachineRepresentation::TaggedSigned;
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
                        *ZoneVector::<MachineRepresentation>::index(
                            &raw mut (*this).representation_vector,
                            Node::id(node) as usize,
                        ) = MachineRepresentation::Bit;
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
                        *ZoneVector::<MachineRepresentation>::index(
                            &raw mut (*this).representation_vector,
                            Node::id(node) as usize,
                        ) = MachineRepresentation::Word32;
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
                        *ZoneVector::<MachineRepresentation>::index(
                            &raw mut (*this).representation_vector,
                            Node::id(node) as usize,
                        ) = MachineRepresentation::Word64;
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
                        *ZoneVector::<MachineRepresentation>::index(
                            &raw mut (*this).representation_vector,
                            Node::id(node) as usize,
                        ) = MachineRepresentation::Float32;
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
                        *ZoneVector::<MachineRepresentation>::index(
                            &raw mut (*this).representation_vector,
                            Node::id(node) as usize,
                        ) = MachineRepresentation::Float64;
                    }
                    IrOpcodeValue::I32x4ReplaceLane
                    | IrOpcodeValue::I32x4Splat
                    | IrOpcodeValue::I8x16Splat
                    | IrOpcodeValue::I8x16Eq => {
                        *ZoneVector::<MachineRepresentation>::index(
                            &raw mut (*this).representation_vector,
                            Node::id(node) as usize,
                        ) = MachineRepresentation::Simd128;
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
    pub schedule: *const Schedule,
    pub inferrer: *const MachineRepresentationInferrer,
    pub is_stub: bool,
    pub name: *const i8,
    pub current_block: *mut BasicBlock,
}

impl MachineRepresentationChecker {
    #[inline]
    pub unsafe fn new(
        schedule: *const Schedule,
        inferrer: *const MachineRepresentationInferrer,
        is_stub: bool,
        name: *const i8,
    ) -> Self {
        Self { schedule, inferrer, is_stub, name, current_block: std::ptr::null_mut::<BasicBlock>() }
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        let blocks = Schedule::all_blocks((*this).schedule);
        for block in rt::values(
            ZoneVector::<*mut BasicBlock>::begin_const(blocks),
            ZoneVector::<*mut BasicBlock>::end_const(blocks),
        ) {
            (*this).current_block = block;
            let mut i: usize = 0;
            while i <= BasicBlock::node_count(block) {
                let mut node = if i < BasicBlock::node_count(block) {
                    BasicBlock::node_at(block, i)
                } else {
                    BasicBlock::control_input(block)
                } as *const Node;
                if node.is_null() {
                    break;
                }
                let on = Node::opcode(node);
                match on {
                    IrOpcodeValue::Call | IrOpcodeValue::TailCall => {
                        Self::check_call_inputs(this, node);
                    }
                    IrOpcodeValue::ChangeBitToTagged => {
                        let _cmp = cmp_eq_impl_machine_representation(
                            MachineRepresentation::Bit,
                            MachineRepresentationInferrer::get_representation(
                                (*this).inferrer,
                                Node::input_at(node, 0),
                            ),
                        );
                        rt::check!(
                            _cmp,
                            v8_fatal,
                            c"MachineRepresentation::kBit == inferrer_->GetRepresentation(node->InputAt(0))"
                        );
                    }
                    IrOpcodeValue::ChangeTaggedToBit => {
                        let _cmp = cmp_eq_impl_machine_representation(
                            MachineRepresentation::Tagged,
                            MachineRepresentationInferrer::get_representation(
                                (*this).inferrer,
                                Node::input_at(node, 0),
                            ),
                        );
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
                        Self::check_value_input_for_int64_op(this, node, 0);
                    }
                    IrOpcodeValue::BitcastWordToTagged | IrOpcodeValue::BitcastWordToTaggedSigned => {
                        Self::check_value_input_representation_is(this, node, 0, MachineType::PointerRepresentation());
                    }
                    IrOpcodeValue::BitcastTaggedToWord | IrOpcodeValue::BitcastTaggedToWordForTagAndSmiBits => {
                        Self::check_value_input_is_compressed_or_tagged(this, node, 0);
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
                        Self::check_value_input_for_float64_op(this, node, 0);
                    }
                    IrOpcodeValue::Word64Equal => {
                        if Self::is64() && !true {
                            Self::check_value_input_is_tagged_or_pointer(this, node, 0);
                            Self::check_value_input_is_tagged_or_pointer(this, node, 1);
                            if !(*this).is_stub {
                                Self::check_value_input_representation_is(
                                    this,
                                    node,
                                    1,
                                    MachineRepresentationInferrer::get_representation(
                                        (*this).inferrer,
                                        Node::input_at(node, 0),
                                    ),
                                );
                            }
                        } else {
                            Self::check_value_input_for_int64_op(this, node, 0);
                            Self::check_value_input_for_int64_op(this, node, 1);
                        }
                    }
                    IrOpcodeValue::Int64LessThan
                    | IrOpcodeValue::Int64LessThanOrEqual
                    | IrOpcodeValue::Uint64LessThan
                    | IrOpcodeValue::Uint64LessThanOrEqual => {
                        Self::check_value_input_for_int64_op(this, node, 0);
                        Self::check_value_input_for_int64_op(this, node, 1);
                    }
                    IrOpcodeValue::I32x4ExtractLane
                    | IrOpcodeValue::I16x8ExtractLaneU
                    | IrOpcodeValue::I16x8ExtractLaneS
                    | IrOpcodeValue::I8x16BitMask
                    | IrOpcodeValue::I8x16ExtractLaneU
                    | IrOpcodeValue::I8x16ExtractLaneS => {
                        Self::check_value_input_representation_is(this, node, 0, MachineRepresentation::Simd128);
                    }
                    IrOpcodeValue::I32x4ReplaceLane => {
                        Self::check_value_input_representation_is(this, node, 0, MachineRepresentation::Simd128);
                        Self::check_value_input_for_int32_op(this, node, 1);
                    }
                    IrOpcodeValue::I32x4Splat | IrOpcodeValue::I8x16Splat => {
                        Self::check_value_input_for_int32_op(this, node, 0);
                    }
                    IrOpcodeValue::I8x16Eq => {
                        Self::check_value_input_representation_is(this, node, 0, MachineRepresentation::Simd128);
                        Self::check_value_input_representation_is(this, node, 1, MachineRepresentation::Simd128);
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
                        Self::check_value_input_for_int32_op(this, node, 0);
                    }
                    // Allow tagged pointers to be compared directly, and range checked.
                    IrOpcodeValue::Word32Equal
                    | IrOpcodeValue::Uint32LessThan
                    | IrOpcodeValue::Uint32LessThanOrEqual => {
                        if Self::is32() {
                            Self::check_value_input_is_tagged_or_pointer(this, node, 0);
                            Self::check_value_input_is_tagged_or_pointer(this, node, 1);
                            if !(*this).is_stub {
                                Self::check_value_input_representation_is(
                                    this,
                                    node,
                                    1,
                                    MachineRepresentationInferrer::get_representation(
                                        (*this).inferrer,
                                        Node::input_at(node, 0),
                                    ),
                                );
                            }
                        } else {
                            Self::check_value_input_is_compressed_or_tagged_or_int32(this, node, 0);
                            Self::check_value_input_is_compressed_or_tagged_or_int32(this, node, 1);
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
                        Self::check_value_input_for_int32_op(this, node, 0);
                        Self::check_value_input_for_int32_op(this, node, 1);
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
                        Self::check_value_input_for_int64_op(this, node, 0);
                        Self::check_value_input_for_int64_op(this, node, 1);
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
                        Self::check_value_input_for_float32_op(this, node, 0);
                        Self::check_value_input_for_float32_op(this, node, 1);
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
                        Self::check_value_input_for_float32_op(this, node, 0);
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
                        Self::check_value_input_for_float64_op(this, node, 0);
                        Self::check_value_input_for_float64_op(this, node, 1);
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
                        Self::check_value_input_for_float64_op(this, node, 0);
                    }
                    IrOpcodeValue::Float64InsertLowWord32 | IrOpcodeValue::Float64InsertHighWord32 => {
                        Self::check_value_input_for_float64_op(this, node, 0);
                        Self::check_value_input_for_int32_op(this, node, 1);
                    }
                    IrOpcodeValue::Int32PairAdd | IrOpcodeValue::Int32PairSub => {
                        let mut j: i32 = 0;
                        while j < Operator::value_input_count(Node::op(node)) {
                            Self::check_value_input_for_int32_op(this, node, j);
                            j += 1;
                        }
                    }
                    IrOpcodeValue::Parameter | IrOpcodeValue::Projection => {}
                    IrOpcodeValue::AbortCSADcheck => {
                        Self::check_value_input_is_tagged(this, node, 0);
                    }
                    IrOpcodeValue::Load
                    | IrOpcodeValue::UnalignedLoad
                    | IrOpcodeValue::LoadImmutable
                    | IrOpcodeValue::Word32AtomicLoad
                    | IrOpcodeValue::Word32AtomicPairLoad
                    | IrOpcodeValue::Word64AtomicLoad => {
                        Self::check_value_input_is_tagged_or_pointer(this, node, 0);
                        Self::check_value_input_representation_is(this, node, 1, MachineType::PointerRepresentation());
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
                            Self::check_value_input_representation_is(this, node, 3, MachineRepresentation::Word32);
                        }
                        Self::check_value_input_is_tagged_or_pointer(this, node, 0);
                        Self::check_value_input_representation_is(this, node, 1, MachineType::PointerRepresentation());
                        match MachineRepresentationInferrer::get_representation((*this).inferrer, node) {
                            MachineRepresentation::Tagged
                            | MachineRepresentation::TaggedPointer
                            | MachineRepresentation::TaggedSigned
                            | MachineRepresentation::TrustedPointer => {
                                if (matches!(Node::opcode(node), IrOpcodeValue::Store)
                                    && is_any_tagged((*store_representation_of(Node::op(node))).representation()))
                                    || (matches!(Node::opcode(node), IrOpcodeValue::Word32AtomicStore)
                                        && is_any_tagged(
                                            (*atomic_store_parameters_of(Node::op(node))).representation(),
                                        ))
                                {
                                    Self::check_value_input_is_compressed_or_tagged(this, node, 2);
                                } else {
                                    Self::check_value_input_is_tagged(this, node, 2);
                                }
                            }
                            _ => {
                                Self::check_value_input_representation_is(
                                    this,
                                    node,
                                    2,
                                    MachineRepresentationInferrer::get_representation((*this).inferrer, node),
                                );
                            }
                        }
                    }
                    IrOpcodeValue::StorePair => {
                        Self::check_value_input_is_tagged_or_pointer(this, node, 0);
                        Self::check_value_input_representation_is(this, node, 1, MachineType::PointerRepresentation());
                        let check_input = MachineRepresentationCheckerRunClosure { this_: this, node: &raw mut node };
                        let rep = *store_pair_representation_of(Node::op(node));
                        check_ge!(
                            element_size_log2_of(rep.base.first.representation()),
                            2,
                            c"ElementSizeLog2Of(rep.first.representation()) >= 2"
                        );
                        check_eq!(element_size_log2_of(rep.base.first.representation()), element_size_log2_of(rep.base.second.representation()), c"ElementSizeLog2Of(rep.first.representation()) == ElementSizeLog2Of(rep.second.representation())");
                        MachineRepresentationCheckerRunClosure::call(
                            &raw const check_input,
                            rep.base.first.representation(),
                            2,
                        );
                        MachineRepresentationCheckerRunClosure::call(
                            &raw const check_input,
                            rep.base.second.representation(),
                            3,
                        );
                    }
                    IrOpcodeValue::Word32AtomicPairCompareExchange
                    | IrOpcodeValue::Word32AtomicCompareExchange
                    | IrOpcodeValue::Word64AtomicCompareExchange => {
                        if on == IrOpcodeValue::Word32AtomicPairCompareExchange {
                            Self::check_value_input_representation_is(this, node, 4, MachineRepresentation::Word32);
                            Self::check_value_input_representation_is(this, node, 5, MachineRepresentation::Word32);
                        }
                        Self::check_value_input_is_tagged_or_pointer(this, node, 0);
                        Self::check_value_input_representation_is(this, node, 1, MachineType::PointerRepresentation());
                        match MachineRepresentationInferrer::get_representation((*this).inferrer, node) {
                            MachineRepresentation::Tagged
                            | MachineRepresentation::TaggedPointer
                            | MachineRepresentation::TaggedSigned => {
                                Self::check_value_input_is_tagged(this, node, 2);
                                Self::check_value_input_is_tagged(this, node, 3);
                            }
                            _ => {
                                Self::check_value_input_representation_is(
                                    this,
                                    node,
                                    2,
                                    MachineRepresentationInferrer::get_representation((*this).inferrer, node),
                                );
                                Self::check_value_input_representation_is(
                                    this,
                                    node,
                                    3,
                                    MachineRepresentationInferrer::get_representation((*this).inferrer, node),
                                );
                            }
                        }
                    }
                    IrOpcodeValue::Phi => {
                        match MachineRepresentationInferrer::get_representation((*this).inferrer, node) {
                            MachineRepresentation::Tagged | MachineRepresentation::TaggedPointer => {
                                let mut j: i32 = 0;
                                while j < Operator::value_input_count(Node::op(node)) {
                                    Self::check_value_input_is_tagged(this, node, j);
                                    j += 1;
                                }
                            }
                            MachineRepresentation::TaggedSigned => {
                                let mut j: i32 = 0;
                                while j < Operator::value_input_count(Node::op(node)) {
                                    Self::check_value_input_is_compressed_or_tagged(this, node, j);
                                    j += 1;
                                }
                            }
                            MachineRepresentation::Compressed | MachineRepresentation::CompressedPointer => {
                                let mut j: i32 = 0;
                                while j < Operator::value_input_count(Node::op(node)) {
                                    Self::check_value_input_is_compressed_or_tagged(this, node, j);
                                    j += 1;
                                }
                            }
                            MachineRepresentation::Word32 => {
                                let mut j: i32 = 0;
                                while j < Operator::value_input_count(Node::op(node)) {
                                    Self::check_value_input_for_int32_op(this, node, j);
                                    j += 1;
                                }
                            }
                            _ => {
                                let mut j: i32 = 0;
                                while j < Operator::value_input_count(Node::op(node)) {
                                    Self::check_value_input_representation_is(
                                        this,
                                        node,
                                        j,
                                        MachineRepresentationInferrer::get_representation((*this).inferrer, node),
                                    );
                                    j += 1;
                                }
                            }
                        }
                    }
                    IrOpcodeValue::Branch | IrOpcodeValue::Switch => {
                        Self::check_value_input_for_int32_op(this, node, 0);
                    }
                    IrOpcodeValue::Return => {
                        // TODO(ishell): enable once the pop count parameter type becomes
                        // MachineType::pointer_representation(). Currently it's int32 or
                        // word-size.
                        // check_value_input_representation_is(
                        //     node, 0, MachineType::pointer_representation());  // Pop count
                        let return_count = CallDescriptor::return_count(
                            MachineRepresentationInferrer::call_descriptor((*this).inferrer),
                        );
                        for j in 0..return_count {
                            let type_ = CallDescriptor::get_return_type(
                                MachineRepresentationInferrer::call_descriptor((*this).inferrer),
                                j,
                            );
                            let input_index = (j + 1) as i32;
                            match type_.representation() {
                                MachineRepresentation::Tagged
                                | MachineRepresentation::TaggedPointer
                                | MachineRepresentation::TaggedSigned => {
                                    Self::check_value_input_is_tagged(this, node, input_index);
                                }
                                MachineRepresentation::Word32 => {
                                    Self::check_value_input_for_int32_op(this, node, input_index);
                                }
                                _ => {
                                    Self::check_value_input_representation_is(
                                        this,
                                        node,
                                        input_index,
                                        type_.representation(),
                                    );
                                }
                            }
                        }
                    }
                    IrOpcodeValue::SetStackPointer | IrOpcodeValue::StackPointerGreaterThan => {
                        Self::check_value_input_representation_is(this, node, 0, MachineType::PointerRepresentation());
                    }
                    IrOpcodeValue::Throw
                    | IrOpcodeValue::TypedStateValues
                    | IrOpcodeValue::FrameState
                    | IrOpcodeValue::MajorGCForCompilerTesting
                    | IrOpcodeValue::StaticAssert => {}
                    _ => {
                        if Operator::value_input_count(Node::op(node)) != 0 {
                            rt::object!(str_ = basic_stringstream::construct());
                            print_str(
                                print_operator(
                                    print_str(
                                        basic_ostream::shl_u32(
                                            print_str(
                                                (str_ as *mut u8).add(offset_of!(basic_stringstream, vptr_16))
                                                    as *mut basic_ostream,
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
                            Self::print_debug_help(
                                this,
                                (str_ as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                                node,
                            );
                            fatal_2!(
                                t,
                                c"%s".as_ptr(),
                                <basic_string<i8>>::c_str({
                                    basic_stringstream::str(t.p(), str_);
                                    t.live()
                                })
                            );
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
pub struct MachineRepresentationCheckerRunClosure {
    pub this_: *mut MachineRepresentationChecker,
    pub node: *mut *const Node,
}

impl MachineRepresentationCheckerRunClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, rep: MachineRepresentation, input: i32) {
        match rep {
            MachineRepresentation::Tagged
            | MachineRepresentation::TaggedPointer
            | MachineRepresentation::TaggedSigned
            | MachineRepresentation::TrustedPointer => {
                MachineRepresentationChecker::check_value_input_is_compressed_or_tagged(
                    (*this).this_,
                    *(*this).node,
                    input,
                );
            }
            _ => {
                MachineRepresentationChecker::check_value_input_representation_is(
                    (*this).this_,
                    *(*this).node,
                    input,
                    rep,
                );
            }
        }
    }
}

impl MachineRepresentationChecker {
    #[inline]
    pub unsafe fn is32() -> bool { matches!(MachineType::PointerRepresentation(), MachineRepresentation::Word32) }

    #[inline]
    pub unsafe fn is64() -> bool { matches!(MachineType::PointerRepresentation(), MachineRepresentation::Word64) }

    #[inline]
    pub unsafe fn check_value_input_representation_is(
        this: *mut Self,
        node: *const Node,
        index: i32,
        representation: MachineRepresentation,
    ) {
        let input = Node::input_at(node, index) as *const Node;
        let input_representation = MachineRepresentationInferrer::get_representation((*this).inferrer, input);
        if input_representation != representation {
            rt::object!(str_ = basic_stringstream::construct());
            print_str(
                print_machine_representation(
                    print_str(
                        print_machine_representation(
                            print_str(
                                print_operator(
                                    print_str(
                                        basic_ostream::shl_u32(
                                            print_str(
                                                print_operator(
                                                    print_str(
                                                        basic_ostream::shl_u32(
                                                            print_str(
                                                                (str_ as *mut u8)
                                                                    .add(offset_of!(basic_stringstream, vptr_16))
                                                                    as *mut basic_ostream,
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
            Self::print_debug_help(
                this,
                (str_ as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                node,
            );
            fatal_2!(
                t,
                c"%s".as_ptr(),
                <basic_string<i8>>::c_str({
                    basic_stringstream::str(t.p(), str_);
                    t.live()
                })
            );
        }
    }

    #[inline]
    pub unsafe fn check_value_input_is_tagged(this: *mut Self, node: *const Node, index: i32) {
        let input = Node::input_at(node, index) as *const Node;
        match MachineRepresentationInferrer::get_representation((*this).inferrer, input) {
            MachineRepresentation::Tagged
            | MachineRepresentation::TaggedPointer
            | MachineRepresentation::TaggedSigned => return,
            _ => {}
        }
        rt::object!(str_ = basic_ostringstream::construct());
        print_str(
            print_operator(
                print_str(
                    basic_ostream::shl_u32(
                        print_str(
                            print_operator(
                                print_str(
                                    basic_ostream::shl_u32(
                                        print_str(str_ as *mut basic_ostream, c"TypeError: node #".as_ptr()),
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
        Self::print_debug_help(this, str_ as *mut basic_ostream, node);
        {
            rt::temp!(t, basic_string<i8>);
            fatal!(
                c"%s".as_ptr(),
                <basic_string<i8>>::c_str({
                    basic_ostringstream::str(t.p(), str_);
                    t.live()
                })
            )
        }
    }

    #[inline]
    pub unsafe fn check_value_input_is_compressed_or_tagged(this: *mut Self, node: *const Node, index: i32) {
        let input = Node::input_at(node, index) as *const Node;
        match MachineRepresentationInferrer::get_representation((*this).inferrer, input) {
            MachineRepresentation::Compressed
            | MachineRepresentation::CompressedPointer
            | MachineRepresentation::Tagged
            | MachineRepresentation::TaggedPointer
            | MachineRepresentation::TaggedSigned => return,
            _ => {}
        }
        rt::object!(str_ = basic_ostringstream::construct());
        print_str(
            print_operator(
                print_str(
                    basic_ostream::shl_u32(
                        print_str(
                            print_operator(
                                print_str(
                                    basic_ostream::shl_u32(
                                        print_str(str_ as *mut basic_ostream, c"TypeError: node #".as_ptr()),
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
        Self::print_debug_help(this, str_ as *mut basic_ostream, node);
        {
            rt::temp!(t, basic_string<i8>);
            fatal!(
                c"%s".as_ptr(),
                <basic_string<i8>>::c_str({
                    basic_ostringstream::str(t.p(), str_);
                    t.live()
                })
            )
        }
    }

    #[inline]
    pub unsafe fn check_value_input_is_compressed_or_tagged_or_int32(this: *mut Self, node: *const Node, index: i32) {
        let input = Node::input_at(node, index) as *const Node;
        match MachineRepresentationInferrer::get_representation((*this).inferrer, input) {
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
        rt::object!(str_ = basic_ostringstream::construct());
        print_str(
            print_operator(
                print_str(
                    basic_ostream::shl_u32(
                        print_str(
                            print_operator(
                                print_str(
                                    basic_ostream::shl_u32(
                                        print_str(str_ as *mut basic_ostream, c"TypeError: node #".as_ptr()),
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
        Self::print_debug_help(this, str_ as *mut basic_ostream, node);
        {
            rt::temp!(t, basic_string<i8>);
            fatal!(
                c"%s".as_ptr(),
                <basic_string<i8>>::c_str({
                    basic_ostringstream::str(t.p(), str_);
                    t.live()
                })
            )
        }
    }

    #[inline]
    pub unsafe fn check_value_input_is_tagged_or_pointer(this: *mut Self, node: *const Node, index: i32) {
        let input = Node::input_at(node, index) as *const Node;
        let rep = MachineRepresentationInferrer::get_representation((*this).inferrer, input);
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
        match Node::opcode(node) {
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
        if MachineRepresentationInferrer::get_representation((*this).inferrer, input)
            != MachineType::PointerRepresentation()
        {
            rt::object!(str_ = basic_ostringstream::construct());
            print_str(
                print_operator(
                    print_str(
                        basic_ostream::shl_u32(
                            print_str(
                                print_operator(
                                    print_str(
                                        basic_ostream::shl_u32(
                                            print_str(str_ as *mut basic_ostream, c"TypeError: node #".as_ptr()),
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
            Self::print_debug_help(this, str_ as *mut basic_ostream, node);
            fatal_2!(
                t,
                c"%s".as_ptr(),
                <basic_string<i8>>::c_str({
                    basic_ostringstream::str(t.p(), str_);
                    t.live()
                })
            );
        }
    }

    #[inline]
    pub unsafe fn check_value_input_for_int32_op(this: *mut Self, node: *const Node, index: i32) {
        let input = Node::input_at(node, index) as *const Node;
        match MachineRepresentationInferrer::get_representation((*this).inferrer, input) {
            MachineRepresentation::Bit
            | MachineRepresentation::Word8
            | MachineRepresentation::Word16
            | MachineRepresentation::Word32 => return,
            MachineRepresentation::None => {
                rt::object!(str_ = basic_ostringstream::construct());
                print_str(
                    print_operator(
                        print_str(
                            basic_ostream::shl_u32(
                                print_str(str_ as *mut basic_ostream, c"TypeError: node #".as_ptr()),
                                Node::id(input),
                            ),
                            c":".as_ptr(),
                        ),
                        Node::op(input),
                    ),
                    c" is untyped.".as_ptr(),
                );
                Self::print_debug_help(this, str_ as *mut basic_ostream, node);
                fatal_2!(
                    t,
                    c"%s".as_ptr(),
                    <basic_string<i8>>::c_str({
                        basic_ostringstream::str(t.p(), str_);
                        t.live()
                    })
                );
            }
            _ => {}
        }
        rt::object!(str_ = basic_ostringstream::construct());
        print_str(
            print_operator(
                print_str(
                    basic_ostream::shl_u32(
                        print_str(
                            print_operator(
                                print_str(
                                    basic_ostream::shl_u32(
                                        print_str(str_ as *mut basic_ostream, c"TypeError: node #".as_ptr()),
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
        Self::print_debug_help(this, str_ as *mut basic_ostream, node);
        {
            rt::temp!(t, basic_string<i8>);
            fatal!(
                c"%s".as_ptr(),
                <basic_string<i8>>::c_str({
                    basic_ostringstream::str(t.p(), str_);
                    t.live()
                })
            )
        }
    }

    #[inline]
    pub unsafe fn check_value_input_for_int64_op(this: *mut Self, node: *const Node, index: i32) {
        let input = Node::input_at(node, index) as *const Node;
        let input_representation = MachineRepresentationInferrer::get_representation((*this).inferrer, input);
        match input_representation {
            MachineRepresentation::Word64 => return,
            MachineRepresentation::None => {
                rt::object!(str_ = basic_ostringstream::construct());
                print_str(
                    print_operator(
                        print_str(
                            basic_ostream::shl_u32(
                                print_str(str_ as *mut basic_ostream, c"TypeError: node #".as_ptr()),
                                Node::id(input),
                            ),
                            c":".as_ptr(),
                        ),
                        Node::op(input),
                    ),
                    c" is untyped.".as_ptr(),
                );
                Self::print_debug_help(this, str_ as *mut basic_ostream, node);
                fatal_2!(
                    t,
                    c"%s".as_ptr(),
                    <basic_string<i8>>::c_str({
                        basic_ostringstream::str(t.p(), str_);
                        t.live()
                    })
                );
            }
            _ => {}
        }
        rt::object!(str_ = basic_ostringstream::construct());
        print_str(
            print_machine_representation(
                print_str(
                    print_operator(
                        print_str(
                            basic_ostream::shl_u32(
                                print_str(
                                    print_operator(
                                        print_str(
                                            basic_ostream::shl_u32(
                                                print_str(str_ as *mut basic_ostream, c"TypeError: node #".as_ptr()),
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
        Self::print_debug_help(this, str_ as *mut basic_ostream, node);
        {
            rt::temp!(t, basic_string<i8>);
            fatal!(
                c"%s".as_ptr(),
                <basic_string<i8>>::c_str({
                    basic_ostringstream::str(t.p(), str_);
                    t.live()
                })
            )
        }
    }

    #[inline]
    pub unsafe fn check_value_input_for_float32_op(this: *mut Self, node: *const Node, index: i32) {
        let input = Node::input_at(node, index) as *const Node;
        if matches!(
            MachineRepresentationInferrer::get_representation((*this).inferrer, input),
            MachineRepresentation::Float32
        ) {
            return;
        }
        rt::object!(str_ = basic_ostringstream::construct());
        print_str(
            print_operator(
                print_str(
                    basic_ostream::shl_u32(
                        print_str(
                            print_operator(
                                print_str(
                                    basic_ostream::shl_u32(
                                        print_str(str_ as *mut basic_ostream, c"TypeError: node #".as_ptr()),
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
        Self::print_debug_help(this, str_ as *mut basic_ostream, node);
        {
            rt::temp!(t, basic_string<i8>);
            fatal!(
                c"%s".as_ptr(),
                <basic_string<i8>>::c_str({
                    basic_ostringstream::str(t.p(), str_);
                    t.live()
                })
            )
        }
    }

    #[inline]
    pub unsafe fn check_value_input_for_float64_op(this: *mut Self, node: *const Node, index: i32) {
        let input = Node::input_at(node, index) as *const Node;
        if matches!(
            MachineRepresentationInferrer::get_representation((*this).inferrer, input),
            MachineRepresentation::Float64
        ) {
            return;
        }
        rt::object!(str_ = basic_ostringstream::construct());
        print_str(
            print_operator(
                print_str(
                    basic_ostream::shl_u32(
                        print_str(
                            print_operator(
                                print_str(
                                    basic_ostream::shl_u32(
                                        print_str(str_ as *mut basic_ostream, c"TypeError: node #".as_ptr()),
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
        Self::print_debug_help(this, str_ as *mut basic_ostream, node);
        {
            rt::temp!(t, basic_string<i8>);
            fatal!(
                c"%s".as_ptr(),
                <basic_string<i8>>::c_str({
                    basic_ostringstream::str(t.p(), str_);
                    t.live()
                })
            )
        }
    }

    #[inline]
    pub unsafe fn check_call_inputs(this: *mut Self, node: *const Node) {
        let call_descriptor = call_descriptor_of(Node::op(node));
        rt::object!(str_ = basic_ostringstream::construct());
        let mut should_log_error = false;
        let mut i: usize = 0;
        while i < CallDescriptor::input_count(call_descriptor) {
            let input = Node::input_at(node, i as i32) as *const Node;
            let input_type = MachineRepresentationInferrer::get_representation((*this).inferrer, input);
            let expected_input_type = CallDescriptor::get_input_type(call_descriptor, i).representation();
            if !Self::is_compatible(this, expected_input_type, input_type) {
                if !should_log_error {
                    should_log_error = true;
                    basic_ostream::shl(
                        print_str(
                            print_operator(
                                print_str(
                                    basic_ostream::shl_u32(
                                        print_str(str_ as *mut basic_ostream, c"TypeError: node #".as_ptr()),
                                        Node::id(node),
                                    ),
                                    c":".as_ptr(),
                                ),
                                Node::op(node),
                            ),
                            c" has wrong type for:".as_ptr(),
                        ),
                        Some(endl),
                    );
                } else {
                    basic_ostream::shl(str_ as *mut basic_ostream, Some(endl));
                }
                print_str(
                    print_machine_representation(
                        print_str(
                            print_machine_representation(
                                print_str(
                                    print_operator(
                                        print_str(
                                            basic_ostream::shl_u32(
                                                print_str(
                                                    basic_ostream::shl_usize(
                                                        print_str(str_ as *mut basic_ostream, c" * input ".as_ptr()),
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
            i += 1;
        }
        if should_log_error {
            Self::print_debug_help(this, str_ as *mut basic_ostream, node);
            fatal_2!(
                t,
                c"%s".as_ptr(),
                <basic_string<i8>>::c_str({
                    basic_ostringstream::str(t.p(), str_);
                    t.live()
                })
            );
        }
    }

    #[inline]
    pub unsafe fn is_compatible(
        this: *mut Self,
        expected: MachineRepresentation,
        actual: MachineRepresentation,
    ) -> bool {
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
    pub unsafe fn print_debug_help(this: *mut Self, out: *mut basic_ostream, node: *const Node) {}
}

impl MachineGraphVerifier {
    pub unsafe fn run(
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
        MachineRepresentationChecker::run(&raw mut checker);
    }
}
