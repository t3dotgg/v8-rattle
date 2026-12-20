// Copyright 2014 the V8 project authors. All rights reserved.
// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/node-matchers.cc, src/compiler/node-matchers.h

use crate::experimental::fuzztests::modules_fuzztest::AssignMove;
use crate::experimental::redline::fast::scope;
use crate::lib::math::{isnan, isnormal_f64};
use crate::lib::utility::swap_ref_3;
use crate::src::base::flags;
use crate::src::base::bits::is_power_of_two_usize;
use crate::src::base::bounds::{is_in_range, is_in_range_isize};
use crate::src::base::flags::Flags;
use crate::src::base::logging::check;
use crate::src::base::numbers::double::Double;
use crate::src::codegen::external_reference::{ExternalReference, eq};
use crate::src::codegen::machine_type::MachineRepresentation;
use crate::src::compiler::heap_refs::HeapObjectRef;
use crate::src::compiler::js_heap_broker::{JSHeapBroker, make_ref_assume_memory_fence_handle_heap_object};
use crate::src::compiler::node::{Node, UseEdgesIterator, UsesConstIterator};
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::{IrOpcode, IrOpcodeValue};
use crate::src::compiler::operator::{
    OpEqualTo, OpEqualToF32, OpEqualToF64, OpEqualToHandle, OpHash, OpHashF32, OpHashF64, OpHashHandle, Operator,
    OperatorProperty, op_parameter,
};
use crate::src::copies::lib::math::{signbit, signbit_f64};
use crate::src::handles::handles::Handle;
use crate::src::objects::heap_object::HeapObject;
use crate::src::utils::boxed_float::Float64;

/// A pattern matcher for nodes.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeMatcher {
    pub node: *mut Node,
}

impl NodeMatcher {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node } }

    #[inline]
    pub unsafe fn node(self) -> *mut Node { self.node }

    #[inline]
    pub unsafe fn op(self) -> *const Operator { Node::op(self.node()) }

    #[inline]
    pub unsafe fn opcode(self) -> IrOpcodeValue { Node::opcode(self.node()) }

    #[inline]
    pub unsafe fn has_property(self, property: OperatorProperty) -> bool { Operator::has_property(self.op(), property) }

    #[inline]
    pub unsafe fn input_at(self, index: i32) -> *mut Node { Node::input_at(self.node(), index) }

    #[inline]
    pub unsafe fn equals(self, node: *const Node) -> bool { self.node as *const Node == node }

    #[inline]
    pub unsafe fn is_allocate(self) -> bool { matches!(self.opcode(), IrOpcodeValue::Allocate) }

    #[inline]
    pub unsafe fn is_bitcast_tagged_to_word_for_tag_and_smi_bits(self) -> bool {
        matches!(self.opcode(), IrOpcodeValue::BitcastTaggedToWordForTagAndSmiBits)
    }

    #[inline]
    pub unsafe fn is_bitcast_word_to_tagged_signed(self) -> bool {
        matches!(self.opcode(), IrOpcodeValue::BitcastWordToTaggedSigned)
    }

    #[inline]
    pub unsafe fn is_boolean_not(self) -> bool { matches!(self.opcode(), IrOpcodeValue::BooleanNot) }

    #[inline]
    pub unsafe fn is_change_bit_to_tagged(self) -> bool { matches!(self.opcode(), IrOpcodeValue::ChangeBitToTagged) }

    #[inline]
    pub unsafe fn is_change_float32_to_float64(self) -> bool {
        matches!(self.opcode(), IrOpcodeValue::ChangeFloat32ToFloat64)
    }

    #[inline]
    pub unsafe fn is_change_float64_or_undefined_to_tagged(self) -> bool {
        matches!(self.opcode(), IrOpcodeValue::ChangeFloat64OrUndefinedToTagged)
    }

    #[inline]
    pub unsafe fn is_change_float64_to_int64(self) -> bool {
        matches!(self.opcode(), IrOpcodeValue::ChangeFloat64ToInt64)
    }

    #[inline]
    pub unsafe fn is_change_float64_to_tagged(self) -> bool {
        matches!(self.opcode(), IrOpcodeValue::ChangeFloat64ToTagged)
    }

    #[inline]
    pub unsafe fn is_change_float64_to_tagged_pointer(self) -> bool {
        matches!(self.opcode(), IrOpcodeValue::ChangeFloat64ToTaggedPointer)
    }

    #[inline]
    pub unsafe fn is_change_int31_to_tagged_signed(self) -> bool {
        matches!(self.opcode(), IrOpcodeValue::ChangeInt31ToTaggedSigned)
    }

    #[inline]
    pub unsafe fn is_change_int32_to_float64(self) -> bool {
        matches!(self.opcode(), IrOpcodeValue::ChangeInt32ToFloat64)
    }

    #[inline]
    pub unsafe fn is_change_int32_to_int64(self) -> bool { matches!(self.opcode(), IrOpcodeValue::ChangeInt32ToInt64) }

    #[inline]
    pub unsafe fn is_change_int32_to_tagged(self) -> bool {
        matches!(self.opcode(), IrOpcodeValue::ChangeInt32ToTagged)
    }

    #[inline]
    pub unsafe fn is_change_int64_to_float64(self) -> bool {
        matches!(self.opcode(), IrOpcodeValue::ChangeInt64ToFloat64)
    }

    #[inline]
    pub unsafe fn is_change_tagged_signed_to_int32(self) -> bool {
        matches!(self.opcode(), IrOpcodeValue::ChangeTaggedSignedToInt32)
    }

    #[inline]
    pub unsafe fn is_change_tagged_to_bit(self) -> bool { matches!(self.opcode(), IrOpcodeValue::ChangeTaggedToBit) }

    #[inline]
    pub unsafe fn is_change_tagged_to_tagged_pointer(self) -> bool {
        matches!(self.opcode(), IrOpcodeValue::ChangeTaggedToTaggedPointer)
    }

    #[inline]
    pub unsafe fn is_change_tagged_to_tagged_signed(self) -> bool {
        matches!(self.opcode(), IrOpcodeValue::ChangeTaggedToTaggedSigned)
    }

    #[inline]
    pub unsafe fn is_change_uint32_to_float64(self) -> bool {
        matches!(self.opcode(), IrOpcodeValue::ChangeUint32ToFloat64)
    }

    #[inline]
    pub unsafe fn is_change_uint32_to_tagged(self) -> bool {
        matches!(self.opcode(), IrOpcodeValue::ChangeUint32ToTagged)
    }

    #[inline]
    pub unsafe fn is_change_uint32_to_uint64(self) -> bool {
        matches!(self.opcode(), IrOpcodeValue::ChangeUint32ToUint64)
    }

    #[inline]
    pub unsafe fn is_check_closure(self) -> bool { matches!(self.opcode(), IrOpcodeValue::CheckClosure) }

    #[inline]
    pub unsafe fn is_check_heap_object(self) -> bool { matches!(self.opcode(), IrOpcodeValue::CheckHeapObject) }

    #[inline]
    pub unsafe fn is_check_smi(self) -> bool { matches!(self.opcode(), IrOpcodeValue::CheckSmi) }

    #[inline]
    pub unsafe fn is_float32_round_down(self) -> bool { matches!(self.opcode(), IrOpcodeValue::Float32RoundDown) }

    #[inline]
    pub unsafe fn is_float64_round_down(self) -> bool { matches!(self.opcode(), IrOpcodeValue::Float64RoundDown) }

    #[inline]
    pub unsafe fn is_heap_constant(self) -> bool { matches!(self.opcode(), IrOpcodeValue::HeapConstant) }

    #[inline]
    pub unsafe fn is_int32_add(self) -> bool { matches!(self.opcode(), IrOpcodeValue::Int32Add) }

    #[inline]
    pub unsafe fn is_int32_constant(self) -> bool { matches!(self.opcode(), IrOpcodeValue::Int32Constant) }

    #[inline]
    pub unsafe fn is_int32_mul(self) -> bool { matches!(self.opcode(), IrOpcodeValue::Int32Mul) }

    #[inline]
    pub unsafe fn is_int32_sub(self) -> bool { matches!(self.opcode(), IrOpcodeValue::Int32Sub) }

    #[inline]
    pub unsafe fn is_int64_add(self) -> bool { matches!(self.opcode(), IrOpcodeValue::Int64Add) }

    #[inline]
    pub unsafe fn is_int64_constant(self) -> bool { matches!(self.opcode(), IrOpcodeValue::Int64Constant) }

    #[inline]
    pub unsafe fn is_int64_mul(self) -> bool { matches!(self.opcode(), IrOpcodeValue::Int64Mul) }

    #[inline]
    pub unsafe fn is_int64_sub(self) -> bool { matches!(self.opcode(), IrOpcodeValue::Int64Sub) }

    #[inline]
    pub unsafe fn is_js_create(self) -> bool { matches!(self.opcode(), IrOpcodeValue::JSCreate) }

    #[inline]
    pub unsafe fn is_js_create_closure(self) -> bool { matches!(self.opcode(), IrOpcodeValue::JSCreateClosure) }

    #[inline]
    pub unsafe fn is_load(self) -> bool { matches!(self.opcode(), IrOpcodeValue::Load) }

    #[inline]
    pub unsafe fn is_phi(self) -> bool { matches!(self.opcode(), IrOpcodeValue::Phi) }

    #[inline]
    pub unsafe fn is_store(self) -> bool { matches!(self.opcode(), IrOpcodeValue::Store) }

    #[inline]
    pub unsafe fn is_truncate_int64_to_int32(self) -> bool {
        matches!(self.opcode(), IrOpcodeValue::TruncateInt64ToInt32)
    }

    #[inline]
    pub unsafe fn is_word32_and(self) -> bool { matches!(self.opcode(), IrOpcodeValue::Word32And) }

    #[inline]
    pub unsafe fn is_word32_equal(self) -> bool { matches!(self.opcode(), IrOpcodeValue::Word32Equal) }

    #[inline]
    pub unsafe fn is_word32_or(self) -> bool { matches!(self.opcode(), IrOpcodeValue::Word32Or) }

    #[inline]
    pub unsafe fn is_word32_sar(self) -> bool { matches!(self.opcode(), IrOpcodeValue::Word32Sar) }

    #[inline]
    pub unsafe fn is_word32_shl(self) -> bool { matches!(self.opcode(), IrOpcodeValue::Word32Shl) }

    #[inline]
    pub unsafe fn is_word32_shr(self) -> bool { matches!(self.opcode(), IrOpcodeValue::Word32Shr) }

    #[inline]
    pub unsafe fn is_word32_xor(self) -> bool { matches!(self.opcode(), IrOpcodeValue::Word32Xor) }

    #[inline]
    pub unsafe fn is_word64_and(self) -> bool { matches!(self.opcode(), IrOpcodeValue::Word64And) }

    #[inline]
    pub unsafe fn is_word64_sar(self) -> bool { matches!(self.opcode(), IrOpcodeValue::Word64Sar) }

    #[inline]
    pub unsafe fn is_word64_shl(self) -> bool { matches!(self.opcode(), IrOpcodeValue::Word64Shl) }

    #[inline]
    pub unsafe fn is_word64_shr(self) -> bool { matches!(self.opcode(), IrOpcodeValue::Word64Shr) }

    #[inline]
    pub unsafe fn is_word64_xor(self) -> bool { matches!(self.opcode(), IrOpcodeValue::Word64Xor) }
}

