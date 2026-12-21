// Copyright 2014 the V8 project authors. All rights reserved.
// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/node-matchers.cc, src/compiler/node-matchers.h

use crate::include::v8_maybe;
use crate::lib::math::{isnan, isnormal_f64};
use crate::lib::utility::swap_mut_int_matcher;
use crate::src::base::bits::is_power_of_two_usize;
use crate::src::base::bounds::{is_in_range, is_in_range_isize};
use crate::src::base::logging::check;
use crate::src::base::numbers::double::Double;
use crate::src::codegen::external_reference::{ExternalReference, eq};
use crate::src::codegen::machine_type::MachineRepresentation;
use crate::src::compiler::heap_refs::HeapObjectRef;
use crate::src::compiler::js_heap_broker::{JSHeapBroker, make_ref_assume_memory_fence_handle_heap_object};
use crate::src::compiler::node::Node;
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::{IrOpcode, IrOpcodeValue};
use crate::src::compiler::operator::{
    OpEqualTo, OpEqualToF32, OpEqualToF64, OpEqualToHandle, OpHash, OpHashF32, OpHashF64, OpHashHandle, Operator,
    OperatorProperty, op_parameter,
};
use crate::src::copies::lib::math::{signbit, signbit_f64};
use crate::src::copies::lib::utility::{swap_mut_float32_matcher, swap_mut_float64_matcher, swap_mut_heap_object_matcher};
use crate::src::handles::handles::Handle_2;
use crate::src::objects::heap_object::HeapObject;
use crate::src::utils::boxed_float::Float64;
use rt::{Place as _, Ptr, Text as _};
use std::marker::PhantomData;
#[cfg(feature = "unittests")]
use crate::src::base::flags::AddressOptions;
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::flags;

/// A pattern matcher for nodes.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeMatcher {
    pub node: Ptr<Node>,
}

impl NodeMatcher {
    #[inline]
    pub unsafe fn new(node: Ptr<Node>) -> Self { Self { node } }

    #[inline]
    pub unsafe fn node(self) -> Ptr<Node> { self.node }

    #[inline]
    pub unsafe fn op(self) -> Ptr<Operator> { self.node().op() }

    #[inline]
    pub unsafe fn opcode(self) -> IrOpcodeValue { self.node().opcode() }

    #[inline]
    pub unsafe fn has_property(self, property: OperatorProperty) -> bool { self.op().has_property(property) }

    #[inline]
    pub unsafe fn input_at(self, index: i32) -> Ptr<Node> { self.node().input_at(index) }