#[inline]
pub unsafe fn skip_value_identities(mut node: *mut Node) -> *mut Node {
    while NodeProperties::is_value_identity(node, &raw mut node) {}
    node
}

/// A pattern matcher for arbitrary value constants.
///
/// Note that value identities on the input node are skipped when matching. The
/// resolved value may not be a parameter of the input node. The node() method
/// returns the unmodified input node. This is by design, as reducers may wish to
/// match value constants but delay reducing the node until a later phase.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueMatcher<T, const OPCODE: u32> {
    pub base: NodeMatcher,
    pub resolved_value: T,
    pub has_resolved_value: bool,
}

impl<T: Copy, const OPCODE: u32> ValueMatcher<T, OPCODE> {
    #[inline]
    pub unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self {
        *(this as *mut NodeMatcher) = (*p1).base;
        (*this).resolved_value = (*p1).resolved_value;
        (*this).has_resolved_value = (*p1).has_resolved_value;
        this
    }

    #[inline]
    pub unsafe fn new<U: Copy, V: Copy>(mut node: *mut Node) -> Self
    where
        T: scope::New,
    {
        let mut this =
            Self { base: NodeMatcher::new(node), resolved_value: <T as scope::New>::new(), has_resolved_value: false };
        node = skip_value_identities(node);
        this.has_resolved_value = Node::opcode(node) as u32 == OPCODE;
        if this.has_resolved_value {
            this.resolved_value = *op_parameter::<T, U, V>(Node::op(node));
        }
        this
    }

    #[inline]
    pub unsafe fn has_resolved_value(this: *const Self) -> bool { (*this).has_resolved_value }

    #[inline]
    pub unsafe fn has_resolved_value_2(self) -> bool { self.has_resolved_value }

    #[inline]
    pub unsafe fn resolved_value(this: *const Self) -> *const T {
        check!(Self::has_resolved_value(this), c"HasResolvedValue()");
        &raw const (*this).resolved_value
    }

    #[inline]
    pub unsafe fn resolved_value_2(this: *const Self) -> *const T {
        check!((*this).has_resolved_value_2(), c"HasResolvedValue()");
        &raw const (*this).resolved_value
    }
}

pub type ValueMatcherHeapObject = ValueMatcher<Handle<HeapObject>, { IrOpcodeValue::HeapConstant as u32 }>;

impl ValueMatcher<f64, { IrOpcodeValue::NumberConstant as u32 }> {
    #[inline]
    pub unsafe fn from_f64(mut node: *mut Node) -> Self {
        let mut this = Self { base: NodeMatcher::new(node), resolved_value: 0.0, has_resolved_value: false };
        node = skip_value_identities(node);
        this.has_resolved_value = matches!(Node::opcode(node), IrOpcodeValue::NumberConstant);
        if this.has_resolved_value {
            this.resolved_value = *op_parameter::<f64, OpEqualToF64, OpHashF64>(Node::op(node));
        }
        this
    }
}

impl ValueMatcher<f32, { IrOpcodeValue::Float32Constant as u32 }> {
    #[inline]
    pub unsafe fn from_f32(mut node: *mut Node) -> Self {
        let mut this = Self { base: NodeMatcher::new(node), resolved_value: 0.0, has_resolved_value: false };
        node = skip_value_identities(node);
        this.has_resolved_value = matches!(Node::opcode(node), IrOpcodeValue::Float32Constant);
        if this.has_resolved_value {
            this.resolved_value = *op_parameter::<f32, OpEqualToF32, OpHashF32>(Node::op(node));
        }
        this
    }
}

impl ValueMatcher<i32, { IrOpcodeValue::Int32Constant as u32 }> {
    #[inline]
    pub unsafe fn from_i32(mut node: *mut Node) -> Self {
        let mut this = Self { base: NodeMatcher::new(node), resolved_value: 0, has_resolved_value: false };
        node = skip_value_identities(node);
        this.has_resolved_value = matches!(Node::opcode(node), IrOpcodeValue::Int32Constant);
        if this.has_resolved_value {
            this.resolved_value = *op_parameter::<i32, OpEqualTo<i32>, OpHash<i32>>(Node::op(node));
        }
        this
    }
}

pub trait New_4: Sized {
    unsafe fn new(node: *mut Node) -> Self;
}

pub trait New: Sized {
    unsafe fn new(node: *mut Node) -> Self;
}

impl New_4 for ValueMatcher<f64, { IrOpcodeValue::NumberConstant as u32 }> {
    #[inline(always)]
    unsafe fn new(node: *mut Node) -> Self {
        ValueMatcher::<f64, { IrOpcodeValue::NumberConstant as u32 }>::from_f64(node)
    }
}

impl New_4 for ValueMatcher<f32, { IrOpcodeValue::Float32Constant as u32 }> {
    #[inline(always)]
    unsafe fn new(node: *mut Node) -> Self {
        ValueMatcher::<f32, { IrOpcodeValue::Float32Constant as u32 }>::from_f32(node)
    }
}

impl New for ValueMatcher<i32, { IrOpcodeValue::Int32Constant as u32 }> {
    #[inline(always)]
    unsafe fn new(node: *mut Node) -> Self {
        ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::from_i32(node)
    }
}

impl ValueMatcher<u32, { IrOpcodeValue::Int32Constant as u32 }> {
    #[inline]
    pub unsafe fn new_2(mut node: *mut Node) -> Self {
        let mut this = Self { base: NodeMatcher::new(node), resolved_value: 0, has_resolved_value: false };
        node = skip_value_identities(node);
        this.has_resolved_value = matches!(Node::opcode(node), IrOpcodeValue::Int32Constant);
        if this.has_resolved_value {
            this.resolved_value = *op_parameter::<i32, OpEqualTo<i32>, OpHash<i32>>(Node::op(node)) as u32;
        }
        this
    }
}

impl New for ValueMatcher<u32, { IrOpcodeValue::Int32Constant as u32 }> {
    #[inline(always)]
    unsafe fn new(node: *mut Node) -> Self { ValueMatcher::<u32, { IrOpcodeValue::Int32Constant as u32 }>::new_2(node) }
}

impl ValueMatcher<isize, { IrOpcodeValue::Int64Constant as u32 }> {
    #[inline]
    pub unsafe fn new_2(mut node: *mut Node) -> Self {
        let mut this = Self { base: NodeMatcher::new(node), resolved_value: 0, has_resolved_value: false };
        node = skip_value_identities(node);
        if matches!(Node::opcode(node), IrOpcodeValue::Int32Constant) {
            this.resolved_value = *op_parameter::<i32, OpEqualTo<i32>, OpHash<i32>>(Node::op(node)) as isize;
            this.has_resolved_value = true;
        } else if matches!(Node::opcode(node), IrOpcodeValue::Int64Constant) {
            this.resolved_value = *op_parameter::<isize, OpEqualTo<isize>, OpHash<isize>>(Node::op(node));
            this.has_resolved_value = true;
        }
        this
    }
}

impl New for ValueMatcher<isize, { IrOpcodeValue::Int64Constant as u32 }> {
    #[inline(always)]
    unsafe fn new(node: *mut Node) -> Self {
        ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::new_2(node)
    }
}