    #[inline]
    pub unsafe fn equals(self, node: Ptr<Node>) -> bool { self.node == node }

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
pub unsafe fn skip_value_identities(mut node: Ptr<Node>) -> Ptr<Node> {
    while NodeProperties::is_value_identity(node, node.p()) {}
    rt::dcheck!(!node.is_null());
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

rt::derives!([T: Copy, const OPCODE: u32] ValueMatcher<T, OPCODE>, base: NodeMatcher);

impl<T: Copy, const OPCODE: u32> ValueMatcher<T, OPCODE> {
    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        *self.p().cast::<NodeMatcher>().m() = other.base;
        self.m().resolved_value = other.resolved_value;
        self.m().has_resolved_value = other.has_resolved_value;
        self.p()
    }

    #[inline]
    pub unsafe fn new<U: Copy, V: Copy>(mut node: Ptr<Node>) -> Self
    where
        T: v8_maybe::New,
    {
        let mut this = Self {
            base: NodeMatcher::new(node),
            resolved_value: <T as v8_maybe::New>::new(),
            has_resolved_value: false,
        };
        node = skip_value_identities(node);
        this.has_resolved_value = node.opcode() as u32 == OPCODE;
        if this.has_resolved_value {
            this.resolved_value = *op_parameter::<T, U, V>(node.op());
        }
        this
    }

    #[inline]
    pub unsafe fn has_resolved_value(&self) -> bool { self.has_resolved_value }

    #[inline]
    pub unsafe fn has_resolved_value_2(self) -> bool { self.has_resolved_value }

    #[inline]
    pub unsafe fn resolved_value(&self) -> Ptr<T> {
        check!(self.has_resolved_value(), c"HasResolvedValue()");
        self.resolved_value.p()
    }

    #[inline]
    pub unsafe fn resolved_value_2(&self) -> Ptr<T> {
        check!(self.has_resolved_value_2(), c"HasResolvedValue()");
        self.resolved_value.p()
    }
}

impl ValueMatcher<f64, { IrOpcodeValue::NumberConstant as u32 }> {
    #[inline]
    pub unsafe fn from_f64(mut node: Ptr<Node>) -> Self {
        let mut this = Self { base: NodeMatcher::new(node), resolved_value: 0.0, has_resolved_value: false };
        node = skip_value_identities(node);
        this.has_resolved_value = matches!(node.opcode(), IrOpcodeValue::NumberConstant);
        if this.has_resolved_value {
            this.resolved_value = *op_parameter::<f64, OpEqualToF64, OpHashF64>(node.op());
        }
        this
    }
}

impl ValueMatcher<f32, { IrOpcodeValue::Float32Constant as u32 }> {
    #[inline]
    pub unsafe fn from_f32(mut node: Ptr<Node>) -> Self {
        let mut this = Self { base: NodeMatcher::new(node), resolved_value: 0.0, has_resolved_value: false };
        node = skip_value_identities(node);
        this.has_resolved_value = matches!(node.opcode(), IrOpcodeValue::Float32Constant);
        if this.has_resolved_value {
            this.resolved_value = *op_parameter::<f32, OpEqualToF32, OpHashF32>(node.op());
        }
        this
    }
}

impl ValueMatcher<i32, { IrOpcodeValue::Int32Constant as u32 }> {
    #[inline]
    pub unsafe fn from_i32(mut node: Ptr<Node>) -> Self {
        let mut this = Self { base: NodeMatcher::new(node), resolved_value: 0, has_resolved_value: false };
        node = skip_value_identities(node);
        this.has_resolved_value = matches!(node.opcode(), IrOpcodeValue::Int32Constant);
        if this.has_resolved_value {
            this.resolved_value = *op_parameter::<i32, OpEqualTo<i32>, OpHash<i32>>(node.op());
        }
        this
    }
}

rt::forward!(ValueMatcher<f64, { IrOpcodeValue::NumberConstant as u32 }> as New_3: new(node: Ptr<Node>) -> Self = Self::from_f64);
rt::forward!(ValueMatcher<f32, { IrOpcodeValue::Float32Constant as u32 }> as New_3: new(node: Ptr<Node>) -> Self = Self::from_f32);
rt::forward!(ValueMatcher<i32, { IrOpcodeValue::Int32Constant as u32 }> as New: new(node: Ptr<Node>) -> Self = Self::from_i32);

impl ValueMatcher<u32, { IrOpcodeValue::Int32Constant as u32 }> {
    #[inline]
    pub unsafe fn new_2(mut node: Ptr<Node>) -> Self {
        let mut this = Self { base: NodeMatcher::new(node), resolved_value: 0, has_resolved_value: false };
        node = skip_value_identities(node);
        this.has_resolved_value = matches!(node.opcode(), IrOpcodeValue::Int32Constant);
        if this.has_resolved_value {
            this.resolved_value = *op_parameter::<i32, OpEqualTo<i32>, OpHash<i32>>(node.op()) as u32;
        }
        this
    }
}

rt::forward!(ValueMatcher<u32, { IrOpcodeValue::Int32Constant as u32 }> as New: new(node: Ptr<Node>) -> Self = Self::new_2);

impl ValueMatcher<isize, { IrOpcodeValue::Int64Constant as u32 }> {
    #[inline]
    pub unsafe fn new_2(mut node: Ptr<Node>) -> Self {
        let mut this = Self { base: NodeMatcher::new(node), resolved_value: 0, has_resolved_value: false };
        node = skip_value_identities(node);
        if matches!(node.opcode(), IrOpcodeValue::Int32Constant) {
            this.resolved_value = *op_parameter::<i32, OpEqualTo<i32>, OpHash<i32>>(node.op()) as isize;
            this.has_resolved_value = true;
        } else if matches!(node.opcode(), IrOpcodeValue::Int64Constant) {
            this.resolved_value = *op_parameter::<isize, OpEqualTo<isize>, OpHash<isize>>(node.op());
            this.has_resolved_value = true;
        }
        this
    }
}

rt::forward!(ValueMatcher<isize, { IrOpcodeValue::Int64Constant as u32 }> as New: new(node: Ptr<Node>) -> Self = Self::new_2);

impl ValueMatcher<usize, { IrOpcodeValue::Int64Constant as u32 }> {
    #[inline]
    pub unsafe fn new_2(mut node: Ptr<Node>) -> Self {
        let mut this = Self { base: NodeMatcher::new(node), resolved_value: 0, has_resolved_value: false };
        node = skip_value_identities(node);
        if matches!(node.opcode(), IrOpcodeValue::Int32Constant) {
            this.resolved_value = *op_parameter::<i32, OpEqualTo<i32>, OpHash<i32>>(node.op()) as u32 as usize;
            this.has_resolved_value = true;
        } else if matches!(node.opcode(), IrOpcodeValue::Int64Constant) {
            this.resolved_value = *op_parameter::<isize, OpEqualTo<isize>, OpHash<isize>>(node.op()) as usize;
            this.has_resolved_value = true;
        }
        this
    }
}

rt::forward!(ValueMatcher<usize, { IrOpcodeValue::Int64Constant as u32 }> as New: new(node: Ptr<Node>) -> Self = Self::new_2);

/// A pattern matcher for integer constants.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntMatcher<T, const OPCODE: u32> {
    pub base: ValueMatcher<T, OPCODE>,
}

rt::derives!([T: Copy, const OPCODE: u32] IntMatcher<T, OPCODE>, base: ValueMatcher<T, OPCODE>);

pub type Int32Matcher = IntMatcher<i32, { IrOpcodeValue::Int32Constant as u32 }>;

impl<T: Copy, const OPCODE: u32> IntMatcher<T, OPCODE> {
    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        ValueMatcher::<T, OPCODE>::assign_move(self, other.cast());
        self.p()
    }

    #[inline]
    pub unsafe fn new(node: Ptr<Node>) -> Self
    where
        ValueMatcher<T, OPCODE>: New,
    {
        Self { base: <ValueMatcher<T, OPCODE> as New>::new(node) }
    }
}

pub type Int64Matcher = IntMatcher<isize, { IrOpcodeValue::Int64Constant as u32 }>;

pub type Uint32Matcher = IntMatcher<u32, { IrOpcodeValue::Int32Constant as u32 }>;

pub type Uint64Matcher = IntMatcher<usize, { IrOpcodeValue::Int64Constant as u32 }>;

impl Int32Matcher {
    #[inline]
    pub unsafe fn is(&self, value: Ptr<i32>) -> bool {
        self.base.has_resolved_value_2()
            && *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(self) == *value
    }

    #[inline]
    pub unsafe fn is_in_range(&self, low: Ptr<i32>, high: Ptr<i32>) -> bool {
        self.base.has_resolved_value_2()
            && is_in_range(
                *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(self),
                *low,
                *high,
            )
    }

    #[inline]
    pub unsafe fn is_multiple_of(&self, n: i32) -> bool {
        self.base.has_resolved_value_2()
            && rt::rem(*ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(self), n) == 0
    }

    #[inline]
    pub unsafe fn is_power_of2(&self) -> bool {
        self.base.has_resolved_value_2()
            && *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(self) > 0
            && (*ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(self)
                & (*ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(self))
                    .wrapping_sub(1))
                == 0
    }

    #[inline]
    pub unsafe fn is_negative_power_of2(&self) -> bool {
        self.base.has_resolved_value_2()
            && *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(self) < 0
            && (*ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(self) == i32::MIN
                || ((*ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(self))
                    .wrapping_neg()
                    & (*ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(self))
                        .wrapping_neg()
                        .wrapping_sub(1))
                    == 0)
    }