impl ValueMatcher<usize, { IrOpcodeValue::Int64Constant as u32 }> {
    #[inline]
    pub unsafe fn new_2(mut node: *mut Node) -> Self {
        let mut this = Self { base: NodeMatcher::new(node), resolved_value: 0, has_resolved_value: false };
        node = skip_value_identities(node);
        if matches!(Node::opcode(node), IrOpcodeValue::Int32Constant) {
            this.resolved_value = *op_parameter::<i32, OpEqualTo<i32>, OpHash<i32>>(Node::op(node)) as u32 as usize;
            this.has_resolved_value = true;
        } else if matches!(Node::opcode(node), IrOpcodeValue::Int64Constant) {
            this.resolved_value = *op_parameter::<isize, OpEqualTo<isize>, OpHash<isize>>(Node::op(node)) as usize;
            this.has_resolved_value = true;
        }
        this
    }
}

impl New for ValueMatcher<usize, { IrOpcodeValue::Int64Constant as u32 }> {
    #[inline(always)]
    unsafe fn new(node: *mut Node) -> Self {
        ValueMatcher::<usize, { IrOpcodeValue::Int64Constant as u32 }>::new_2(node)
    }
}

/// A pattern matcher for integer constants.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntMatcher<T, const OPCODE: u32> {
    pub base: ValueMatcher<T, OPCODE>,
}

impl<T: Copy, const OPCODE: u32> IntMatcher<T, OPCODE> {
    #[inline]
    pub unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self {
        ValueMatcher::<T, OPCODE>::assign_move(
            this as *mut ValueMatcher<T, OPCODE>,
            p1 as *mut ValueMatcher<T, OPCODE>,
        );
        this
    }

    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self
    where
        ValueMatcher<T, OPCODE>: New,
    {
        Self { base: <ValueMatcher<T, OPCODE> as New>::new(node) }
    }
}

impl<T: Copy, const OPCODE: u32> AssignMove<*mut IntMatcher<T, OPCODE>, (), ()> for IntMatcher<T, OPCODE> {
    #[inline(always)]
    unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self {
        IntMatcher::<T, OPCODE>::assign_move(this, p1)
    }
}

impl IntMatcher<i32, { IrOpcodeValue::Int32Constant as u32 }> {
    #[inline]
    pub unsafe fn is(this: *const Self, value: *const i32) -> bool {
        (*this).base.has_resolved_value_2()
            && *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                this as *const ValueMatcher<i32, { IrOpcodeValue::Int32Constant as u32 }>,
            ) == *value
    }

    #[inline]
    pub unsafe fn is_in_range(this: *const Self, low: *const i32, high: *const i32) -> bool {
        (*this).base.has_resolved_value_2()
            && is_in_range(
                *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                    this as *const ValueMatcher<i32, { IrOpcodeValue::Int32Constant as u32 }>,
                ),
                *low,
                *high,
            )
    }

    #[inline]
    pub unsafe fn is_multiple_of(this: *const Self, n: i32) -> bool {
        (*this).base.has_resolved_value_2()
            && rt::rem(
                *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                    this as *const ValueMatcher<i32, { IrOpcodeValue::Int32Constant as u32 }>,
                ),
                n,
            ) == 0
    }

    #[inline]
    pub unsafe fn is_power_of2(this: *const Self) -> bool {
        (*this).base.has_resolved_value_2()
            && *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                this as *const ValueMatcher<i32, { IrOpcodeValue::Int32Constant as u32 }>,
            ) > 0
            && (*ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                this as *const ValueMatcher<i32, { IrOpcodeValue::Int32Constant as u32 }>,
            ) & (*ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                this as *const ValueMatcher<i32, { IrOpcodeValue::Int32Constant as u32 }>,
            ))
            .wrapping_sub(1))
                == 0
    }

    #[inline]
    pub unsafe fn is_negative_power_of2(this: *const Self) -> bool {
        (*this).base.has_resolved_value_2()
            && *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                this as *const ValueMatcher<i32, { IrOpcodeValue::Int32Constant as u32 }>,
            ) < 0
            && (*ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                this as *const ValueMatcher<i32, { IrOpcodeValue::Int32Constant as u32 }>,
            ) == i32::MIN
                || ((*ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                    this as *const ValueMatcher<i32, { IrOpcodeValue::Int32Constant as u32 }>,
                ))
                .wrapping_neg()
                    & (*ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                        this as *const ValueMatcher<i32, { IrOpcodeValue::Int32Constant as u32 }>,
                    ))
                    .wrapping_neg()
                    .wrapping_sub(1))
                    == 0)
    }

    #[inline]
    pub unsafe fn is_negative(this: *const Self) -> bool {
        (*this).base.has_resolved_value_2()
            && *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                this as *const ValueMatcher<i32, { IrOpcodeValue::Int32Constant as u32 }>,
            ) < 0
    }
}

impl IntMatcher<isize, { IrOpcodeValue::Int64Constant as u32 }> {
    #[inline]
    pub unsafe fn is(this: *const Self, value: *const isize) -> bool {
        ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(
            this as *const ValueMatcher<isize, { IrOpcodeValue::Int64Constant as u32 }>,
        ) && *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(
            this as *const ValueMatcher<isize, { IrOpcodeValue::Int64Constant as u32 }>,
        ) == *value
    }

    #[inline]
    pub unsafe fn is_in_range(this: *const Self, low: *const isize, high: *const isize) -> bool {
        ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(
            this as *const ValueMatcher<isize, { IrOpcodeValue::Int64Constant as u32 }>,
        ) && is_in_range_isize(
            *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(
                this as *const ValueMatcher<isize, { IrOpcodeValue::Int64Constant as u32 }>,
            ),
            *low,
            *high,
        )
    }

    #[inline]
    pub unsafe fn is_multiple_of(this: *const Self, n: isize) -> bool {
        ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(
            this as *const ValueMatcher<isize, { IrOpcodeValue::Int64Constant as u32 }>,
        ) && rt::rem(
            *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(
                this as *const ValueMatcher<isize, { IrOpcodeValue::Int64Constant as u32 }>,
            ),
            n,
        ) == 0
    }

    #[inline]
    pub unsafe fn is_power_of2(this: *const Self) -> bool {
        ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(
            this as *const ValueMatcher<isize, { IrOpcodeValue::Int64Constant as u32 }>,
        ) && *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(
            this as *const ValueMatcher<isize, { IrOpcodeValue::Int64Constant as u32 }>,
        ) > 0
            && (*ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(
                this as *const ValueMatcher<isize, { IrOpcodeValue::Int64Constant as u32 }>,
            ) & (*ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(
                this as *const ValueMatcher<isize, { IrOpcodeValue::Int64Constant as u32 }>,
            ))
            .wrapping_sub(1))
                == 0
    }

    #[inline]
    pub unsafe fn is_negative_power_of2(this: *const Self) -> bool {
        ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(
            this as *const ValueMatcher<isize, { IrOpcodeValue::Int64Constant as u32 }>,
        ) && *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(
            this as *const ValueMatcher<isize, { IrOpcodeValue::Int64Constant as u32 }>,
        ) < 0
            && (*ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(
                this as *const ValueMatcher<isize, { IrOpcodeValue::Int64Constant as u32 }>,
            ) == isize::MIN
                || ((*ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(
                    this as *const ValueMatcher<isize, { IrOpcodeValue::Int64Constant as u32 }>,
                ))
                .wrapping_neg()
                    & (*ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(
                        this as *const ValueMatcher<isize, { IrOpcodeValue::Int64Constant as u32 }>,
                    ))
                    .wrapping_neg()
                    .wrapping_sub(1))
                    == 0)
    }
}

impl IntMatcher<u32, { IrOpcodeValue::Int32Constant as u32 }> {
    #[inline]
    pub unsafe fn is(this: *const Self, value: *const u32) -> bool {
        (*this).base.has_resolved_value_2()
            && *ValueMatcher::<u32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                this as *const ValueMatcher<u32, { IrOpcodeValue::Int32Constant as u32 }>,
            ) == *value
    }
}

impl IntMatcher<usize, { IrOpcodeValue::Int64Constant as u32 }> {
    #[inline]
    pub unsafe fn is(this: *const Self, value: *const usize) -> bool {
        ValueMatcher::<usize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(
            this as *const ValueMatcher<usize, { IrOpcodeValue::Int64Constant as u32 }>,
        ) && *ValueMatcher::<usize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(
            this as *const ValueMatcher<usize, { IrOpcodeValue::Int64Constant as u32 }>,
        ) == *value
    }
}

pub trait New_2: Sized {
    unsafe fn new(node: *mut Node) -> Self;
}

impl<T: Copy, const OPCODE: u32> New_2 for IntMatcher<T, OPCODE>
where
    ValueMatcher<T, OPCODE>: New,
{
    #[inline(always)]
    unsafe fn new(node: *mut Node) -> Self { IntMatcher::<T, OPCODE>::new(node) }
}

/// A pattern matcher for floating point constants.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FloatMatcher<T, const OPCODE: u32> {
    pub base: ValueMatcher<T, OPCODE>,
}

impl FloatMatcher<f32, { IrOpcodeValue::Float32Constant as u32 }> {
    #[inline]
    pub unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self {
        ValueMatcher::<f32, { IrOpcodeValue::Float32Constant as u32 }>::assign_move(
            this as *mut ValueMatcher<f32, { IrOpcodeValue::Float32Constant as u32 }>,
            p1 as *mut ValueMatcher<f32, { IrOpcodeValue::Float32Constant as u32 }>,
        );
        this
    }

    #[inline]
    pub unsafe fn is(this: *const Self, value: *const f32) -> bool {
        (*this).base.has_resolved_value_2()
            && *ValueMatcher::<f32, { IrOpcodeValue::Float32Constant as u32 }>::resolved_value_2(
                this as *const ValueMatcher<f32, { IrOpcodeValue::Float32Constant as u32 }>,
            ) == *value
    }

    #[inline]
    pub unsafe fn is_minus_zero(this: *const Self) -> bool {
        Self::is(this, &(0.0f64 as f32))
            && signbit(*ValueMatcher::<f32, { IrOpcodeValue::Float32Constant as u32 }>::resolved_value_2(
                this as *const ValueMatcher<f32, { IrOpcodeValue::Float32Constant as u32 }>,
            ))
    }

    #[inline]
    pub unsafe fn is_nan(this: *const Self) -> bool {
        (*this).base.has_resolved_value_2()
            && isnan(*ValueMatcher::<f32, { IrOpcodeValue::Float32Constant as u32 }>::resolved_value_2(
                this as *const ValueMatcher<f32, { IrOpcodeValue::Float32Constant as u32 }>,
            ))
    }

    #[inline]
    pub unsafe fn is_zero(this: *const Self) -> bool {
        Self::is(this, &(0.0f64 as f32))
            && !signbit(*ValueMatcher::<f32, { IrOpcodeValue::Float32Constant as u32 }>::resolved_value_2(
                this as *const ValueMatcher<f32, { IrOpcodeValue::Float32Constant as u32 }>,
            ))
    }
}

impl AssignMove<*mut FloatMatcher<f32, { IrOpcodeValue::Float32Constant as u32 }>, (), ()>
    for FloatMatcher<f32, { IrOpcodeValue::Float32Constant as u32 }>
{
    #[inline(always)]
    unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self {
        FloatMatcher::<f32, { IrOpcodeValue::Float32Constant as u32 }>::assign_move(this, p1)
    }
}

impl<T: Copy, const OPCODE: u32> FloatMatcher<T, OPCODE> {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self
    where
        ValueMatcher<T, OPCODE>: New_4,
    {
        Self { base: <ValueMatcher<T, OPCODE> as New_4>::new(node) }
    }
}

impl FloatMatcher<f64, { IrOpcodeValue::NumberConstant as u32 }> {
    #[inline]
    pub unsafe fn is(this: *const Self, value: *const f64) -> bool {
        ValueMatcher::<f64, { IrOpcodeValue::NumberConstant as u32 }>::has_resolved_value(
            this as *const ValueMatcher<f64, { IrOpcodeValue::NumberConstant as u32 }>,
        ) && *ValueMatcher::<f64, { IrOpcodeValue::NumberConstant as u32 }>::resolved_value(
            this as *const ValueMatcher<f64, { IrOpcodeValue::NumberConstant as u32 }>,
        ) == *value
    }

    #[inline]
    pub unsafe fn is_in_range(this: *const Self, low: *const f64, high: *const f64) -> bool {
        ValueMatcher::<f64, { IrOpcodeValue::NumberConstant as u32 }>::has_resolved_value(
            this as *const ValueMatcher<f64, { IrOpcodeValue::NumberConstant as u32 }>,
        ) && *low
            <= *ValueMatcher::<f64, { IrOpcodeValue::NumberConstant as u32 }>::resolved_value(
                this as *const ValueMatcher<f64, { IrOpcodeValue::NumberConstant as u32 }>,
            )
            && *ValueMatcher::<f64, { IrOpcodeValue::NumberConstant as u32 }>::resolved_value(
                this as *const ValueMatcher<f64, { IrOpcodeValue::NumberConstant as u32 }>,
            ) <= *high
    }

    #[inline]
    pub unsafe fn is_integer(this: *const Self) -> bool {
        ValueMatcher::<f64, { IrOpcodeValue::NumberConstant as u32 }>::has_resolved_value(
            this as *const ValueMatcher<f64, { IrOpcodeValue::NumberConstant as u32 }>,
        ) && rt::math::nearbyint(*ValueMatcher::<f64, { IrOpcodeValue::NumberConstant as u32 }>::resolved_value(
            this as *const ValueMatcher<f64, { IrOpcodeValue::NumberConstant as u32 }>,
        )) == *ValueMatcher::<f64, { IrOpcodeValue::NumberConstant as u32 }>::resolved_value(
            this as *const ValueMatcher<f64, { IrOpcodeValue::NumberConstant as u32 }>,
        )
    }
}

impl<T: Copy, const OPCODE: u32> New_2 for FloatMatcher<T, OPCODE>
where
    ValueMatcher<T, OPCODE>: New_4,
{
    #[inline(always)]
    unsafe fn new(node: *mut Node) -> Self { FloatMatcher::<T, OPCODE>::new(node) }
}

/// A pattern matcher for floating point constants.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BoxedFloatMatcher {
    pub base: ValueMatcher<Float64, { IrOpcodeValue::Float64Constant as u32 }>,
}

impl BoxedFloatMatcher {
    #[inline]
    pub unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self {
        ValueMatcher::<Float64, { IrOpcodeValue::Float64Constant as u32 }>::assign_move(
            this as *mut ValueMatcher<Float64, { IrOpcodeValue::Float64Constant as u32 }>,
            p1 as *mut ValueMatcher<Float64, { IrOpcodeValue::Float64Constant as u32 }>,
        );
        this
    }

    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self {
        Self {
            base: ValueMatcher::<Float64, { IrOpcodeValue::Float64Constant as u32 }>::new::<
                OpEqualTo<Float64>,
                OpHash<Float64>,
            >(node),
        }
    }

    #[inline]
    pub unsafe fn scalar_value(this: *const Self) -> f64 {
        Float64::get_scalar(ValueMatcher::<Float64, { IrOpcodeValue::Float64Constant as u32 }>::resolved_value(
            this as *const ValueMatcher<Float64, { IrOpcodeValue::Float64Constant as u32 }>,
        ))
    }

    #[inline]
    pub unsafe fn is(this: *const Self, value: *const f64) -> bool {
        // Compare double with scalar_value so that we get IEEE comparison semantics.
        ValueMatcher::<Float64, { IrOpcodeValue::Float64Constant as u32 }>::has_resolved_value(
            this as *const ValueMatcher<Float64, { IrOpcodeValue::Float64Constant as u32 }>,
        ) && Self::scalar_value(this) == *value
    }

    #[inline]
    pub unsafe fn is_minus_zero(this: *const Self) -> bool {
        Self::is(this, &0.0) && signbit_f64(Self::scalar_value(this))
    }

    #[inline]
    pub unsafe fn is_nan(this: *const Self) -> bool {
        ValueMatcher::<Float64, { IrOpcodeValue::Float64Constant as u32 }>::has_resolved_value(
            this as *const ValueMatcher<Float64, { IrOpcodeValue::Float64Constant as u32 }>,
        ) && Float64::is_nan(ValueMatcher::<Float64, { IrOpcodeValue::Float64Constant as u32 }>::resolved_value(
            this as *const ValueMatcher<Float64, { IrOpcodeValue::Float64Constant as u32 }>,
        ))
    }

    #[inline]
    pub unsafe fn is_zero(this: *const Self) -> bool { Self::is(this, &0.0) && !signbit_f64(Self::scalar_value(this)) }

    #[inline]
    pub unsafe fn is_normal(this: *const Self) -> bool {
        ValueMatcher::<Float64, { IrOpcodeValue::Float64Constant as u32 }>::has_resolved_value(
            this as *const ValueMatcher<Float64, { IrOpcodeValue::Float64Constant as u32 }>,
        ) && isnormal_f64(Self::scalar_value(this))
    }

    #[inline]
    pub unsafe fn is_positive_or_negative_power_of2(this: *const Self) -> bool {
        if !ValueMatcher::<Float64, { IrOpcodeValue::Float64Constant as u32 }>::has_resolved_value(
            this as *const ValueMatcher<Float64, { IrOpcodeValue::Float64Constant as u32 }>,
        ) || Self::scalar_value(this) == 0.0
        {
            return false;
        }
        let value = Double::from_usize(
            (*ValueMatcher::<Float64, { IrOpcodeValue::Float64Constant as u32 }>::resolved_value(
                this as *const ValueMatcher<Float64, { IrOpcodeValue::Float64Constant as u32 }>,
            ))
            .get_bits(),
        );
        !value.is_infinite() && is_power_of_two_usize(value.significand())
    }
}

impl AssignMove<*mut BoxedFloatMatcher, (), ()> for BoxedFloatMatcher {
    #[inline(always)]
    unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self { BoxedFloatMatcher::assign_move(this, p1) }
}

impl New_2 for BoxedFloatMatcher {
    #[inline(always)]
    unsafe fn new(node: *mut Node) -> Self { BoxedFloatMatcher::new(node) }
}

/// A pattern matcher for heap object constants.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapObjectMatcherImpl {
    pub base: ValueMatcherHeapObject,
}

impl HeapObjectMatcherImpl {
    #[inline]
    pub unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self {
        ValueMatcherHeapObject::assign_move(this as *mut ValueMatcherHeapObject, p1 as *mut ValueMatcherHeapObject);
        this
    }

    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self {
        Self {
            base: ValueMatcherHeapObject::new::<OpEqualToHandle<Handle<HeapObject>>, OpHashHandle<Handle<HeapObject>>>(
                node,
            ),
        }
    }