    #[inline]
    pub unsafe fn is_negative(&self) -> bool {
        self.base.has_resolved_value_2()
            && *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(self) < 0
    }
}

impl Int64Matcher {
    #[inline]
    pub unsafe fn is(&self, value: Ptr<isize>) -> bool {
        ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(self)
            && *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(self) == *value
    }

    #[inline]
    pub unsafe fn is_in_range(&self, low: Ptr<isize>, high: Ptr<isize>) -> bool {
        ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(self)
            && is_in_range_isize(
                *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(self),
                *low,
                *high,
            )
    }

    #[inline]
    pub unsafe fn is_multiple_of(&self, n: isize) -> bool {
        ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(self)
            && rt::rem(*ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(self), n) == 0
    }

    #[inline]
    pub unsafe fn is_power_of2(&self) -> bool {
        ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(self)
            && *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(self) > 0
            && (*ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(self)
                & (*ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(self))
                    .wrapping_sub(1))
                == 0
    }

    #[inline]
    pub unsafe fn is_negative_power_of2(&self) -> bool {
        ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(self)
            && *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(self) < 0
            && (*ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(self) == isize::MIN
                || ((*ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(self))
                    .wrapping_neg()
                    & (*ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(self))
                        .wrapping_neg()
                        .wrapping_sub(1))
                    == 0)
    }
}

impl Uint32Matcher {
    #[inline]
    pub unsafe fn is(&self, value: Ptr<u32>) -> bool {
        self.base.has_resolved_value_2()
            && *ValueMatcher::<u32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(self) == *value
    }
}

impl Uint64Matcher {
    #[inline]
    pub unsafe fn is(&self, value: Ptr<usize>) -> bool {
        ValueMatcher::<usize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(self)
            && *ValueMatcher::<usize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(self) == *value
    }
}

pub trait New: Sized {
    unsafe fn new(node: Ptr<Node>) -> Self;
}

impl<T: Copy, const OPCODE: u32> New_2 for IntMatcher<T, OPCODE>
where
    ValueMatcher<T, OPCODE>: New,
{
    #[inline(always)]
    unsafe fn new(node: Ptr<Node>) -> Self { IntMatcher::<T, OPCODE>::new(node) }
}

/// A pattern matcher for floating point constants.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FloatMatcher<T, const OPCODE: u32> {
    pub base: ValueMatcher<T, OPCODE>,
}

rt::derives!([T: Copy, const OPCODE: u32] FloatMatcher<T, OPCODE>, base: ValueMatcher<T, OPCODE>);

pub type NumberMatcher = FloatMatcher<f64, { IrOpcodeValue::NumberConstant as u32 }>;

pub type Float32Matcher = FloatMatcher<f32, { IrOpcodeValue::Float32Constant as u32 }>;

impl Float32Matcher {
    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        ValueMatcher::<f32, { IrOpcodeValue::Float32Constant as u32 }>::assign_move(self, other.cast());
        self.p()
    }

    #[inline]
    pub unsafe fn is(&self, value: Ptr<f32>) -> bool {
        self.base.has_resolved_value_2()
            && *ValueMatcher::<f32, { IrOpcodeValue::Float32Constant as u32 }>::resolved_value_2(self) == *value
    }

    #[inline]
    pub unsafe fn is_minus_zero(&self) -> bool {
        self.is(Ptr::to(&mut (0.0f64 as f32)))
            && signbit(*ValueMatcher::<f32, { IrOpcodeValue::Float32Constant as u32 }>::resolved_value_2(self))
    }

    #[inline]
    pub unsafe fn is_nan(&self) -> bool {
        self.base.has_resolved_value_2()
            && isnan(*ValueMatcher::<f32, { IrOpcodeValue::Float32Constant as u32 }>::resolved_value_2(self))
    }

    #[inline]
    pub unsafe fn is_zero(&self) -> bool {
        self.is(Ptr::to(&mut (0.0f64 as f32)))
            && !signbit(*ValueMatcher::<f32, { IrOpcodeValue::Float32Constant as u32 }>::resolved_value_2(self))
    }
}

impl<T: Copy, const OPCODE: u32> FloatMatcher<T, OPCODE> {
    #[inline]
    pub unsafe fn new(node: Ptr<Node>) -> Self
    where
        ValueMatcher<T, OPCODE>: New_3,
    {
        Self { base: <ValueMatcher<T, OPCODE> as New_3>::new(node) }
    }
}

impl NumberMatcher {
    #[inline]
    pub unsafe fn is(&self, value: Ptr<f64>) -> bool {
        ValueMatcher::<f64, { IrOpcodeValue::NumberConstant as u32 }>::has_resolved_value(self)
            && *ValueMatcher::<f64, { IrOpcodeValue::NumberConstant as u32 }>::resolved_value(self) == *value
    }

    #[inline]
    pub unsafe fn is_in_range(&self, low: Ptr<f64>, high: Ptr<f64>) -> bool {
        ValueMatcher::<f64, { IrOpcodeValue::NumberConstant as u32 }>::has_resolved_value(self)
            && *low <= *ValueMatcher::<f64, { IrOpcodeValue::NumberConstant as u32 }>::resolved_value(self)
            && *ValueMatcher::<f64, { IrOpcodeValue::NumberConstant as u32 }>::resolved_value(self) <= *high
    }

    #[inline]
    pub unsafe fn is_integer(&self) -> bool {
        ValueMatcher::<f64, { IrOpcodeValue::NumberConstant as u32 }>::has_resolved_value(self)
            && rt::math::nearbyint(*ValueMatcher::<f64, { IrOpcodeValue::NumberConstant as u32 }>::resolved_value(self))
                == *ValueMatcher::<f64, { IrOpcodeValue::NumberConstant as u32 }>::resolved_value(self)
    }
}

pub trait New_3: Sized {
    unsafe fn new(node: Ptr<Node>) -> Self;
}

impl<T: Copy, const OPCODE: u32> New_2 for FloatMatcher<T, OPCODE>
where
    ValueMatcher<T, OPCODE>: New_3,
{
    #[inline(always)]
    unsafe fn new(node: Ptr<Node>) -> Self { FloatMatcher::<T, OPCODE>::new(node) }
}