    #[inline]
    pub unsafe fn is(this: *const Self, value: *const Handle<HeapObject>) -> bool {
        ValueMatcherHeapObject::has_resolved_value(this as *const ValueMatcherHeapObject)
            && (*ValueMatcherHeapObject::resolved_value(this as *const ValueMatcherHeapObject)).base.address()
                == (*value).base.address()
    }

    #[inline]
    pub unsafe fn ref_(this: *const Self, broker: *mut JSHeapBroker) -> HeapObjectRef {
        // TODO(jgruber,chromium:1209798): Using ASSUME_MEMORY_FENCE works around
        // the fact that the graph stores handles (and not refs). The assumption is
        // that any handle inserted into the graph is safe to read; but we don't
        // preserve the reason why it is safe to read. Thus we must over-approximate
        // here and assume the existence of a memory fence. In the future, we should
        // consider having the graph store ObjectRefs or ObjectData pointer instead,
        // which would make new ref construction here unnecessary.
        make_ref_assume_memory_fence_handle_heap_object(
            broker,
            *ValueMatcherHeapObject::resolved_value(this as *const ValueMatcherHeapObject),
        )
    }
}

impl AssignMove<*mut HeapObjectMatcherImpl, (), ()> for HeapObjectMatcherImpl {
    #[inline(always)]
    unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self { HeapObjectMatcherImpl::assign_move(this, p1) }
}

impl New_2 for HeapObjectMatcherImpl {
    #[inline(always)]
    unsafe fn new(node: *mut Node) -> Self { HeapObjectMatcherImpl::new(node) }
}

/// A pattern matcher for external reference constants.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalReferenceMatcher {
    pub base: ValueMatcher<ExternalReference, { IrOpcodeValue::ExternalConstant as u32 }>,
}

impl ExternalReferenceMatcher {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self {
        Self {
            base: ValueMatcher::<ExternalReference, { IrOpcodeValue::ExternalConstant as u32 }>::new::<
                OpEqualTo<ExternalReference>,
                OpHash<ExternalReference>,
            >(node),
        }
    }

    #[inline]
    pub unsafe fn is(this: *const Self, value: *const ExternalReference) -> bool {
        ValueMatcher::<ExternalReference, { IrOpcodeValue::ExternalConstant as u32 }>::has_resolved_value(
            this as *const ValueMatcher<ExternalReference, { IrOpcodeValue::ExternalConstant as u32 }>,
        ) && eq(
            *ValueMatcher::<ExternalReference, { IrOpcodeValue::ExternalConstant as u32 }>::resolved_value(
                this as *const ValueMatcher<ExternalReference, { IrOpcodeValue::ExternalConstant as u32 }>,
            ),
            *value,
        )
    }
}

/// For shorter pattern matching code, this struct matches both the left and
/// right hand sides of a binary operation and can put constants on the right
/// if they appear on the left hand side of a commutative operation.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BinopMatcher<Left, const REP: u8> {
    pub base: NodeMatcher,
    pub left: Left,
    pub right: Left,
}

pub type BinopMatcherFloat32Matcher = BinopMatcher<
    FloatMatcher<f32, { IrOpcodeValue::Float32Constant as u32 }>,
    { MachineRepresentation::Float32 as u8 },
>;

pub type BinopMatcherInt32Matcher =
    BinopMatcher<IntMatcher<i32, { IrOpcodeValue::Int32Constant as u32 }>, { MachineRepresentation::Word32 as u8 }>;

pub type BinopMatcherInt64Matcher =
    BinopMatcher<IntMatcher<isize, { IrOpcodeValue::Int64Constant as u32 }>, { MachineRepresentation::Word64 as u8 }>;

pub type BinopMatcherUint32Matcher =
    BinopMatcher<IntMatcher<u32, { IrOpcodeValue::Int32Constant as u32 }>, { MachineRepresentation::Word32 as u8 }>;

pub type BinopMatcherUint64Matcher =
    BinopMatcher<IntMatcher<usize, { IrOpcodeValue::Int64Constant as u32 }>, { MachineRepresentation::Word64 as u8 }>;

impl<Left: Copy, const REP: u8> BinopMatcher<Left, REP> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, node: *mut Node)
    where
        Left: New_2,
        Self: PutConstantOnRight,
    {
        *(this as *mut NodeMatcher) = NodeMatcher::new(node);
        (*this).left = <Left as New_2>::new((*this).base.input_at(0));
        (*this).right = <Left as New_2>::new((*this).base.input_at(1));
        if (*this).base.has_property(OperatorProperty::Commutative) {
            <Self as PutConstantOnRight>::put_constant_on_right(this);
        }
    }

    #[inline]
    pub unsafe fn left(this: *const Self) -> *const Left { &raw const (*this).left }

    #[inline]
    pub unsafe fn right(this: *const Self) -> *const Left { &raw const (*this).right }

    #[inline]
    pub unsafe fn put_constant_on_right<T: Copy, const N: u32>(this: *mut Self)
    where
        Self: SwapInputs,
    {
        if ValueMatcher::<T, N>::has_resolved_value(Self::left(this) as *const ValueMatcher<T, N>)
            && !ValueMatcher::<T, N>::has_resolved_value(Self::right(this) as *const ValueMatcher<T, N>)
        {
            <Self as SwapInputs>::swap_inputs(this);
        }
    }
}

impl<T: Copy, const N: u32, const REP: u8> BinopMatcher<IntMatcher<T, N>, REP> {
    #[inline]
    pub unsafe fn construct_with_allow_input_swap(this: *mut Self, node: *mut Node, allow_input_swap: bool)
    where
        ValueMatcher<T, N>: New,
        Self: PutConstantOnRight,
    {
        *(this as *mut NodeMatcher) = NodeMatcher::new(node);
        (*this).left = IntMatcher::<T, N>::new((*this).base.input_at(0));
        (*this).right = IntMatcher::<T, N>::new((*this).base.input_at(1));
        if allow_input_swap {
            <Self as PutConstantOnRight>::put_constant_on_right(this);
        }
    }

    #[inline]
    pub unsafe fn left_equals_right(this: *const Self) -> bool {
        (*Self::left(this)).base.base.node() == (*Self::right(this)).base.base.node()
    }

    #[inline]
    pub unsafe fn owns_input(this: *mut Self, input: *mut Node) -> bool {
        let range = Node::uses(input);
        let mut begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let use_ = begin.deref();
            if use_ != (*this).base.node() {
                return false;
            }
            UsesConstIterator::inc(&raw mut begin);
        }
        true
    }

    #[inline]
    pub unsafe fn swap_inputs(this: *mut Self) {
        swap_ref_3::<IntMatcher<T, N>>(&raw mut (*this).left, &raw mut (*this).right);
        // TODO(turbofan): This modification should notify the reducers using
        // BinopMatcher. Alternatively, all reducers (especially value numbering)
        // could ignore the ordering for commutative binops.
        Node::replace_input((*this).base.node(), 0, (*Self::left(this)).base.base.node());
        Node::replace_input((*this).base.node(), 1, (*Self::right(this)).base.base.node());
    }
}

impl BinopMatcher<BoxedFloatMatcher, { MachineRepresentation::Float64 as u8 }> {
    #[inline]
    pub unsafe fn is_foldable_float64_matcher(this: *const Self) -> bool {
        ValueMatcher::<Float64, { IrOpcodeValue::Float64Constant as u32 }>::has_resolved_value(
            Self::left(this) as *const ValueMatcher<Float64, { IrOpcodeValue::Float64Constant as u32 }>
        ) && ValueMatcher::<Float64, { IrOpcodeValue::Float64Constant as u32 }>::has_resolved_value(
            Self::right(this) as *const ValueMatcher<Float64, { IrOpcodeValue::Float64Constant as u32 }>
        )
    }

    #[inline]
    pub unsafe fn swap_inputs_float64_matcher(this: *mut Self) {
        swap_ref_3::<BoxedFloatMatcher>(&raw mut (*this).left, &raw mut (*this).right);
        // TODO(turbofan): This modification should notify the reducers using
        // BinopMatcher. Alternatively, all reducers (especially value numbering)
        // could ignore the ordering for commutative binops.
        Node::replace_input((*this).base.node(), 0, (*Self::left(this)).base.base.node());
        Node::replace_input((*this).base.node(), 1, (*Self::right(this)).base.base.node());
    }
}

impl BinopMatcherFloat32Matcher {
    #[inline]
    pub unsafe fn is_foldable_float32_matcher(this: *const Self) -> bool {
        (*Self::left(this)).base.has_resolved_value_2() && (*Self::right(this)).base.has_resolved_value_2()
    }

    #[inline]
    pub unsafe fn swap_inputs_float32_matcher(this: *mut Self) {
        swap_ref_3::<FloatMatcher<f32, { IrOpcodeValue::Float32Constant as u32 }>>(
            &raw mut (*this).left,
            &raw mut (*this).right,
        );
        // TODO(turbofan): This modification should notify the reducers using
        // BinopMatcher. Alternatively, all reducers (especially value numbering)
        // could ignore the ordering for commutative binops.
        Node::replace_input((*this).base.node(), 0, (*Self::left(this)).base.base.node());
        Node::replace_input((*this).base.node(), 1, (*Self::right(this)).base.base.node());
    }

    #[inline]
    pub unsafe fn put_constant_on_right_float32_matcher(this: *mut Self) {
        if (*Self::left(this)).base.has_resolved_value_2() && !(*Self::right(this)).base.has_resolved_value_2() {
            Self::swap_inputs_float32_matcher(this);
        }
    }
}

impl<T: Copy>
    BinopMatcher<IntMatcher<T, { IrOpcodeValue::Int32Constant as u32 }>, { MachineRepresentation::Word32 as u8 }>
{
    #[inline]
    pub unsafe fn is_foldable(this: *const Self) -> bool {
        (*Self::left(this)).base.has_resolved_value_2() && (*Self::right(this)).base.has_resolved_value_2()
    }

    #[inline]
    pub unsafe fn put_constant_on_right_2(this: *mut Self) {
        if (*Self::left(this)).base.has_resolved_value_2() && !(*Self::right(this)).base.has_resolved_value_2() {
            Self::swap_inputs(this);
        }
    }
}

impl BinopMatcherInt64Matcher {
    #[inline]
    pub unsafe fn is_foldable_int64_matcher(this: *const Self) -> bool {
        ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(
            Self::left(this) as *const ValueMatcher<isize, { IrOpcodeValue::Int64Constant as u32 }>
        ) && ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(
            Self::right(this) as *const ValueMatcher<isize, { IrOpcodeValue::Int64Constant as u32 }>
        )
    }
}

impl BinopMatcherUint64Matcher {
    #[inline]
    pub unsafe fn is_foldable_uint64_matcher(this: *const Self) -> bool {
        ValueMatcher::<usize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(
            Self::left(this) as *const ValueMatcher<usize, { IrOpcodeValue::Int64Constant as u32 }>
        ) && ValueMatcher::<usize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(
            Self::right(this) as *const ValueMatcher<usize, { IrOpcodeValue::Int64Constant as u32 }>
        )
    }
}

impl BinopMatcher<HeapObjectMatcherImpl, { MachineRepresentation::Tagged as u8 }> {
    #[inline]
    pub unsafe fn swap_inputs_heap_object_matcher(this: *mut Self) {
        swap_ref_3::<HeapObjectMatcherImpl>(&raw mut (*this).left, &raw mut (*this).right);
        // TODO(turbofan): This modification should notify the reducers using
        // BinopMatcher. Alternatively, all reducers (especially value numbering)
        // could ignore the ordering for commutative binops.
        Node::replace_input((*this).base.node(), 0, (*Self::left(this)).base.base.node());
        Node::replace_input((*this).base.node(), 1, (*Self::right(this)).base.base.node());
    }
}

pub trait SwapInputs: Sized {
    unsafe fn swap_inputs(this: *mut Self);
}

impl SwapInputs for BinopMatcher<BoxedFloatMatcher, { MachineRepresentation::Float64 as u8 }> {
    #[inline(always)]
    unsafe fn swap_inputs(this: *mut Self) {
        BinopMatcher::<BoxedFloatMatcher, { MachineRepresentation::Float64 as u8 }>::swap_inputs_float64_matcher(this)
    }
}

impl SwapInputs for BinopMatcher<HeapObjectMatcherImpl, { MachineRepresentation::Tagged as u8 }> {
    #[inline(always)]
    unsafe fn swap_inputs(this: *mut Self) {
        BinopMatcher::<HeapObjectMatcherImpl, { MachineRepresentation::Tagged as u8 }>::swap_inputs_heap_object_matcher(
            this,
        )
    }
}

impl<T: Copy, const N: u32, const REP: u8> SwapInputs for BinopMatcher<IntMatcher<T, N>, REP> {
    #[inline(always)]
    unsafe fn swap_inputs(this: *mut Self) { BinopMatcher::<IntMatcher<T, N>, REP>::swap_inputs(this) }
}

pub trait PutConstantOnRight: Sized {
    unsafe fn put_constant_on_right(this: *mut Self);
}

impl PutConstantOnRight for BinopMatcher<BoxedFloatMatcher, { MachineRepresentation::Float64 as u8 }> {
    #[inline(always)]
    unsafe fn put_constant_on_right(this: *mut Self) {
        BinopMatcher::<BoxedFloatMatcher, { MachineRepresentation::Float64 as u8 }>::put_constant_on_right::<
            Float64,
            { IrOpcodeValue::Float64Constant as u32 },
        >(this)
    }
}

impl PutConstantOnRight for BinopMatcher<HeapObjectMatcherImpl, { MachineRepresentation::Tagged as u8 }> {
    #[inline(always)]
    unsafe fn put_constant_on_right(this: *mut Self) {
        BinopMatcher::<HeapObjectMatcherImpl, { MachineRepresentation::Tagged as u8 }>::put_constant_on_right::<
            Handle<HeapObject>,
            { IrOpcodeValue::HeapConstant as u32 },
        >(this)
    }
}

impl<T: Copy> PutConstantOnRight
    for BinopMatcher<IntMatcher<T, { IrOpcodeValue::Int64Constant as u32 }>, { MachineRepresentation::Word64 as u8 }>
{
    #[inline(always)]
    unsafe fn put_constant_on_right(this: *mut Self) {
        BinopMatcher::<IntMatcher<T, { IrOpcodeValue::Int64Constant as u32 }>, { MachineRepresentation::Word64 as u8 }>::put_constant_on_right::<T, { IrOpcodeValue::Int64Constant as u32 }>(this)
    }
}

impl PutConstantOnRight for BinopMatcherFloat32Matcher {
    #[inline(always)]
    unsafe fn put_constant_on_right(this: *mut Self) {
        BinopMatcherFloat32Matcher::put_constant_on_right_float32_matcher(this)
    }
}