/// A pattern matcher for floating point constants.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Float64Matcher {
    pub base: ValueMatcher<Float64, { IrOpcodeValue::Float64Constant as u32 }>,
}

rt::derives!(Float64Matcher, base: ValueMatcher<Float64, { IrOpcodeValue::Float64Constant as u32 }>);

impl Float64Matcher {
    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        ValueMatcher::<Float64, { IrOpcodeValue::Float64Constant as u32 }>::assign_move(self, other.cast());
        self.p()
    }

    #[inline]
    pub unsafe fn new(node: Ptr<Node>) -> Self {
        Self { base: ValueMatcher::new::<OpEqualTo<Float64>, OpHash<Float64>>(node) }
    }

    #[inline]
    pub unsafe fn scalar_value(&self) -> f64 { self.resolved_value().get_scalar() }

    #[inline]
    pub unsafe fn is(&self, value: Ptr<f64>) -> bool {
        // Compare double with scalar_value so that we get IEEE comparison semantics.
        self.has_resolved_value() && self.scalar_value() == *value
    }

    #[inline]
    pub unsafe fn is_minus_zero(&self) -> bool { self.is(Ptr::to(&mut 0.0)) && signbit_f64(self.scalar_value()) }

    #[inline]
    pub unsafe fn is_nan(&self) -> bool { self.has_resolved_value() && self.resolved_value().is_nan() }

    #[inline]
    pub unsafe fn is_zero(&self) -> bool { self.is(Ptr::to(&mut 0.0)) && !signbit_f64(self.scalar_value()) }

    #[inline]
    pub unsafe fn is_normal(&self) -> bool { self.has_resolved_value() && isnormal_f64(self.scalar_value()) }

    #[inline]
    pub unsafe fn is_positive_or_negative_power_of2(&self) -> bool {
        if !self.has_resolved_value() || self.scalar_value() == 0.0 {
            return false;
        }
        let value = Double::from_usize(self.resolved_value().get_bits());
        !value.is_infinite() && is_power_of_two_usize(value.significand())
    }
}

rt::forward!(Float64Matcher as New_2: new(node: Ptr<Node>) -> Self = Self::new);

/// A pattern matcher for heap object constants.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapObjectMatcher {
    pub base: ValueMatcher<Handle_2<HeapObject>, { IrOpcodeValue::HeapConstant as u32 }>,
}

rt::derives!(HeapObjectMatcher, base: ValueMatcher<Handle_2<HeapObject>, { IrOpcodeValue::HeapConstant as u32 }>);

impl HeapObjectMatcher {
    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        ValueMatcher::<Handle_2<HeapObject>, { IrOpcodeValue::HeapConstant as u32 }>::assign_move(self, other.cast());
        self.p()
    }

    #[inline]
    pub unsafe fn new(node: Ptr<Node>) -> Self {
        Self {
            base: ValueMatcher::new::<OpEqualToHandle<Handle_2<HeapObject>>, OpHashHandle<Handle_2<HeapObject>>>(node),
        }
    }

    #[inline]
    pub unsafe fn is(&self, value: Ptr<Handle_2<HeapObject>>) -> bool {
        self.has_resolved_value() && self.resolved_value().base.address() == value.base.address()
    }

    #[inline]
    pub unsafe fn ref_(&self, broker: Ptr<JSHeapBroker>) -> HeapObjectRef {
        // TODO(jgruber,chromium:1209798): Using ASSUME_MEMORY_FENCE works around
        // the fact that the graph stores handles (and not refs). The assumption is
        // that any handle inserted into the graph is safe to read; but we don't
        // preserve the reason why it is safe to read. Thus we must over-approximate
        // here and assume the existence of a memory fence. In the future, we should
        // consider having the graph store ObjectRefs or ObjectData pointer instead,
        // which would make new ref construction here unnecessary.
        make_ref_assume_memory_fence_handle_heap_object(broker, *self.resolved_value())
    }
}

rt::forward!(HeapObjectMatcher as New_2: new(node: Ptr<Node>) -> Self = Self::new);

/// A pattern matcher for external reference constants.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalReferenceMatcher {
    pub base: ValueMatcher<ExternalReference, { IrOpcodeValue::ExternalConstant as u32 }>,
}

rt::derives!(ExternalReferenceMatcher, base: ValueMatcher<ExternalReference, { IrOpcodeValue::ExternalConstant as u32 }>);

impl ExternalReferenceMatcher {
    #[inline]
    pub unsafe fn new(node: Ptr<Node>) -> Self {
        Self { base: ValueMatcher::new::<OpEqualTo<ExternalReference>, OpHash<ExternalReference>>(node) }
    }