impl<T: Copy> PutConstantOnRight
    for BinopMatcher<IntMatcher<T, { IrOpcodeValue::Int32Constant as u32 }>, { MachineRepresentation::Word32 as u8 }>
{
    #[inline(always)]
    unsafe fn put_constant_on_right(this: *mut Self) {
        BinopMatcher::<IntMatcher<T, { IrOpcodeValue::Int32Constant as u32 }>, { MachineRepresentation::Word32 as u8 }>::put_constant_on_right_2(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScaleMatcher<BinopMatcher, const MUL_OPCODE: u32, const SHIFT_OPCODE: u32> {
    pub scale: i32,
    pub power_of_two_plus_one: bool,
    pub _of: std::marker::PhantomData<BinopMatcher>,
}

pub type ScaleMatcherInt32BinopMatcher =
    ScaleMatcher<BinopMatcherInt32Matcher, { IrOpcodeValue::Int32Mul as u32 }, { IrOpcodeValue::Word32Shl as u32 }>;

pub type ScaleMatcherInt64BinopMatcher =
    ScaleMatcher<BinopMatcherInt64Matcher, { IrOpcodeValue::Int64Mul as u32 }, { IrOpcodeValue::Word64Shl as u32 }>;

impl ScaleMatcherInt32BinopMatcher {
    #[inline]
    pub unsafe fn new(node: *mut Node, allow_power_of_two_plus_one: bool) -> Self {
        let mut this = Self { scale: -1, power_of_two_plus_one: false, _of: std::marker::PhantomData };
        if Node::input_count(node) < 2 {
            return this;
        }
        rt::local!(m = BinopMatcherInt32Matcher::construct(node));
        if matches!(Node::opcode(node), IrOpcodeValue::Word32Shl) {
            if (*BinopMatcherInt32Matcher::right(m)).base.has_resolved_value_2() {
                let value = *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                    BinopMatcherInt32Matcher::right(m)
                        as *const ValueMatcher<i32, { IrOpcodeValue::Int32Constant as u32 }>,
                );
                if value >= 0 && value <= 3 {
                    this.scale = value;
                }
            }
        } else if matches!(Node::opcode(node), IrOpcodeValue::Int32Mul) {
            if (*BinopMatcherInt32Matcher::right(m)).base.has_resolved_value_2() {
                let value = *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(
                    BinopMatcherInt32Matcher::right(m)
                        as *const ValueMatcher<i32, { IrOpcodeValue::Int32Constant as u32 }>,
                );
                if value == 1 {
                    this.scale = 0;
                } else if value == 2 {
                    this.scale = 1;
                } else if value == 4 {
                    this.scale = 2;
                } else if value == 8 {
                    this.scale = 3;
                } else if allow_power_of_two_plus_one {
                    if value == 3 {
                        this.scale = 1;
                        this.power_of_two_plus_one = true;
                    } else if value == 5 {
                        this.scale = 2;
                        this.power_of_two_plus_one = true;
                    } else if value == 9 {
                        this.scale = 3;
                        this.power_of_two_plus_one = true;
                    }
                }
            }
        }
        this
    }
}

impl ScaleMatcherInt64BinopMatcher {
    #[inline]
    pub unsafe fn new(node: *mut Node, allow_power_of_two_plus_one: bool) -> Self {
        let mut this = Self { scale: -1, power_of_two_plus_one: false, _of: std::marker::PhantomData };
        if Node::input_count(node) < 2 {
            return this;
        }
        rt::local!(m = BinopMatcherInt64Matcher::construct(node));
        if matches!(Node::opcode(node), IrOpcodeValue::Word64Shl) {
            if ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(
                BinopMatcherInt64Matcher::right(m)
                    as *const ValueMatcher<isize, { IrOpcodeValue::Int64Constant as u32 }>,
            ) {
                let value = *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(
                    BinopMatcherInt64Matcher::right(m)
                        as *const ValueMatcher<isize, { IrOpcodeValue::Int64Constant as u32 }>,
                );
                if value >= 0 && value <= 3 {
                    this.scale = value as i32;
                }
            }
        } else if matches!(Node::opcode(node), IrOpcodeValue::Int64Mul) {
            if ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(
                BinopMatcherInt64Matcher::right(m)
                    as *const ValueMatcher<isize, { IrOpcodeValue::Int64Constant as u32 }>,
            ) {
                let value = *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(
                    BinopMatcherInt64Matcher::right(m)
                        as *const ValueMatcher<isize, { IrOpcodeValue::Int64Constant as u32 }>,
                );
                if value == 1 {
                    this.scale = 0;
                } else if value == 2 {
                    this.scale = 1;
                } else if value == 4 {
                    this.scale = 2;
                } else if value == 8 {
                    this.scale = 3;
                } else if allow_power_of_two_plus_one {
                    if value == 3 {
                        this.scale = 1;
                        this.power_of_two_plus_one = true;
                    } else if value == 5 {
                        this.scale = 2;
                        this.power_of_two_plus_one = true;
                    } else if value == 9 {
                        this.scale = 3;
                        this.power_of_two_plus_one = true;
                    }
                }
            }
        }
        this
    }
}

impl<T: Copy, const N: u32, const M: u8, const MUL_OPCODE: u32, const SHIFT_OPCODE: u32>
    ScaleMatcher<BinopMatcher<IntMatcher<T, N>, M>, MUL_OPCODE, SHIFT_OPCODE>
{
    #[inline]
    pub unsafe fn matches(self) -> bool { self.scale != -1 }

    #[inline]
    pub unsafe fn scale(self) -> i32 { self.scale }

    #[inline]
    pub unsafe fn power_of_two_plus_one(self) -> bool { self.power_of_two_plus_one }
}

pub trait New_3: Sized {
    unsafe fn new(node: *mut Node, allow_power_of_two_plus_one: bool) -> Self;
}

impl New_3 for ScaleMatcherInt32BinopMatcher {
    #[inline(always)]
    unsafe fn new(node: *mut Node, allow_power_of_two_plus_one: bool) -> Self {
        ScaleMatcherInt32BinopMatcher::new(node, allow_power_of_two_plus_one)
    }
}

impl New_3 for ScaleMatcherInt64BinopMatcher {
    #[inline(always)]
    unsafe fn new(node: *mut Node, allow_power_of_two_plus_one: bool) -> Self {
        ScaleMatcherInt64BinopMatcher::new(node, allow_power_of_two_plus_one)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddMatcher<
    BinopMatcher,
    const ADD_OPCODE: u32,
    const SUB_OPCODE: u32,
    const MUL_OPCODE: u32,
    const SHIFT_OPCODE: u32,
> {
    pub base: BinopMatcher,
    pub scale: i32,
    pub power_of_two_plus_one: bool,
}

pub type AddMatcherInt32BinopMatcher = AddMatcher<
    BinopMatcherInt32Matcher,
    { IrOpcodeValue::Int32Add as u32 },
    { IrOpcodeValue::Int32Sub as u32 },
    { IrOpcodeValue::Int32Mul as u32 },
    { IrOpcodeValue::Word32Shl as u32 },
>;

pub type AddMatcherInt64BinopMatcher = AddMatcher<
    BinopMatcherInt64Matcher,
    { IrOpcodeValue::Int64Add as u32 },
    { IrOpcodeValue::Int64Sub as u32 },
    { IrOpcodeValue::Int64Mul as u32 },
    { IrOpcodeValue::Word64Shl as u32 },
>;

impl AddMatcherInt32BinopMatcher {
    pub const ADD_OPCODE: IrOpcodeValue = IrOpcodeValue::Int32Add;

    pub const SUB_OPCODE: IrOpcodeValue = IrOpcodeValue::Int32Sub;
}

impl AddMatcherInt64BinopMatcher {
    pub const ADD_OPCODE: IrOpcodeValue = IrOpcodeValue::Int64Add;

    pub const SUB_OPCODE: IrOpcodeValue = IrOpcodeValue::Int64Sub;
}

impl<
    T: Copy,
    const N: u32,
    const M: u8,
    const ADD_OPCODE: u32,
    const SUB_OPCODE: u32,
    const MUL_OPCODE: u32,
    const SHIFT_OPCODE: u32,
> AddMatcher<BinopMatcher<IntMatcher<T, N>, M>, ADD_OPCODE, SUB_OPCODE, MUL_OPCODE, SHIFT_OPCODE>
{
    #[inline]
    pub unsafe fn construct_with_allow_input_swap<const K: u32, const L: u32>(
        this: *mut Self,
        node: *mut Node,
        allow_input_swap: bool,
    ) where
        ValueMatcher<T, N>: New,
        BinopMatcher<IntMatcher<T, N>, M>: PutConstantOnRight,
        ScaleMatcher<BinopMatcher<IntMatcher<T, N>, M>, MUL_OPCODE, SHIFT_OPCODE>: New_3,
    {
        BinopMatcher::<IntMatcher<T, N>, M>::construct_with_allow_input_swap(
            this as *mut BinopMatcher<IntMatcher<T, N>, M>,
            node,
            allow_input_swap,
        );
        (*this).scale = -1;
        (*this).power_of_two_plus_one = false;
        Self::initialize::<K, L>(this, node, allow_input_swap);
    }

    #[inline]
    pub unsafe fn construct<const K: u32, const L: u32>(this: *mut Self, node: *mut Node)
    where
        ValueMatcher<T, N>: New,
        BinopMatcher<IntMatcher<T, N>, M>: PutConstantOnRight,
        ScaleMatcher<BinopMatcher<IntMatcher<T, N>, M>, MUL_OPCODE, SHIFT_OPCODE>: New_3,
    {
        BinopMatcher::<IntMatcher<T, N>, M>::construct_with_allow_input_swap(
            this as *mut BinopMatcher<IntMatcher<T, N>, M>,
            node,
            Operator::has_property(Node::op(node), OperatorProperty::Commutative),
        );
        (*this).scale = -1;
        (*this).power_of_two_plus_one = false;
        Self::initialize::<K, L>(this, node, Operator::has_property(Node::op(node), OperatorProperty::Commutative));
    }

    #[inline]
    pub unsafe fn has_index_input(this: *const Self) -> bool { (*this).scale != -1 }

    #[inline]
    pub unsafe fn index_input(this: *const Self) -> *mut Node {
        Node::input_at(
            (*BinopMatcher::<IntMatcher<T, N>, M>::left(this as *const BinopMatcher<IntMatcher<T, N>, M>))
                .base
                .base
                .node(),
            0,
        )
    }

    #[inline]
    pub unsafe fn scale(this: *const Self) -> i32 { (*this).scale }

    #[inline]
    pub unsafe fn power_of_two_plus_one(this: *const Self) -> bool { (*this).power_of_two_plus_one }

    #[inline]
    pub unsafe fn initialize<const K: u32, const L: u32>(this: *mut Self, node: *mut Node, allow_input_swap: bool)
    where
        ScaleMatcher<BinopMatcher<IntMatcher<T, N>, M>, MUL_OPCODE, SHIFT_OPCODE>: New_3,
    {
        let left_matcher = <ScaleMatcher<BinopMatcher<IntMatcher<T, N>, M>, MUL_OPCODE, SHIFT_OPCODE> as New_3>::new(
            (*BinopMatcher::<IntMatcher<T, N>, M>::left(this as *const BinopMatcher<IntMatcher<T, N>, M>))
                .base
                .base
                .node(),
            true,
        );
        if left_matcher.matches() {
            (*this).scale = left_matcher.scale();
            (*this).power_of_two_plus_one = left_matcher.power_of_two_plus_one();
            return;
        }
        if !allow_input_swap {
            return;
        }
        let right_matcher = <ScaleMatcher<BinopMatcher<IntMatcher<T, N>, M>, MUL_OPCODE, SHIFT_OPCODE> as New_3>::new(
            (*BinopMatcher::<IntMatcher<T, N>, M>::right(this as *const BinopMatcher<IntMatcher<T, N>, M>))
                .base
                .base
                .node(),
            true,
        );
        if right_matcher.matches() {
            (*this).scale = right_matcher.scale();
            (*this).power_of_two_plus_one = right_matcher.power_of_two_plus_one();
            BinopMatcher::<IntMatcher<T, N>, M>::swap_inputs(this as *mut BinopMatcher<IntMatcher<T, N>, M>);
            return;
        }
        if (*BinopMatcher::<IntMatcher<T, N>, M>::left(this as *const BinopMatcher<IntMatcher<T, N>, M>))
            .base
            .base
            .opcode()
            != IrOpcodeValue::value(K)
            && (*BinopMatcher::<IntMatcher<T, N>, M>::left(this as *const BinopMatcher<IntMatcher<T, N>, M>))
                .base
                .base
                .opcode()
                != IrOpcodeValue::value(L)
            && ((*BinopMatcher::<IntMatcher<T, N>, M>::right(this as *const BinopMatcher<IntMatcher<T, N>, M>))
                .base
                .base
                .opcode()
                == IrOpcodeValue::value(L)
                || (*BinopMatcher::<IntMatcher<T, N>, M>::right(this as *const BinopMatcher<IntMatcher<T, N>, M>))
                    .base
                    .base
                    .opcode()
                    == IrOpcodeValue::value(K))
        {
            BinopMatcher::<IntMatcher<T, N>, M>::swap_inputs(this as *mut BinopMatcher<IntMatcher<T, N>, M>);
        }
    }
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum DisplacementMode {
    PositiveDisplacement,
    NegativeDisplacement,
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AddressOption {
    AllowNone = 0,
    AllowInputSwap = 1 << 0,
    AllowScale = 1 << 1,
    AllowAll,
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn bitor(lhs: AddressOption, rhs: AddressOption) -> Flags<AddressOption, u8> {
    flags::bitor::<AddressOption, u8>(<Flags<AddressOption, u8>>::from_flag_address_option(lhs), rhs)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaseWithIndexAndDisplacementMatcher<AddMatcher> {
    pub matches: bool,
    pub index: *mut Node,
    pub scale: i32,
    pub base: *mut Node,
    pub displacement: *mut Node,
    pub displacement_mode: DisplacementMode,
    pub _of: std::marker::PhantomData<AddMatcher>,
}

impl<T: Copy, const N: u32, const M: u8, const K: u32, const L: u32, const N2: u32, const N2_2: u32>
    BaseWithIndexAndDisplacementMatcher<AddMatcher<BinopMatcher<IntMatcher<T, N>, M>, K, L, N2, N2_2>>
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self
    where
        Self: Initialize,
    {
        let mut this = Self {
            matches: false,
            index: std::ptr::null_mut::<Node>(),
            scale: 0,
            base: std::ptr::null_mut::<Node>(),
            displacement: std::ptr::null_mut::<Node>(),
            displacement_mode: DisplacementMode::PositiveDisplacement,
            _of: std::marker::PhantomData,
        };
        <Self as Initialize>::initialize(
            &raw mut this,
            node,
            bitor(
                AddressOption::AllowScale,
                if Operator::has_property(Node::op(node), OperatorProperty::Commutative) {
                    AddressOption::AllowInputSwap
                } else {
                    AddressOption::AllowNone
                },
            ),
        );
        this
    }

    #[inline]
    pub unsafe fn matches(this: *const Self) -> bool { (*this).matches }

    #[inline]
    pub unsafe fn index(this: *const Self) -> *mut Node { (*this).index }

    #[inline]
    pub unsafe fn scale(this: *const Self) -> i32 { (*this).scale }

    #[inline]
    pub unsafe fn base(this: *const Self) -> *mut Node { (*this).base }

    #[inline]
    pub unsafe fn displacement(this: *const Self) -> *mut Node { (*this).displacement }

    #[inline]
    pub unsafe fn displacement_mode(this: *const Self) -> DisplacementMode { (*this).displacement_mode }

    /// Warning: When {node} is used by a Add/Sub instruction, this function does
    /// not guarantee the Add/Sub will be part of a addressing operand.
    #[inline]
    pub unsafe fn owned_by_addressing_operand(node: *mut Node) -> bool {
        let range = Node::use_edges(node);
        let mut begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let use_ = begin.deref();
            let from = use_.from();
            match Node::opcode(from) {
                IrOpcodeValue::Load
                | IrOpcodeValue::LoadImmutable
                | IrOpcodeValue::TrappingLoad
                | IrOpcodeValue::LoadTrapOnNull
                | IrOpcodeValue::Int32Add
                | IrOpcodeValue::Int64Add => {
                    // Skip addressing uses.
                }
                IrOpcodeValue::Int32Sub => {
                    // If the subtrahend is not a constant, it is not an addressing use.
                    if !matches!(Node::opcode(Node::input_at(from, 1)), IrOpcodeValue::Int32Constant) {
                        return false;
                    }
                }
                IrOpcodeValue::Int64Sub => {
                    // If the subtrahend is not a constant, it is not an addressing use.
                    if !matches!(Node::opcode(Node::input_at(from, 1)), IrOpcodeValue::Int64Constant) {
                        return false;
                    }
                }
                IrOpcodeValue::Store | IrOpcodeValue::TrappingStore | IrOpcodeValue::StoreTrapOnNull => {
                    // If the stored value is this node, it is not an addressing use.
                    if Node::input_at(from, 2) == node {
                        return false;
                    }
                }
                _ => {
                    // Non-addressing use found.
                    return false;
                }
            }
            UseEdgesIterator::inc(&raw mut begin);
        }
        true
    }
}

pub trait Initialize: Sized {
    unsafe fn initialize(this: *mut Self, node: *mut Node, options: Flags<AddressOption, u8>);
}

#[cfg(feature = "unittests")]
impl Initialize for BaseWithIndexAndDisplacementMatcher<AddMatcherInt32BinopMatcher> {
    #[inline(always)]
    unsafe fn initialize(this: *mut Self, node: *mut Node, options: Flags<AddressOption, u8>) {
        BaseWithIndexAndDisplacementMatcher::<AddMatcherInt32BinopMatcher>::initialize(this, node, options)
    }
}

#[cfg(feature = "unittests")]
impl Initialize for BaseWithIndexAndDisplacementMatcher<AddMatcherInt64BinopMatcher> {
    #[inline(always)]
    unsafe fn initialize(this: *mut Self, node: *mut Node, options: Flags<AddressOption, u8>) {
        BaseWithIndexAndDisplacementMatcher::<AddMatcherInt64BinopMatcher>::initialize(this, node, options)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchMatcher {
    pub base: NodeMatcher,
    pub if_true: *mut Node,
    pub if_false: *mut Node,
}

impl BranchMatcher {
    #[inline]
    pub unsafe fn matched(this: *const Self) -> bool { !(*this).if_true.is_null() && !(*this).if_false.is_null() }

    #[inline]
    pub unsafe fn branch(this: *const Self) -> *mut Node { (*this).base.node() }

    #[inline]
    pub unsafe fn if_true(this: *const Self) -> *mut Node { (*this).if_true }

    #[inline]
    pub unsafe fn if_false(this: *const Self) -> *mut Node { (*this).if_false }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DiamondMatcher {
    pub base: NodeMatcher,
    pub branch: *mut Node,
    pub if_true: *mut Node,
    pub if_false: *mut Node,
}

impl DiamondMatcher {
    #[inline]
    pub unsafe fn matched(this: *const Self) -> bool { !(*this).branch.is_null() }

    #[inline]
    pub unsafe fn branch(this: *const Self) -> *mut Node { (*this).branch }

    #[inline]
    pub unsafe fn if_true(this: *const Self) -> *mut Node { (*this).if_true }

    #[inline]
    pub unsafe fn if_false(this: *const Self) -> *mut Node { (*this).if_false }

    #[inline]
    pub unsafe fn merge(this: *const Self) -> *mut Node { (*this).base.node() }
}

impl NodeMatcher {
    pub unsafe fn is_comparison(this: *const Self) -> bool { IrOpcode::is_comparison_opcode((*this).opcode()) }
}

impl BranchMatcher {
    pub unsafe fn construct(this: *mut Self, branch: *mut Node) {
        *(this as *mut NodeMatcher) = NodeMatcher::new(branch);
        (*this).if_true = std::ptr::null_mut::<Node>();
        (*this).if_false = std::ptr::null_mut::<Node>();
        if !matches!(Node::opcode(branch), IrOpcodeValue::Branch) {
            return;
        }
        let range = Node::uses(branch);
        let mut begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let use_ = begin.deref();
            if matches!(Node::opcode(use_), IrOpcodeValue::IfTrue) {
                (*this).if_true = use_;
            } else if matches!(Node::opcode(use_), IrOpcodeValue::IfFalse) {
                (*this).if_false = use_;
            }
            UsesConstIterator::inc(&raw mut begin);
        }
    }
}

impl DiamondMatcher {
    pub unsafe fn construct(this: *mut Self, merge: *mut Node) {
        *(this as *mut NodeMatcher) = NodeMatcher::new(merge);
        (*this).branch = std::ptr::null_mut::<Node>();
        (*this).if_true = std::ptr::null_mut::<Node>();
        (*this).if_false = std::ptr::null_mut::<Node>();
        if Node::input_count(merge) != 2 {
            return;
        }
        if !matches!(Node::opcode(merge), IrOpcodeValue::Merge) {
            return;
        }
        let input0 = Node::input_at(merge, 0);
        if Node::input_count(input0) != 1 {
            return;
        }
        let input1 = Node::input_at(merge, 1);
        if Node::input_count(input1) != 1 {
            return;
        }
        let branch = Node::input_at(input0, 0);
        if branch != Node::input_at(input1, 0) {
            return;
        }
        if !matches!(Node::opcode(branch), IrOpcodeValue::Branch) {
            return;
        }
        if matches!(Node::opcode(input0), IrOpcodeValue::IfTrue)
            && matches!(Node::opcode(input1), IrOpcodeValue::IfFalse)
        {
            (*this).branch = branch;
            (*this).if_true = input0;
            (*this).if_false = input1;
        } else if matches!(Node::opcode(input0), IrOpcodeValue::IfFalse)
            && matches!(Node::opcode(input1), IrOpcodeValue::IfTrue)
        {
            (*this).branch = branch;
            (*this).if_true = input1;
            (*this).if_false = input0;
        }
    }
}