    #[inline]
    pub unsafe fn is(&self, value: Ptr<ExternalReference>) -> bool {
        self.has_resolved_value() && eq(*self.resolved_value(), *value)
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

rt::derives!([Left: Copy, const REP: u8] BinopMatcher<Left, REP>, base: NodeMatcher);

pub type Float64BinopMatcher = BinopMatcher<Float64Matcher, { MachineRepresentation::Float64 as u8 }>;

pub type Float32BinopMatcher = BinopMatcher<Float32Matcher, { MachineRepresentation::Float32 as u8 }>;

pub type HeapObjectBinopMatcher = BinopMatcher<HeapObjectMatcher, { MachineRepresentation::Tagged as u8 }>;

pub type Int32BinopMatcher = BinopMatcher<Int32Matcher, { MachineRepresentation::Word32 as u8 }>;

pub type Int64BinopMatcher = BinopMatcher<Int64Matcher, { MachineRepresentation::Word64 as u8 }>;

pub type Uint32BinopMatcher = BinopMatcher<Uint32Matcher, { MachineRepresentation::Word32 as u8 }>;

pub type Uint64BinopMatcher = BinopMatcher<Uint64Matcher, { MachineRepresentation::Word64 as u8 }>;

impl<Left: Copy, const REP: u8> BinopMatcher<Left, REP> {
    #[inline]
    pub unsafe fn construct(&self, node: Ptr<Node>)
    where
        Left: New_2,
        Self: PutConstantOnRight,
    {
        *self.p().cast::<NodeMatcher>().m() = NodeMatcher::new(node);
        self.m().left = <Left as New_2>::new(self.input_at(0));
        self.m().right = <Left as New_2>::new(self.input_at(1));
        if self.has_property(OperatorProperty::Commutative) {
            <Self as PutConstantOnRight>::put_constant_on_right(self);
        }
    }

    #[inline]
    pub unsafe fn left(&self) -> Ptr<Left> { self.left.p() }

    #[inline]
    pub unsafe fn right(&self) -> Ptr<Left> { self.right.p() }

    #[inline]
    pub unsafe fn put_constant_on_right<T: Copy, const N: u32>(&self)
    where
        Self: SwapInputs,
    {
        if self.left().cast::<ValueMatcher<T, N>>().has_resolved_value()
            && !self.right().cast::<ValueMatcher<T, N>>().has_resolved_value()
        {
            <Self as SwapInputs>::swap_inputs(self);
        }
    }
}

impl<T: Copy, const N: u32, const REP: u8> BinopMatcher<IntMatcher<T, N>, REP> {
    #[inline]
    pub unsafe fn construct_with_allow_input_swap(&self, node: Ptr<Node>, allow_input_swap: bool)
    where
        ValueMatcher<T, N>: New,
        Self: PutConstantOnRight,
    {
        *self.p().cast::<NodeMatcher>().m() = NodeMatcher::new(node);
        self.m().left = IntMatcher::<T, N>::new(self.input_at(0));
        self.m().right = IntMatcher::<T, N>::new(self.input_at(1));
        if allow_input_swap {
            <Self as PutConstantOnRight>::put_constant_on_right(self);
        }
    }

    #[inline]
    pub unsafe fn left_equals_right(&self) -> bool { self.left().node() == self.right().node() }

    #[inline]
    pub unsafe fn owns_input(&self, input: Ptr<Node>) -> bool {
        let range = input.uses();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let use_ = begin.deref();
            if use_ != self.node() {
                return false;
            }
            begin.inc();
        }
        true
    }

    #[inline]
    pub unsafe fn swap_inputs(&self) {
        swap_mut_int_matcher(self.left.p(), self.right.p());
        // TODO(turbofan): This modification should notify the reducers using
        // BinopMatcher. Alternatively, all reducers (especially value numbering)
        // could ignore the ordering for commutative binops.
        self.node().replace_input(0, self.left().node());
        self.node().replace_input(1, self.right().node());
    }
}

impl Float64BinopMatcher {
    #[inline]
    pub unsafe fn is_foldable(&self) -> bool { self.left().has_resolved_value() && self.right().has_resolved_value() }

    #[inline]
    pub unsafe fn swap_inputs(&self) {
        swap_mut_float64_matcher(self.left.p(), self.right.p());
        // TODO(turbofan): This modification should notify the reducers using
        // BinopMatcher. Alternatively, all reducers (especially value numbering)
        // could ignore the ordering for commutative binops.
        self.base.node().replace_input(0, self.left().node());
        self.base.node().replace_input(1, self.right().node());
    }
}

impl Float32BinopMatcher {
    #[inline]
    pub unsafe fn is_foldable(&self) -> bool {
        self.left().base.has_resolved_value_2() && self.right().base.has_resolved_value_2()
    }

    #[inline]
    pub unsafe fn swap_inputs(&self) {
        swap_mut_float32_matcher(self.left.p(), self.right.p());
        // TODO(turbofan): This modification should notify the reducers using
        // BinopMatcher. Alternatively, all reducers (especially value numbering)
        // could ignore the ordering for commutative binops.
        self.base.node().replace_input(0, self.left().base.base.node());
        self.base.node().replace_input(1, self.right().base.base.node());
    }

    #[inline]
    pub unsafe fn put_constant_on_right_float32_matcher(&self) {
        if self.left().base.has_resolved_value_2() && !self.right().base.has_resolved_value_2() {
            self.swap_inputs();
        }
    }
}

impl<T: Copy>
    BinopMatcher<IntMatcher<T, { IrOpcodeValue::Int32Constant as u32 }>, { MachineRepresentation::Word32 as u8 }>
{
    #[inline]
    pub unsafe fn is_foldable(&self) -> bool {
        self.left().has_resolved_value_2() && self.right().has_resolved_value_2()
    }

    #[inline]
    pub unsafe fn put_constant_on_right_2(&self) {
        if self.left().has_resolved_value_2() && !self.right().has_resolved_value_2() {
            self.swap_inputs();
        }
    }
}

impl Int64BinopMatcher {
    #[inline]
    pub unsafe fn is_foldable_int64_matcher(&self) -> bool {
        ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(&*self.left())
            && ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(&*self.right())
    }
}

impl Uint64BinopMatcher {
    #[inline]
    pub unsafe fn is_foldable_uint64_matcher(&self) -> bool {
        ValueMatcher::<usize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(&*self.left())
            && ValueMatcher::<usize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(&*self.right())
    }
}

impl HeapObjectBinopMatcher {
    #[inline]
    pub unsafe fn swap_inputs(&self) {
        swap_mut_heap_object_matcher(self.left.p(), self.right.p());
        // TODO(turbofan): This modification should notify the reducers using
        // BinopMatcher. Alternatively, all reducers (especially value numbering)
        // could ignore the ordering for commutative binops.
        self.base.node().replace_input(0, self.left().node());
        self.base.node().replace_input(1, self.right().node());
    }
}

pub trait New_2: Sized {
    unsafe fn new(node: Ptr<Node>) -> Self;
}

pub trait PutConstantOnRight: Sized {
    unsafe fn put_constant_on_right(&self);
}

rt::forward!(Float64BinopMatcher as SwapInputs: swap_inputs(&self) = Self::swap_inputs);
rt::forward!(HeapObjectBinopMatcher as SwapInputs: swap_inputs(&self) = Self::swap_inputs);

impl<T: Copy, const N: u32, const REP: u8> SwapInputs for BinopMatcher<IntMatcher<T, N>, REP> {
    #[inline(always)]
    unsafe fn swap_inputs(&self) { BinopMatcher::<IntMatcher<T, N>, REP>::swap_inputs(self) }
}

pub trait SwapInputs: Sized {
    unsafe fn swap_inputs(&self);
}

rt::forward!(Float64BinopMatcher as PutConstantOnRight: put_constant_on_right(&self) = Self::put_constant_on_right::<Float64, { IrOpcodeValue::Float64Constant as u32 }>);
rt::forward!(HeapObjectBinopMatcher as PutConstantOnRight: put_constant_on_right(&self) = Self::put_constant_on_right::<Handle_2<HeapObject>, { IrOpcodeValue::HeapConstant as u32 }>);

impl<T: Copy> PutConstantOnRight
    for BinopMatcher<IntMatcher<T, { IrOpcodeValue::Int64Constant as u32 }>, { MachineRepresentation::Word64 as u8 }>
{
    #[inline(always)]
    unsafe fn put_constant_on_right(&self) {
        BinopMatcher::<IntMatcher<T, { IrOpcodeValue::Int64Constant as u32 }>, { MachineRepresentation::Word64 as u8 }>::put_constant_on_right::<T, { IrOpcodeValue::Int64Constant as u32 }>(self)
    }
}

rt::forward!(Float32BinopMatcher as PutConstantOnRight: put_constant_on_right(&self) = Self::put_constant_on_right_float32_matcher);

impl<T: Copy> PutConstantOnRight
    for BinopMatcher<IntMatcher<T, { IrOpcodeValue::Int32Constant as u32 }>, { MachineRepresentation::Word32 as u8 }>
{
    #[inline(always)]
    unsafe fn put_constant_on_right(&self) {
        BinopMatcher::<IntMatcher<T, { IrOpcodeValue::Int32Constant as u32 }>, { MachineRepresentation::Word32 as u8 }>::put_constant_on_right_2(self)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScaleMatcher<BinopMatcher, const MUL_OPCODE: u32, const SHIFT_OPCODE: u32> {
    pub scale: i32,
    pub power_of_two_plus_one: bool,
    pub _of: PhantomData<BinopMatcher>,
}

pub type Int32ScaleMatcher =
    ScaleMatcher<Int32BinopMatcher, { IrOpcodeValue::Int32Mul as u32 }, { IrOpcodeValue::Word32Shl as u32 }>;

pub type Int64ScaleMatcher =
    ScaleMatcher<Int64BinopMatcher, { IrOpcodeValue::Int64Mul as u32 }, { IrOpcodeValue::Word64Shl as u32 }>;

impl Int32ScaleMatcher {
    #[inline]
    pub unsafe fn new(node: Ptr<Node>, allow_power_of_two_plus_one: bool) -> Self {
        let mut this = Self { scale: -1, power_of_two_plus_one: false, _of: PhantomData };
        if node.input_count() < 2 {
            return this;
        }
        rt::local!(m = Int32BinopMatcher::construct(node));
        if matches!(node.opcode(), IrOpcodeValue::Word32Shl) {
            if m.right().base.has_resolved_value_2() {
                let value =
                    *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(&*m.right());
                if value >= 0 && value <= 3 {
                    this.scale = value;
                }
            }
        } else if matches!(node.opcode(), IrOpcodeValue::Int32Mul) {
            if m.right().base.has_resolved_value_2() {
                let value =
                    *ValueMatcher::<i32, { IrOpcodeValue::Int32Constant as u32 }>::resolved_value_2(&*m.right());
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

impl Int64ScaleMatcher {
    #[inline]
    pub unsafe fn new(node: Ptr<Node>, allow_power_of_two_plus_one: bool) -> Self {
        let mut this = Self { scale: -1, power_of_two_plus_one: false, _of: PhantomData };
        if node.input_count() < 2 {
            return this;
        }
        rt::local!(m = Int64BinopMatcher::construct(node));
        if matches!(node.opcode(), IrOpcodeValue::Word64Shl) {
            if ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(&*m.right()) {
                let value =
                    *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(&*m.right());
                if value >= 0 && value <= 3 {
                    this.scale = value as i32;
                }
            }
        } else if matches!(node.opcode(), IrOpcodeValue::Int64Mul) {
            if ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(&*m.right()) {
                let value =
                    *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(&*m.right());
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

rt::forward!(Int32ScaleMatcher as NewWithAllowPowerOfTwoPlusOne: new(node: Ptr<Node>, allow_power_of_two_plus_one: bool) -> Self = Self::new);
rt::forward!(Int64ScaleMatcher as NewWithAllowPowerOfTwoPlusOne: new(node: Ptr<Node>, allow_power_of_two_plus_one: bool) -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddMatcher<
    BinopMatcher_2,
    const ADD_OPCODE: u32,
    const SUB_OPCODE: u32,
    const MUL_OPCODE: u32,
    const SHIFT_OPCODE: u32,
> {
    pub base: BinopMatcher_2,
    pub scale: i32,
    pub power_of_two_plus_one: bool,
}

rt::derives!([BinopMatcher_2: Copy, const ADD_OPCODE: u32, const SUB_OPCODE: u32, const MUL_OPCODE: u32, const SHIFT_OPCODE: u32] AddMatcher<BinopMatcher_2, ADD_OPCODE, SUB_OPCODE, MUL_OPCODE, SHIFT_OPCODE>, base: BinopMatcher_2);

pub type Int32AddMatcher = AddMatcher<
    Int32BinopMatcher,
    { IrOpcodeValue::Int32Add as u32 },
    { IrOpcodeValue::Int32Sub as u32 },
    { IrOpcodeValue::Int32Mul as u32 },
    { IrOpcodeValue::Word32Shl as u32 },
>;

pub type Int64AddMatcher = AddMatcher<
    Int64BinopMatcher,
    { IrOpcodeValue::Int64Add as u32 },
    { IrOpcodeValue::Int64Sub as u32 },
    { IrOpcodeValue::Int64Mul as u32 },
    { IrOpcodeValue::Word64Shl as u32 },
>;

impl Int32AddMatcher {
    pub const ADD_OPCODE: IrOpcodeValue = IrOpcodeValue::Int32Add;

    pub const SUB_OPCODE: IrOpcodeValue = IrOpcodeValue::Int32Sub;
}

impl Int64AddMatcher {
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
        &self,
        node: Ptr<Node>,
        allow_input_swap: bool,
    ) where
        ValueMatcher<T, N>: New,
        BinopMatcher<IntMatcher<T, N>, M>: PutConstantOnRight,
        ScaleMatcher<BinopMatcher<IntMatcher<T, N>, M>, MUL_OPCODE, SHIFT_OPCODE>: NewWithAllowPowerOfTwoPlusOne,
    {
        BinopMatcher::<IntMatcher<T, N>, M>::construct_with_allow_input_swap(self, node, allow_input_swap);
        self.m().scale = -1;
        self.m().power_of_two_plus_one = false;
        self.initialize::<K, L>(node, allow_input_swap);
    }

    #[inline]
    pub unsafe fn construct<const K: u32, const L: u32>(&self, node: Ptr<Node>)
    where
        ValueMatcher<T, N>: New,
        BinopMatcher<IntMatcher<T, N>, M>: PutConstantOnRight,
        ScaleMatcher<BinopMatcher<IntMatcher<T, N>, M>, MUL_OPCODE, SHIFT_OPCODE>: NewWithAllowPowerOfTwoPlusOne,
    {
        BinopMatcher::<IntMatcher<T, N>, M>::construct_with_allow_input_swap(
            self,
            node,
            node.op().has_property(OperatorProperty::Commutative),
        );
        self.m().scale = -1;
        self.m().power_of_two_plus_one = false;
        self.initialize::<K, L>(node, node.op().has_property(OperatorProperty::Commutative));
    }

    #[inline]
    pub unsafe fn has_index_input(&self) -> bool { self.scale != -1 }

    #[inline]
    // DCHECK(has_index_input());
    pub unsafe fn index_input(&self) -> Ptr<Node> { self.left().node().input_at(0) }

    #[inline]
    // DCHECK(has_index_input());
    pub unsafe fn scale(&self) -> i32 { self.scale }

    #[inline]
    pub unsafe fn power_of_two_plus_one(&self) -> bool { self.power_of_two_plus_one }

    #[inline]
    pub unsafe fn initialize<const K: u32, const L: u32>(&self, node: Ptr<Node>, allow_input_swap: bool)
    where
        ScaleMatcher<BinopMatcher<IntMatcher<T, N>, M>, MUL_OPCODE, SHIFT_OPCODE>: NewWithAllowPowerOfTwoPlusOne,
    {
        let left_matcher = <ScaleMatcher<BinopMatcher<IntMatcher<T, N>, M>, MUL_OPCODE, SHIFT_OPCODE> as NewWithAllowPowerOfTwoPlusOne>::new(self.left().node(), true);
        if left_matcher.matches() {
            self.m().scale = left_matcher.scale();
            self.m().power_of_two_plus_one = left_matcher.power_of_two_plus_one();
            return;
        }
        if !allow_input_swap {
            return;
        }
        let right_matcher = <ScaleMatcher<BinopMatcher<IntMatcher<T, N>, M>, MUL_OPCODE, SHIFT_OPCODE> as NewWithAllowPowerOfTwoPlusOne>::new(self.right().node(), true);
        if right_matcher.matches() {
            self.m().scale = right_matcher.scale();
            self.m().power_of_two_plus_one = right_matcher.power_of_two_plus_one();
            self.swap_inputs();
            return;
        }
        if self.left().opcode() != IrOpcodeValue::from_raw(K)
            && self.left().opcode() != IrOpcodeValue::from_raw(L)
            && (self.right().opcode() == IrOpcodeValue::from_raw(L)
                || self.right().opcode() == IrOpcodeValue::from_raw(K))
        {
            self.swap_inputs();
        }
    }
}

pub trait NewWithAllowPowerOfTwoPlusOne: Sized {
    unsafe fn new(node: Ptr<Node>, allow_power_of_two_plus_one: bool) -> Self;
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
pub unsafe fn bitor(lhs: AddressOption, rhs: AddressOption) -> AddressOptions {
    flags::bitor(AddressOptions::from_flag_address_option(lhs), rhs)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaseWithIndexAndDisplacementMatcher<AddMatcher> {
    pub matches: bool,
    pub index: Ptr<Node>,
    pub scale: i32,
    pub base: Ptr<Node>,
    pub displacement: Ptr<Node>,
    pub displacement_mode: DisplacementMode,
    pub _of: PhantomData<AddMatcher>,
}

pub type BaseWithIndexAndDisplacement32Matcher = BaseWithIndexAndDisplacementMatcher<Int32AddMatcher>;

pub type BaseWithIndexAndDisplacement64Matcher = BaseWithIndexAndDisplacementMatcher<Int64AddMatcher>;

impl<T: Copy, const N: u32, const M: u8, const K: u32, const L: u32, const N2: u32, const N2_2: u32>
    BaseWithIndexAndDisplacementMatcher<AddMatcher<BinopMatcher<IntMatcher<T, N>, M>, K, L, N2, N2_2>>
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn new(node: Ptr<Node>) -> Self
    where
        Self: Initialize,
    {
        let this = Self {
            matches: false,
            index: Ptr::null(),
            scale: 0,
            base: Ptr::null(),
            displacement: Ptr::null(),
            displacement_mode: DisplacementMode::PositiveDisplacement,
            _of: PhantomData,
        };
        <Self as Initialize>::initialize(
            &this,
            node,
            bitor(
                AddressOption::AllowScale,
                if node.op().has_property(OperatorProperty::Commutative) {
                    AddressOption::AllowInputSwap
                } else {
                    AddressOption::AllowNone
                },
            ),
        );
        this
    }

    #[inline]
    pub unsafe fn matches(&self) -> bool { self.matches }

    #[inline]
    pub unsafe fn index(&self) -> Ptr<Node> { self.index }

    #[inline]
    pub unsafe fn scale(&self) -> i32 { self.scale }

    #[inline]
    pub unsafe fn base(&self) -> Ptr<Node> { self.base }

    #[inline]
    pub unsafe fn displacement(&self) -> Ptr<Node> { self.displacement }

    #[inline]
    pub unsafe fn displacement_mode(&self) -> DisplacementMode { self.displacement_mode }

    /// Warning: When {node} is used by a Add/Sub instruction, this function does
    /// not guarantee the Add/Sub will be part of a addressing operand.
    #[inline]
    pub unsafe fn owned_by_addressing_operand(node: Ptr<Node>) -> bool {
        let range = node.use_edges();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let use_ = begin.deref();
            let from = use_.from();
            match from.opcode() {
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
                    if !matches!(from.input_at(1).opcode(), IrOpcodeValue::Int32Constant) {
                        return false;
                    }
                }
                IrOpcodeValue::Int64Sub => {
                    // If the subtrahend is not a constant, it is not an addressing use.
                    if !matches!(from.input_at(1).opcode(), IrOpcodeValue::Int64Constant) {
                        return false;
                    }
                }
                IrOpcodeValue::Store | IrOpcodeValue::TrappingStore | IrOpcodeValue::StoreTrapOnNull => {
                    // If the stored value is this node, it is not an addressing use.
                    if from.input_at(2) == node {
                        return false;
                    }
                }
                _ => {
                    // Non-addressing use found.
                    return false;
                }
            }
            begin.inc();
        }
        true
    }
}

#[cfg(feature = "unittests")]
pub trait Initialize: Sized {
    unsafe fn initialize(&self, node: Ptr<Node>, options: AddressOptions);
}

#[cfg(feature = "unittests")]
rt::forward!(BaseWithIndexAndDisplacement32Matcher as Initialize: initialize(&self, node: Ptr<Node>, options: AddressOptions) = Self::initialize);
#[cfg(feature = "unittests")]
rt::forward!(BaseWithIndexAndDisplacement64Matcher as Initialize: initialize(&self, node: Ptr<Node>, options: AddressOptions) = Self::initialize);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchMatcher {
    pub base: NodeMatcher,
    pub if_true: Ptr<Node>,
    pub if_false: Ptr<Node>,
}

rt::derives!(BranchMatcher, base: NodeMatcher);

impl BranchMatcher {
    #[inline]
    pub unsafe fn matched(&self) -> bool { !self.if_true.is_null() && !self.if_false.is_null() }

    #[inline]
    pub unsafe fn branch(&self) -> Ptr<Node> { self.node() }

    #[inline]
    pub unsafe fn if_true(&self) -> Ptr<Node> { self.if_true }

    #[inline]
    pub unsafe fn if_false(&self) -> Ptr<Node> { self.if_false }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DiamondMatcher {
    pub base: NodeMatcher,
    pub branch: Ptr<Node>,
    pub if_true: Ptr<Node>,
    pub if_false: Ptr<Node>,
}

rt::derives!(DiamondMatcher, base: NodeMatcher);

impl DiamondMatcher {
    #[inline]
    pub unsafe fn matched(&self) -> bool { !self.branch.is_null() }

    #[inline]
    pub unsafe fn branch(&self) -> Ptr<Node> { self.branch }

    #[inline]
    pub unsafe fn if_true(&self) -> Ptr<Node> { self.if_true }

    #[inline]
    pub unsafe fn if_false(&self) -> Ptr<Node> { self.if_false }

    #[inline]
    pub unsafe fn merge(&self) -> Ptr<Node> { self.node() }
}

impl NodeMatcher {
    pub unsafe fn is_comparison(&self) -> bool { IrOpcode::is_comparison_opcode(self.opcode()) }
}

impl BranchMatcher {
    pub unsafe fn construct(&self, branch: Ptr<Node>) {
        *self.p().cast::<NodeMatcher>().m() = NodeMatcher::new(branch);
        self.m().if_true = Ptr::null();
        self.m().if_false = Ptr::null();
        if !matches!(branch.opcode(), IrOpcodeValue::Branch) {
            return;
        }
        let range = branch.uses();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let use_ = begin.deref();
            if matches!(use_.opcode(), IrOpcodeValue::IfTrue) {
                rt::dcheck!(self.if_true.is_null());
                self.m().if_true = use_;
            } else if matches!(use_.opcode(), IrOpcodeValue::IfFalse) {
                rt::dcheck!(self.if_false.is_null());
                self.m().if_false = use_;
            }
            begin.inc();
        }
    }
}

impl DiamondMatcher {
    pub unsafe fn construct(&self, merge: Ptr<Node>) {
        *self.p().cast::<NodeMatcher>().m() = NodeMatcher::new(merge);
        self.m().branch = Ptr::null();
        self.m().if_true = Ptr::null();
        self.m().if_false = Ptr::null();
        if merge.input_count() != 2 {
            return;
        }
        if !matches!(merge.opcode(), IrOpcodeValue::Merge) {
            return;
        }
        let input0 = merge.input_at(0);
        if input0.input_count() != 1 {
            return;
        }
        let input1 = merge.input_at(1);
        if input1.input_count() != 1 {
            return;
        }
        let branch = input0.input_at(0);
        if branch != input1.input_at(0) {
            return;
        }
        if !matches!(branch.opcode(), IrOpcodeValue::Branch) {
            return;
        }
        if matches!(input0.opcode(), IrOpcodeValue::IfTrue) && matches!(input1.opcode(), IrOpcodeValue::IfFalse) {
            self.m().branch = branch;
            self.m().if_true = input0;
            self.m().if_false = input1;
        } else if matches!(input0.opcode(), IrOpcodeValue::IfFalse) && matches!(input1.opcode(), IrOpcodeValue::IfTrue)
        {
            self.m().branch = branch;
            self.m().if_true = input1;
            self.m().if_false = input0;
        }
    }
}
