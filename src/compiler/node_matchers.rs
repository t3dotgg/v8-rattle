// Copyright 2014 the V8 project authors. All rights reserved.
// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/node-matchers.cc, src/compiler/node-matchers.h

use crate::lib::__math::traits::{isnan, isnormal_f64};
use crate::src::base::bits::IsPowerOfTwo_usize;
use crate::src::base::bounds::{IsInRange_i32_i32, IsInRange_isize_isize};
use crate::src::base::logging::V8_Fatal;
use crate::src::base::numbers::double::Double;
use crate::src::codegen::external_reference::{ExternalReference, op_eq};
use crate::src::compiler::heap_refs::HeapObjectRef;
use crate::src::compiler::js_heap_broker::{JSHeapBroker, MakeRefAssumeMemoryFence_HeapObject};
use crate::src::compiler::node::{Node, Node_Uses_const_iterator};
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::{IrOpcode, IrOpcode_Value};
use crate::src::compiler::operator::{
    OpParameter_ExternalReference, OpParameter_Float64, OpParameter_Handle_HeapObject, OpParameter_f32,
    OpParameter_f64, OpParameter_i32, OpParameter_isize, Operator, Operator_Property,
};
use crate::src::copies::lib::__math::traits::{signbit_void, signbit_void_f64};
use crate::src::copies::lib::__utility::swap::{
    swap_Float32Matcher, swap_Float64Matcher, swap_HeapObjectMatcher, swap_Int32Matcher, swap_Int64Matcher,
    swap_Uint32Matcher, swap_Uint64Matcher,
};
use crate::src::handles::handles::Handle_HeapObject;
use crate::src::utils::boxed_float::Float64;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::src::base::flags::{AddressOptions, op_or_AddressOptions_ref_AddressOption};

impl NodeMatcher {
    pub unsafe fn IsComparison(this: *const Self) -> bool { IrOpcode::IsComparisonOpcode((*this).opcode()) }
}

impl BranchMatcher {
    pub unsafe fn ctor(this: *mut Self, branch: *mut Node) {
        *(this as *mut NodeMatcher) = NodeMatcher::new(branch);
        (*this).if_true_ = std::ptr::null_mut::<Node>();
        (*this).if_false_ = std::ptr::null_mut::<Node>();
        if Node::opcode(branch) as i32 != IrOpcode::kBranch as i32 {
            return;
        }
        let range_1 = Node::uses(branch);
        let mut begin_1: Node_Uses_const_iterator = range_1.begin();
        let end_1: Node_Uses_const_iterator = range_1.end();
        while begin_1.op_ne(end_1) {
            let use_: *mut Node = begin_1.op_deref();
            if Node::opcode(use_) as i32 == IrOpcode::kIfTrue as i32 {
                (*this).if_true_ = use_;
            } else if Node::opcode(use_) as i32 == IrOpcode::kIfFalse as i32 {
                (*this).if_false_ = use_;
            }
            Node_Uses_const_iterator::op_inc(&raw mut begin_1);
        }
    }
}

impl DiamondMatcher {
    pub unsafe fn ctor(this: *mut Self, merge: *mut Node) {
        *(this as *mut NodeMatcher) = NodeMatcher::new(merge);
        (*this).branch_ = std::ptr::null_mut::<Node>();
        (*this).if_true_ = std::ptr::null_mut::<Node>();
        (*this).if_false_ = std::ptr::null_mut::<Node>();
        if Node::InputCount(merge) != 2 {
            return;
        }
        if Node::opcode(merge) as i32 != IrOpcode::kMerge as i32 {
            return;
        }
        let input0 = Node::InputAt(merge, 0);
        if Node::InputCount(input0) != 1 {
            return;
        }
        let input1 = Node::InputAt(merge, 1);
        if Node::InputCount(input1) != 1 {
            return;
        }
        let branch = Node::InputAt(input0, 0);
        if branch != Node::InputAt(input1, 0) {
            return;
        }
        if Node::opcode(branch) as i32 != IrOpcode::kBranch as i32 {
            return;
        }
        if Node::opcode(input0) as i32 == IrOpcode::kIfTrue as i32
            && Node::opcode(input1) as i32 == IrOpcode::kIfFalse as i32
        {
            (*this).branch_ = branch;
            (*this).if_true_ = input0;
            (*this).if_false_ = input1;
        } else if Node::opcode(input0) as i32 == IrOpcode::kIfFalse as i32
            && Node::opcode(input1) as i32 == IrOpcode::kIfTrue as i32
        {
            (*this).branch_ = branch;
            (*this).if_true_ = input1;
            (*this).if_false_ = input0;
        }
    }
}

// A pattern matcher for nodes.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeMatcher {
    pub node_: *mut Node,
}

impl NodeMatcher {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }

    #[inline]
    pub unsafe fn node(self) -> *mut Node { self.node_ }

    #[inline]
    pub unsafe fn op(self) -> *const Operator { Node::op(self.node()) }

    #[inline]
    pub unsafe fn opcode(self) -> IrOpcode_Value { Node::opcode(self.node()) }

    #[inline]
    pub unsafe fn HasProperty(self, property: Operator_Property) -> bool { Operator::HasProperty(self.op(), property) }

    #[inline]
    pub unsafe fn InputAt(self, index: i32) -> *mut Node { Node::InputAt(self.node(), index) }

    #[inline]
    pub unsafe fn Equals(self, node: *const Node) -> bool { self.node_ as *const Node == node }

    #[inline]
    pub unsafe fn IsAllocate(self) -> bool { self.opcode() as i32 == IrOpcode::kAllocate as i32 }

    #[inline]
    pub unsafe fn IsBitcastTaggedToWordForTagAndSmiBits(self) -> bool {
        self.opcode() as i32 == IrOpcode::kBitcastTaggedToWordForTagAndSmiBits as i32
    }

    #[inline]
    pub unsafe fn IsBitcastWordToTaggedSigned(self) -> bool {
        self.opcode() as i32 == IrOpcode::kBitcastWordToTaggedSigned as i32
    }

    #[inline]
    pub unsafe fn IsBooleanNot(self) -> bool { self.opcode() as i32 == IrOpcode::kBooleanNot as i32 }

    #[inline]
    pub unsafe fn IsChangeBitToTagged(self) -> bool { self.opcode() as i32 == IrOpcode::kChangeBitToTagged as i32 }

    #[inline]
    pub unsafe fn IsChangeFloat32ToFloat64(self) -> bool {
        self.opcode() as i32 == IrOpcode::kChangeFloat32ToFloat64 as i32
    }

    #[inline]
    pub unsafe fn IsChangeFloat64OrUndefinedToTagged(self) -> bool {
        self.opcode() as i32 == IrOpcode::kChangeFloat64OrUndefinedToTagged as i32
    }

    #[inline]
    pub unsafe fn IsChangeFloat64ToInt64(self) -> bool {
        self.opcode() as i32 == IrOpcode::kChangeFloat64ToInt64 as i32
    }

    #[inline]
    pub unsafe fn IsChangeFloat64ToTagged(self) -> bool {
        self.opcode() as i32 == IrOpcode::kChangeFloat64ToTagged as i32
    }

    #[inline]
    pub unsafe fn IsChangeFloat64ToTaggedPointer(self) -> bool {
        self.opcode() as i32 == IrOpcode::kChangeFloat64ToTaggedPointer as i32
    }

    #[inline]
    pub unsafe fn IsChangeInt31ToTaggedSigned(self) -> bool {
        self.opcode() as i32 == IrOpcode::kChangeInt31ToTaggedSigned as i32
    }

    #[inline]
    pub unsafe fn IsChangeInt32ToFloat64(self) -> bool {
        self.opcode() as i32 == IrOpcode::kChangeInt32ToFloat64 as i32
    }

    #[inline]
    pub unsafe fn IsChangeInt32ToInt64(self) -> bool { self.opcode() as i32 == IrOpcode::kChangeInt32ToInt64 as i32 }

    #[inline]
    pub unsafe fn IsChangeInt32ToTagged(self) -> bool { self.opcode() as i32 == IrOpcode::kChangeInt32ToTagged as i32 }

    #[inline]
    pub unsafe fn IsChangeInt64ToFloat64(self) -> bool {
        self.opcode() as i32 == IrOpcode::kChangeInt64ToFloat64 as i32
    }

    #[inline]
    pub unsafe fn IsChangeTaggedSignedToInt32(self) -> bool {
        self.opcode() as i32 == IrOpcode::kChangeTaggedSignedToInt32 as i32
    }

    #[inline]
    pub unsafe fn IsChangeTaggedToBit(self) -> bool { self.opcode() as i32 == IrOpcode::kChangeTaggedToBit as i32 }

    #[inline]
    pub unsafe fn IsChangeTaggedToTaggedPointer(self) -> bool {
        self.opcode() as i32 == IrOpcode::kChangeTaggedToTaggedPointer as i32
    }

    #[inline]
    pub unsafe fn IsChangeTaggedToTaggedSigned(self) -> bool {
        self.opcode() as i32 == IrOpcode::kChangeTaggedToTaggedSigned as i32
    }

    #[inline]
    pub unsafe fn IsChangeUint32ToFloat64(self) -> bool {
        self.opcode() as i32 == IrOpcode::kChangeUint32ToFloat64 as i32
    }

    #[inline]
    pub unsafe fn IsChangeUint32ToTagged(self) -> bool {
        self.opcode() as i32 == IrOpcode::kChangeUint32ToTagged as i32
    }

    #[inline]
    pub unsafe fn IsChangeUint32ToUint64(self) -> bool {
        self.opcode() as i32 == IrOpcode::kChangeUint32ToUint64 as i32
    }

    #[inline]
    pub unsafe fn IsCheckClosure(self) -> bool { self.opcode() as i32 == IrOpcode::kCheckClosure as i32 }

    #[inline]
    pub unsafe fn IsCheckHeapObject(self) -> bool { self.opcode() as i32 == IrOpcode::kCheckHeapObject as i32 }

    #[inline]
    pub unsafe fn IsCheckSmi(self) -> bool { self.opcode() as i32 == IrOpcode::kCheckSmi as i32 }

    #[inline]
    pub unsafe fn IsFloat32RoundDown(self) -> bool { self.opcode() as i32 == IrOpcode::kFloat32RoundDown as i32 }

    #[inline]
    pub unsafe fn IsFloat64RoundDown(self) -> bool { self.opcode() as i32 == IrOpcode::kFloat64RoundDown as i32 }

    #[inline]
    pub unsafe fn IsHeapConstant(self) -> bool { self.opcode() as i32 == IrOpcode::kHeapConstant as i32 }

    #[inline]
    pub unsafe fn IsInt32Add(self) -> bool { self.opcode() as i32 == IrOpcode::kInt32Add as i32 }

    #[inline]
    pub unsafe fn IsInt32Constant(self) -> bool { self.opcode() as i32 == IrOpcode::kInt32Constant as i32 }

    #[inline]
    pub unsafe fn IsInt32Mul(self) -> bool { self.opcode() as i32 == IrOpcode::kInt32Mul as i32 }

    #[inline]
    pub unsafe fn IsInt32Sub(self) -> bool { self.opcode() as i32 == IrOpcode::kInt32Sub as i32 }

    #[inline]
    pub unsafe fn IsInt64Add(self) -> bool { self.opcode() as i32 == IrOpcode::kInt64Add as i32 }

    #[inline]
    pub unsafe fn IsInt64Constant(self) -> bool { self.opcode() as i32 == IrOpcode::kInt64Constant as i32 }

    #[inline]
    pub unsafe fn IsInt64Mul(self) -> bool { self.opcode() as i32 == IrOpcode::kInt64Mul as i32 }

    #[inline]
    pub unsafe fn IsInt64Sub(self) -> bool { self.opcode() as i32 == IrOpcode::kInt64Sub as i32 }

    #[inline]
    pub unsafe fn IsJSCreate(self) -> bool { self.opcode() as i32 == IrOpcode::kJSCreate as i32 }

    #[inline]
    pub unsafe fn IsJSCreateClosure(self) -> bool { self.opcode() as i32 == IrOpcode::kJSCreateClosure as i32 }

    #[inline]
    pub unsafe fn IsLoad(self) -> bool { self.opcode() as i32 == IrOpcode::kLoad as i32 }

    #[inline]
    pub unsafe fn IsPhi(self) -> bool { self.opcode() as i32 == IrOpcode::kPhi as i32 }

    #[inline]
    pub unsafe fn IsStore(self) -> bool { self.opcode() as i32 == IrOpcode::kStore as i32 }

    #[inline]
    pub unsafe fn IsTruncateInt64ToInt32(self) -> bool {
        self.opcode() as i32 == IrOpcode::kTruncateInt64ToInt32 as i32
    }

    #[inline]
    pub unsafe fn IsWord32And(self) -> bool { self.opcode() as i32 == IrOpcode::kWord32And as i32 }

    #[inline]
    pub unsafe fn IsWord32Equal(self) -> bool { self.opcode() as i32 == IrOpcode::kWord32Equal as i32 }

    #[inline]
    pub unsafe fn IsWord32Or(self) -> bool { self.opcode() as i32 == IrOpcode::kWord32Or as i32 }

    #[inline]
    pub unsafe fn IsWord32Sar(self) -> bool { self.opcode() as i32 == IrOpcode::kWord32Sar as i32 }

    #[inline]
    pub unsafe fn IsWord32Shl(self) -> bool { self.opcode() as i32 == IrOpcode::kWord32Shl as i32 }

    #[inline]
    pub unsafe fn IsWord32Shr(self) -> bool { self.opcode() as i32 == IrOpcode::kWord32Shr as i32 }

    #[inline]
    pub unsafe fn IsWord32Xor(self) -> bool { self.opcode() as i32 == IrOpcode::kWord32Xor as i32 }

    #[inline]
    pub unsafe fn IsWord64And(self) -> bool { self.opcode() as i32 == IrOpcode::kWord64And as i32 }

    #[inline]
    pub unsafe fn IsWord64Sar(self) -> bool { self.opcode() as i32 == IrOpcode::kWord64Sar as i32 }

    #[inline]
    pub unsafe fn IsWord64Shl(self) -> bool { self.opcode() as i32 == IrOpcode::kWord64Shl as i32 }

    #[inline]
    pub unsafe fn IsWord64Shr(self) -> bool { self.opcode() as i32 == IrOpcode::kWord64Shr as i32 }

    #[inline]
    pub unsafe fn IsWord64Xor(self) -> bool { self.opcode() as i32 == IrOpcode::kWord64Xor as i32 }
}

#[inline]
pub unsafe fn SkipValueIdentities(mut node: *mut Node) -> *mut Node {
    while NodeProperties::IsValueIdentity(node, &raw mut node) {}
    node
}

// A pattern matcher for arbitrary value constants.
//
// Note that value identities on the input node are skipped when matching. The
// resolved value may not be a parameter of the input node. The node() method
// returns the unmodified input node. This is by design, as reducers may wish to
// match value constants but delay reducing the node until a later phase.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueMatcher_f64_23 {
    pub base: NodeMatcher,
    pub resolved_value_: f64,
    pub has_resolved_value_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueMatcher_f32_30 {
    pub base: NodeMatcher,
    pub resolved_value_: f32,
    pub has_resolved_value_: bool,
}

impl ValueMatcher_f32_30 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        *(this as *mut NodeMatcher) = (*p1).base;
        (*this).resolved_value_ = (*p1).resolved_value_;
        (*this).has_resolved_value_ = (*p1).has_resolved_value_;
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueMatcher_i32_27 {
    pub base: NodeMatcher,
    pub resolved_value_: i32,
    pub has_resolved_value_: bool,
}

impl ValueMatcher_i32_27 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        *(this as *mut NodeMatcher) = (*p1).base;
        (*this).resolved_value_ = (*p1).resolved_value_;
        (*this).has_resolved_value_ = (*p1).has_resolved_value_;
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueMatcher_isize_28 {
    pub base: NodeMatcher,
    pub resolved_value_: isize,
    pub has_resolved_value_: bool,
}

impl ValueMatcher_isize_28 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        *(this as *mut NodeMatcher) = (*p1).base;
        (*this).resolved_value_ = (*p1).resolved_value_;
        (*this).has_resolved_value_ = (*p1).has_resolved_value_;
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueMatcher_u32_27 {
    pub base: NodeMatcher,
    pub resolved_value_: u32,
    pub has_resolved_value_: bool,
}

impl ValueMatcher_u32_27 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        *(this as *mut NodeMatcher) = (*p1).base;
        (*this).resolved_value_ = (*p1).resolved_value_;
        (*this).has_resolved_value_ = (*p1).has_resolved_value_;
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueMatcher_usize_28 {
    pub base: NodeMatcher,
    pub resolved_value_: usize,
    pub has_resolved_value_: bool,
}

impl ValueMatcher_usize_28 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        *(this as *mut NodeMatcher) = (*p1).base;
        (*this).resolved_value_ = (*p1).resolved_value_;
        (*this).has_resolved_value_ = (*p1).has_resolved_value_;
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueMatcher_ExternalReference_22 {
    pub base: NodeMatcher,
    pub resolved_value_: ExternalReference,
    pub has_resolved_value_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueMatcher_Float64_31 {
    pub base: NodeMatcher,
    pub resolved_value_: Float64,
    pub has_resolved_value_: bool,
}

impl ValueMatcher_Float64_31 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        *(this as *mut NodeMatcher) = (*p1).base;
        (*this).resolved_value_ = (*p1).resolved_value_;
        (*this).has_resolved_value_ = (*p1).has_resolved_value_;
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueMatcher_Handle_HeapObject_25 {
    pub base: NodeMatcher,
    pub resolved_value_: Handle_HeapObject,
    pub has_resolved_value_: bool,
}

impl ValueMatcher_Handle_HeapObject_25 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        *(this as *mut NodeMatcher) = (*p1).base;
        (*this).resolved_value_ = (*p1).resolved_value_;
        (*this).has_resolved_value_ = (*p1).has_resolved_value_;
        this
    }
}

impl ValueMatcher_f64_23 {
    #[inline]
    pub unsafe fn new(mut node: *mut Node) -> Self {
        let mut this = Self { base: NodeMatcher::new(node), resolved_value_: 0.0, has_resolved_value_: false };
        node = SkipValueIdentities(node);
        this.has_resolved_value_ = Node::opcode(node) as i32 == 23;
        if this.has_resolved_value_ {
            this.resolved_value_ = *OpParameter_f64(Node::op(node));
        }
        this
    }
}

impl ValueMatcher_f32_30 {
    #[inline]
    pub unsafe fn new(mut node: *mut Node) -> Self {
        let mut this = Self { base: NodeMatcher::new(node), resolved_value_: 0.0, has_resolved_value_: false };
        node = SkipValueIdentities(node);
        this.has_resolved_value_ = Node::opcode(node) as i32 == 30;
        if this.has_resolved_value_ {
            this.resolved_value_ = *OpParameter_f32(Node::op(node));
        }
        this
    }
}

impl ValueMatcher_i32_27 {
    #[inline]
    pub unsafe fn new(mut node: *mut Node) -> Self {
        let mut this = Self { base: NodeMatcher::new(node), resolved_value_: 0, has_resolved_value_: false };
        node = SkipValueIdentities(node);
        this.has_resolved_value_ = Node::opcode(node) as i32 == 27;
        if this.has_resolved_value_ {
            this.resolved_value_ = *OpParameter_i32(Node::op(node));
        }
        this
    }
}

impl ValueMatcher_ExternalReference_22 {
    #[inline]
    pub unsafe fn new(mut node: *mut Node) -> Self {
        let mut this = Self {
            base: NodeMatcher::new(node),
            resolved_value_: ExternalReference::new(),
            has_resolved_value_: false,
        };
        node = SkipValueIdentities(node);
        this.has_resolved_value_ = Node::opcode(node) as i32 == 22;
        if this.has_resolved_value_ {
            this.resolved_value_ = *OpParameter_ExternalReference(Node::op(node));
        }
        this
    }
}

impl ValueMatcher_Float64_31 {
    #[inline]
    pub unsafe fn new(mut node: *mut Node) -> Self {
        let mut this =
            Self { base: NodeMatcher::new(node), resolved_value_: Float64::new(), has_resolved_value_: false };
        node = SkipValueIdentities(node);
        this.has_resolved_value_ = Node::opcode(node) as i32 == 31;
        if this.has_resolved_value_ {
            this.resolved_value_ = *OpParameter_Float64(Node::op(node));
        }
        this
    }
}

impl ValueMatcher_Handle_HeapObject_25 {
    #[inline]
    pub unsafe fn new(mut node: *mut Node) -> Self {
        let mut this = Self {
            base: NodeMatcher::new(node),
            resolved_value_: Handle_HeapObject::new(),
            has_resolved_value_: false,
        };
        node = SkipValueIdentities(node);
        this.has_resolved_value_ = Node::opcode(node) as i32 == 25;
        if this.has_resolved_value_ {
            this.resolved_value_ = *OpParameter_Handle_HeapObject(Node::op(node));
        }
        this
    }
}

impl ValueMatcher_f64_23 {
    #[inline]
    pub unsafe fn HasResolvedValue(this: *const Self) -> bool { (*this).has_resolved_value_ }
}

impl ValueMatcher_f32_30 {
    #[inline]
    pub unsafe fn HasResolvedValue(self) -> bool { self.has_resolved_value_ }
}

impl ValueMatcher_i32_27 {
    #[inline]
    pub unsafe fn HasResolvedValue(self) -> bool { self.has_resolved_value_ }
}

impl ValueMatcher_isize_28 {
    #[inline]
    pub unsafe fn HasResolvedValue(this: *const Self) -> bool { (*this).has_resolved_value_ }
}

impl ValueMatcher_u32_27 {
    #[inline]
    pub unsafe fn HasResolvedValue(self) -> bool { self.has_resolved_value_ }
}

impl ValueMatcher_usize_28 {
    #[inline]
    pub unsafe fn HasResolvedValue(this: *const Self) -> bool { (*this).has_resolved_value_ }
}

impl ValueMatcher_ExternalReference_22 {
    #[inline]
    pub unsafe fn HasResolvedValue(this: *const Self) -> bool { (*this).has_resolved_value_ }
}

impl ValueMatcher_Float64_31 {
    #[inline]
    pub unsafe fn HasResolvedValue(this: *const Self) -> bool { (*this).has_resolved_value_ }
}

impl ValueMatcher_Handle_HeapObject_25 {
    #[inline]
    pub unsafe fn HasResolvedValue(this: *const Self) -> bool { (*this).has_resolved_value_ }
}

impl ValueMatcher_f64_23 {
    #[inline]
    pub unsafe fn ResolvedValue(this: *const Self) -> *const f64 {
        rt::check!(Self::HasResolvedValue(this), V8_Fatal, c"HasResolvedValue()");
        &raw const (*this).resolved_value_
    }
}

impl ValueMatcher_f32_30 {
    #[inline]
    pub unsafe fn ResolvedValue(this: *const Self) -> *const f32 {
        rt::check!((*this).HasResolvedValue(), V8_Fatal, c"HasResolvedValue()");
        &raw const (*this).resolved_value_
    }
}

impl ValueMatcher_i32_27 {
    #[inline]
    pub unsafe fn ResolvedValue(this: *const Self) -> *const i32 {
        rt::check!((*this).HasResolvedValue(), V8_Fatal, c"HasResolvedValue()");
        &raw const (*this).resolved_value_
    }
}

impl ValueMatcher_isize_28 {
    #[inline]
    pub unsafe fn ResolvedValue(this: *const Self) -> *const isize {
        rt::check!(Self::HasResolvedValue(this), V8_Fatal, c"HasResolvedValue()");
        &raw const (*this).resolved_value_
    }
}

impl ValueMatcher_u32_27 {
    #[inline]
    pub unsafe fn ResolvedValue(this: *const Self) -> *const u32 {
        rt::check!((*this).HasResolvedValue(), V8_Fatal, c"HasResolvedValue()");
        &raw const (*this).resolved_value_
    }
}

impl ValueMatcher_usize_28 {
    #[inline]
    pub unsafe fn ResolvedValue(this: *const Self) -> *const usize {
        rt::check!(Self::HasResolvedValue(this), V8_Fatal, c"HasResolvedValue()");
        &raw const (*this).resolved_value_
    }
}

impl ValueMatcher_ExternalReference_22 {
    #[inline]
    pub unsafe fn ResolvedValue(this: *const Self) -> *const ExternalReference {
        rt::check!(Self::HasResolvedValue(this), V8_Fatal, c"HasResolvedValue()");
        &raw const (*this).resolved_value_
    }
}

impl ValueMatcher_Float64_31 {
    #[inline]
    pub unsafe fn ResolvedValue(this: *const Self) -> *const Float64 {
        rt::check!(Self::HasResolvedValue(this), V8_Fatal, c"HasResolvedValue()");
        &raw const (*this).resolved_value_
    }
}

impl ValueMatcher_Handle_HeapObject_25 {
    #[inline]
    pub unsafe fn ResolvedValue(this: *const Self) -> *const Handle_HeapObject {
        rt::check!(Self::HasResolvedValue(this), V8_Fatal, c"HasResolvedValue()");
        &raw const (*this).resolved_value_
    }
}

impl ValueMatcher_u32_27 {
    #[inline]
    pub unsafe fn new(mut node: *mut Node) -> Self {
        let mut this = Self { base: NodeMatcher::new(node), resolved_value_: 0, has_resolved_value_: false };
        node = SkipValueIdentities(node);
        this.has_resolved_value_ = Node::opcode(node) as i32 == IrOpcode::kInt32Constant as i32;
        if this.has_resolved_value_ {
            this.resolved_value_ = *OpParameter_i32(Node::op(node)) as u32;
        }
        this
    }
}

impl ValueMatcher_isize_28 {
    #[inline]
    pub unsafe fn new(mut node: *mut Node) -> Self {
        let mut this = Self { base: NodeMatcher::new(node), resolved_value_: 0, has_resolved_value_: false };
        node = SkipValueIdentities(node);
        if Node::opcode(node) as i32 == IrOpcode::kInt32Constant as i32 {
            this.resolved_value_ = *OpParameter_i32(Node::op(node)) as isize;
            this.has_resolved_value_ = true;
        } else if Node::opcode(node) as i32 == IrOpcode::kInt64Constant as i32 {
            this.resolved_value_ = *OpParameter_isize(Node::op(node));
            this.has_resolved_value_ = true;
        }
        this
    }
}

impl ValueMatcher_usize_28 {
    #[inline]
    pub unsafe fn new(mut node: *mut Node) -> Self {
        let mut this = Self { base: NodeMatcher::new(node), resolved_value_: 0, has_resolved_value_: false };
        node = SkipValueIdentities(node);
        if Node::opcode(node) as i32 == IrOpcode::kInt32Constant as i32 {
            this.resolved_value_ = *OpParameter_i32(Node::op(node)) as u32 as usize;
            this.has_resolved_value_ = true;
        } else if Node::opcode(node) as i32 == IrOpcode::kInt64Constant as i32 {
            this.resolved_value_ = *OpParameter_isize(Node::op(node)) as usize;
            this.has_resolved_value_ = true;
        }
        this
    }
}

// A pattern matcher for integer constants.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Int32Matcher {
    pub base: ValueMatcher_i32_27,
}

impl Int32Matcher {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        ValueMatcher_i32_27::op_assign(this as *mut ValueMatcher_i32_27, p1 as *mut ValueMatcher_i32_27);
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Int64Matcher {
    pub base: ValueMatcher_isize_28,
}

impl Int64Matcher {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        ValueMatcher_isize_28::op_assign(this as *mut ValueMatcher_isize_28, p1 as *mut ValueMatcher_isize_28);
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Uint32Matcher {
    pub base: ValueMatcher_u32_27,
}

impl Uint32Matcher {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        ValueMatcher_u32_27::op_assign(this as *mut ValueMatcher_u32_27, p1 as *mut ValueMatcher_u32_27);
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Uint64Matcher {
    pub base: ValueMatcher_usize_28,
}

impl Uint64Matcher {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        ValueMatcher_usize_28::op_assign(this as *mut ValueMatcher_usize_28, p1 as *mut ValueMatcher_usize_28);
        this
    }
}

impl Int32Matcher {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { base: ValueMatcher_i32_27::new(node) } }
}

impl Int64Matcher {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { base: ValueMatcher_isize_28::new(node) } }
}

impl Uint32Matcher {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { base: ValueMatcher_u32_27::new(node) } }
}

impl Uint64Matcher {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { base: ValueMatcher_usize_28::new(node) } }
}

impl Int32Matcher {
    #[inline]
    pub unsafe fn Is(this: *const Self, value: *const i32) -> bool {
        (*this).base.HasResolvedValue()
            && *ValueMatcher_i32_27::ResolvedValue(this as *const ValueMatcher_i32_27) == *value
    }
}

impl Int64Matcher {
    #[inline]
    pub unsafe fn Is(this: *const Self, value: *const isize) -> bool {
        ValueMatcher_isize_28::HasResolvedValue(this as *const ValueMatcher_isize_28)
            && *ValueMatcher_isize_28::ResolvedValue(this as *const ValueMatcher_isize_28) == *value
    }
}

impl Uint32Matcher {
    #[inline]
    pub unsafe fn Is(this: *const Self, value: *const u32) -> bool {
        (*this).base.HasResolvedValue()
            && *ValueMatcher_u32_27::ResolvedValue(this as *const ValueMatcher_u32_27) == *value
    }
}

impl Uint64Matcher {
    #[inline]
    pub unsafe fn Is(this: *const Self, value: *const usize) -> bool {
        ValueMatcher_usize_28::HasResolvedValue(this as *const ValueMatcher_usize_28)
            && *ValueMatcher_usize_28::ResolvedValue(this as *const ValueMatcher_usize_28) == *value
    }
}

impl Int32Matcher {
    #[inline]
    pub unsafe fn IsInRange(this: *const Self, low: *const i32, high: *const i32) -> bool {
        (*this).base.HasResolvedValue()
            && IsInRange_i32_i32(*ValueMatcher_i32_27::ResolvedValue(this as *const ValueMatcher_i32_27), *low, *high)
    }
}

impl Int64Matcher {
    #[inline]
    pub unsafe fn IsInRange(this: *const Self, low: *const isize, high: *const isize) -> bool {
        ValueMatcher_isize_28::HasResolvedValue(this as *const ValueMatcher_isize_28)
            && IsInRange_isize_isize(
                *ValueMatcher_isize_28::ResolvedValue(this as *const ValueMatcher_isize_28),
                *low,
                *high,
            )
    }
}

impl Int32Matcher {
    #[inline]
    pub unsafe fn IsMultipleOf(this: *const Self, n: i32) -> bool {
        (*this).base.HasResolvedValue()
            && rt::rem(*ValueMatcher_i32_27::ResolvedValue(this as *const ValueMatcher_i32_27), n) == 0
    }
}

impl Int64Matcher {
    #[inline]
    pub unsafe fn IsMultipleOf(this: *const Self, n: isize) -> bool {
        ValueMatcher_isize_28::HasResolvedValue(this as *const ValueMatcher_isize_28)
            && rt::rem(*ValueMatcher_isize_28::ResolvedValue(this as *const ValueMatcher_isize_28), n) == 0
    }
}

impl Int32Matcher {
    #[inline]
    pub unsafe fn IsPowerOf2(this: *const Self) -> bool {
        (*this).base.HasResolvedValue()
            && *ValueMatcher_i32_27::ResolvedValue(this as *const ValueMatcher_i32_27) > 0
            && (*ValueMatcher_i32_27::ResolvedValue(this as *const ValueMatcher_i32_27)
                & (*ValueMatcher_i32_27::ResolvedValue(this as *const ValueMatcher_i32_27)).wrapping_sub(1))
                == 0
    }
}

impl Int64Matcher {
    #[inline]
    pub unsafe fn IsPowerOf2(this: *const Self) -> bool {
        ValueMatcher_isize_28::HasResolvedValue(this as *const ValueMatcher_isize_28)
            && *ValueMatcher_isize_28::ResolvedValue(this as *const ValueMatcher_isize_28) > 0
            && (*ValueMatcher_isize_28::ResolvedValue(this as *const ValueMatcher_isize_28)
                & (*ValueMatcher_isize_28::ResolvedValue(this as *const ValueMatcher_isize_28)).wrapping_sub(1))
                == 0
    }
}

impl Int32Matcher {
    #[inline]
    pub unsafe fn IsNegativePowerOf2(this: *const Self) -> bool {
        (*this).base.HasResolvedValue()
            && *ValueMatcher_i32_27::ResolvedValue(this as *const ValueMatcher_i32_27) < 0
            && (*ValueMatcher_i32_27::ResolvedValue(this as *const ValueMatcher_i32_27) == i32::MIN
                || ((*ValueMatcher_i32_27::ResolvedValue(this as *const ValueMatcher_i32_27)).wrapping_neg()
                    & (*ValueMatcher_i32_27::ResolvedValue(this as *const ValueMatcher_i32_27))
                        .wrapping_neg()
                        .wrapping_sub(1))
                    == 0)
    }
}

impl Int64Matcher {
    #[inline]
    pub unsafe fn IsNegativePowerOf2(this: *const Self) -> bool {
        ValueMatcher_isize_28::HasResolvedValue(this as *const ValueMatcher_isize_28)
            && *ValueMatcher_isize_28::ResolvedValue(this as *const ValueMatcher_isize_28) < 0
            && (*ValueMatcher_isize_28::ResolvedValue(this as *const ValueMatcher_isize_28) == isize::MIN
                || ((*ValueMatcher_isize_28::ResolvedValue(this as *const ValueMatcher_isize_28)).wrapping_neg()
                    & (*ValueMatcher_isize_28::ResolvedValue(this as *const ValueMatcher_isize_28))
                        .wrapping_neg()
                        .wrapping_sub(1))
                    == 0)
    }
}

impl Int32Matcher {
    #[inline]
    pub unsafe fn IsNegative(this: *const Self) -> bool {
        (*this).base.HasResolvedValue() && *ValueMatcher_i32_27::ResolvedValue(this as *const ValueMatcher_i32_27) < 0
    }
}

// A pattern matcher for floating point constants.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NumberMatcher {
    pub base: ValueMatcher_f64_23,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Float32Matcher {
    pub base: ValueMatcher_f32_30,
}

impl Float32Matcher {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        ValueMatcher_f32_30::op_assign(this as *mut ValueMatcher_f32_30, p1 as *mut ValueMatcher_f32_30);
        this
    }
}

impl NumberMatcher {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { base: ValueMatcher_f64_23::new(node) } }
}

impl Float32Matcher {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { base: ValueMatcher_f32_30::new(node) } }
}

impl NumberMatcher {
    #[inline]
    pub unsafe fn Is(this: *const Self, value: *const f64) -> bool {
        ValueMatcher_f64_23::HasResolvedValue(this as *const ValueMatcher_f64_23)
            && *ValueMatcher_f64_23::ResolvedValue(this as *const ValueMatcher_f64_23) == *value
    }
}

impl Float32Matcher {
    #[inline]
    pub unsafe fn Is(this: *const Self, value: *const f32) -> bool {
        (*this).base.HasResolvedValue()
            && *ValueMatcher_f32_30::ResolvedValue(this as *const ValueMatcher_f32_30) == *value
    }
}

impl NumberMatcher {
    #[inline]
    pub unsafe fn IsInRange(this: *const Self, low: *const f64, high: *const f64) -> bool {
        ValueMatcher_f64_23::HasResolvedValue(this as *const ValueMatcher_f64_23)
            && *low <= *ValueMatcher_f64_23::ResolvedValue(this as *const ValueMatcher_f64_23)
            && *ValueMatcher_f64_23::ResolvedValue(this as *const ValueMatcher_f64_23) <= *high
    }
}

impl Float32Matcher {
    #[inline]
    pub unsafe fn IsMinusZero(this: *const Self) -> bool {
        Self::Is(this, &(0.0f64 as f32))
            && signbit_void(*ValueMatcher_f32_30::ResolvedValue(this as *const ValueMatcher_f32_30))
    }

    #[inline]
    pub unsafe fn IsNaN(this: *const Self) -> bool {
        (*this).base.HasResolvedValue()
            && isnan(*ValueMatcher_f32_30::ResolvedValue(this as *const ValueMatcher_f32_30))
    }

    #[inline]
    pub unsafe fn IsZero(this: *const Self) -> bool {
        Self::Is(this, &(0.0f64 as f32))
            && !signbit_void(*ValueMatcher_f32_30::ResolvedValue(this as *const ValueMatcher_f32_30))
    }
}

impl NumberMatcher {
    #[inline]
    pub unsafe fn IsInteger(this: *const Self) -> bool {
        ValueMatcher_f64_23::HasResolvedValue(this as *const ValueMatcher_f64_23)
            && rt::math::nearbyint(*ValueMatcher_f64_23::ResolvedValue(this as *const ValueMatcher_f64_23))
                == *ValueMatcher_f64_23::ResolvedValue(this as *const ValueMatcher_f64_23)
    }
}

// A pattern matcher for floating point constants.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Float64Matcher {
    pub base: ValueMatcher_Float64_31,
}

impl Float64Matcher {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        ValueMatcher_Float64_31::op_assign(this as *mut ValueMatcher_Float64_31, p1 as *mut ValueMatcher_Float64_31);
        this
    }

    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { base: ValueMatcher_Float64_31::new(node) } }

    #[inline]
    pub unsafe fn ScalarValue(this: *const Self) -> f64 {
        Float64::get_scalar(ValueMatcher_Float64_31::ResolvedValue(this as *const ValueMatcher_Float64_31))
    }

    #[inline]
    pub unsafe fn Is(this: *const Self, value: *const f64) -> bool {
        // Compare double with ScalarValue so that we get IEEE comparison semantics.
        ValueMatcher_Float64_31::HasResolvedValue(this as *const ValueMatcher_Float64_31)
            && Self::ScalarValue(this) == *value
    }

    #[inline]
    pub unsafe fn IsMinusZero(this: *const Self) -> bool {
        Self::Is(this, &0.0) && signbit_void_f64(Self::ScalarValue(this))
    }

    #[inline]
    pub unsafe fn IsNaN(this: *const Self) -> bool {
        ValueMatcher_Float64_31::HasResolvedValue(this as *const ValueMatcher_Float64_31)
            && Float64::is_nan(ValueMatcher_Float64_31::ResolvedValue(this as *const ValueMatcher_Float64_31))
    }

    #[inline]
    pub unsafe fn IsZero(this: *const Self) -> bool {
        Self::Is(this, &0.0) && !signbit_void_f64(Self::ScalarValue(this))
    }

    #[inline]
    pub unsafe fn IsNormal(this: *const Self) -> bool {
        ValueMatcher_Float64_31::HasResolvedValue(this as *const ValueMatcher_Float64_31)
            && isnormal_f64(Self::ScalarValue(this))
    }

    #[inline]
    pub unsafe fn IsPositiveOrNegativePowerOf2(this: *const Self) -> bool {
        if !ValueMatcher_Float64_31::HasResolvedValue(this as *const ValueMatcher_Float64_31)
            || Self::ScalarValue(this) == 0.0
        {
            return false;
        }
        let value = Double::new_usize(
            (*ValueMatcher_Float64_31::ResolvedValue(this as *const ValueMatcher_Float64_31)).get_bits(),
        );
        !value.IsInfinite() && IsPowerOfTwo_usize(value.Significand())
    }
}

// A pattern matcher for heap object constants.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapObjectMatcher {
    pub base: ValueMatcher_Handle_HeapObject_25,
}

impl HeapObjectMatcher {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        ValueMatcher_Handle_HeapObject_25::op_assign(
            this as *mut ValueMatcher_Handle_HeapObject_25,
            p1 as *mut ValueMatcher_Handle_HeapObject_25,
        );
        this
    }

    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { base: ValueMatcher_Handle_HeapObject_25::new(node) } }

    #[inline]
    pub unsafe fn Is(this: *const Self, value: *const Handle_HeapObject) -> bool {
        ValueMatcher_Handle_HeapObject_25::HasResolvedValue(this as *const ValueMatcher_Handle_HeapObject_25)
            && (*ValueMatcher_Handle_HeapObject_25::ResolvedValue(this as *const ValueMatcher_Handle_HeapObject_25))
                .base
                .address()
                == (*value).base.address()
    }

    #[inline]
    pub unsafe fn Ref(this: *const Self, broker: *mut JSHeapBroker) -> HeapObjectRef {
        // TODO(jgruber,chromium:1209798): Using kAssumeMemoryFence works around
        // the fact that the graph stores handles (and not refs). The assumption is
        // that any handle inserted into the graph is safe to read; but we don't
        // preserve the reason why it is safe to read. Thus we must over-approximate
        // here and assume the existence of a memory fence. In the future, we should
        // consider having the graph store ObjectRefs or ObjectData pointer instead,
        // which would make new ref construction here unnecessary.
        MakeRefAssumeMemoryFence_HeapObject(
            broker,
            *ValueMatcher_Handle_HeapObject_25::ResolvedValue(this as *const ValueMatcher_Handle_HeapObject_25),
        )
    }
}

// A pattern matcher for external reference constants.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalReferenceMatcher {
    pub base: ValueMatcher_ExternalReference_22,
}

impl ExternalReferenceMatcher {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { base: ValueMatcher_ExternalReference_22::new(node) } }

    #[inline]
    pub unsafe fn Is(this: *const Self, value: *const ExternalReference) -> bool {
        ValueMatcher_ExternalReference_22::HasResolvedValue(this as *const ValueMatcher_ExternalReference_22)
            && op_eq(
                *ValueMatcher_ExternalReference_22::ResolvedValue(this as *const ValueMatcher_ExternalReference_22),
                *value,
            )
    }
}

// For shorter pattern matching code, this struct matches both the left and
// right hand sides of a binary operation and can put constants on the right
// if they appear on the left hand side of a commutative operation.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Float64BinopMatcher {
    pub base: NodeMatcher,
    pub left_: Float64Matcher,
    pub right_: Float64Matcher,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Float32BinopMatcher {
    pub base: NodeMatcher,
    pub left_: Float32Matcher,
    pub right_: Float32Matcher,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapObjectBinopMatcher {
    pub base: NodeMatcher,
    pub left_: HeapObjectMatcher,
    pub right_: HeapObjectMatcher,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Int32BinopMatcher {
    pub base: NodeMatcher,
    pub left_: Int32Matcher,
    pub right_: Int32Matcher,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Int64BinopMatcher {
    pub base: NodeMatcher,
    pub left_: Int64Matcher,
    pub right_: Int64Matcher,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Uint32BinopMatcher {
    pub base: NodeMatcher,
    pub left_: Uint32Matcher,
    pub right_: Uint32Matcher,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Uint64BinopMatcher {
    pub base: NodeMatcher,
    pub left_: Uint64Matcher,
    pub right_: Uint64Matcher,
}

impl Float64BinopMatcher {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, node: *mut Node) {
        *(this as *mut NodeMatcher) = NodeMatcher::new(node);
        (*this).left_ = Float64Matcher::new((*this).base.InputAt(0));
        (*this).right_ = Float64Matcher::new((*this).base.InputAt(1));
        if (*this).base.HasProperty(Operator::kCommutative) {
            Self::PutConstantOnRight(this);
        }
    }
}

impl Float32BinopMatcher {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, node: *mut Node) {
        *(this as *mut NodeMatcher) = NodeMatcher::new(node);
        (*this).left_ = Float32Matcher::new((*this).base.InputAt(0));
        (*this).right_ = Float32Matcher::new((*this).base.InputAt(1));
        if (*this).base.HasProperty(Operator::kCommutative) {
            Self::PutConstantOnRight(this);
        }
    }
}

impl HeapObjectBinopMatcher {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, node: *mut Node) {
        *(this as *mut NodeMatcher) = NodeMatcher::new(node);
        (*this).left_ = HeapObjectMatcher::new((*this).base.InputAt(0));
        (*this).right_ = HeapObjectMatcher::new((*this).base.InputAt(1));
        if (*this).base.HasProperty(Operator::kCommutative) {
            Self::PutConstantOnRight(this);
        }
    }
}

impl Int32BinopMatcher {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, node: *mut Node) {
        *(this as *mut NodeMatcher) = NodeMatcher::new(node);
        (*this).left_ = Int32Matcher::new((*this).base.InputAt(0));
        (*this).right_ = Int32Matcher::new((*this).base.InputAt(1));
        if (*this).base.HasProperty(Operator::kCommutative) {
            Self::PutConstantOnRight(this);
        }
    }
}

impl Int64BinopMatcher {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, node: *mut Node) {
        *(this as *mut NodeMatcher) = NodeMatcher::new(node);
        (*this).left_ = Int64Matcher::new((*this).base.InputAt(0));
        (*this).right_ = Int64Matcher::new((*this).base.InputAt(1));
        if (*this).base.HasProperty(Operator::kCommutative) {
            Self::PutConstantOnRight(this);
        }
    }
}

impl Uint32BinopMatcher {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, node: *mut Node) {
        *(this as *mut NodeMatcher) = NodeMatcher::new(node);
        (*this).left_ = Uint32Matcher::new((*this).base.InputAt(0));
        (*this).right_ = Uint32Matcher::new((*this).base.InputAt(1));
        if (*this).base.HasProperty(Operator::kCommutative) {
            Self::PutConstantOnRight(this);
        }
    }
}

impl Uint64BinopMatcher {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, node: *mut Node) {
        *(this as *mut NodeMatcher) = NodeMatcher::new(node);
        (*this).left_ = Uint64Matcher::new((*this).base.InputAt(0));
        (*this).right_ = Uint64Matcher::new((*this).base.InputAt(1));
        if (*this).base.HasProperty(Operator::kCommutative) {
            Self::PutConstantOnRight(this);
        }
    }
}

impl Int32BinopMatcher {
    #[inline]
    pub unsafe fn ctor_bool(this: *mut Self, node: *mut Node, allow_input_swap: bool) {
        *(this as *mut NodeMatcher) = NodeMatcher::new(node);
        (*this).left_ = Int32Matcher::new((*this).base.InputAt(0));
        (*this).right_ = Int32Matcher::new((*this).base.InputAt(1));
        if allow_input_swap {
            Self::PutConstantOnRight(this);
        }
    }
}

impl Int64BinopMatcher {
    #[inline]
    pub unsafe fn ctor_bool(this: *mut Self, node: *mut Node, allow_input_swap: bool) {
        *(this as *mut NodeMatcher) = NodeMatcher::new(node);
        (*this).left_ = Int64Matcher::new((*this).base.InputAt(0));
        (*this).right_ = Int64Matcher::new((*this).base.InputAt(1));
        if allow_input_swap {
            Self::PutConstantOnRight(this);
        }
    }
}

impl Float64BinopMatcher {
    #[inline]
    pub unsafe fn left(this: *const Self) -> *const Float64Matcher { &raw const (*this).left_ }
}

impl Float32BinopMatcher {
    #[inline]
    pub unsafe fn left(this: *const Self) -> *const Float32Matcher { &raw const (*this).left_ }
}

impl HeapObjectBinopMatcher {
    #[inline]
    pub unsafe fn left(this: *const Self) -> *const HeapObjectMatcher { &raw const (*this).left_ }
}

impl Int32BinopMatcher {
    #[inline]
    pub unsafe fn left(this: *const Self) -> *const Int32Matcher { &raw const (*this).left_ }
}

impl Int64BinopMatcher {
    #[inline]
    pub unsafe fn left(this: *const Self) -> *const Int64Matcher { &raw const (*this).left_ }
}

impl Uint32BinopMatcher {
    #[inline]
    pub unsafe fn left(this: *const Self) -> *const Uint32Matcher { &raw const (*this).left_ }
}

impl Uint64BinopMatcher {
    #[inline]
    pub unsafe fn left(this: *const Self) -> *const Uint64Matcher { &raw const (*this).left_ }
}

impl Float64BinopMatcher {
    #[inline]
    pub unsafe fn right(this: *const Self) -> *const Float64Matcher { &raw const (*this).right_ }
}

impl Float32BinopMatcher {
    #[inline]
    pub unsafe fn right(this: *const Self) -> *const Float32Matcher { &raw const (*this).right_ }
}

impl HeapObjectBinopMatcher {
    #[inline]
    pub unsafe fn right(this: *const Self) -> *const HeapObjectMatcher { &raw const (*this).right_ }
}

impl Int32BinopMatcher {
    #[inline]
    pub unsafe fn right(this: *const Self) -> *const Int32Matcher { &raw const (*this).right_ }
}

impl Int64BinopMatcher {
    #[inline]
    pub unsafe fn right(this: *const Self) -> *const Int64Matcher { &raw const (*this).right_ }
}

impl Uint32BinopMatcher {
    #[inline]
    pub unsafe fn right(this: *const Self) -> *const Uint32Matcher { &raw const (*this).right_ }
}

impl Uint64BinopMatcher {
    #[inline]
    pub unsafe fn right(this: *const Self) -> *const Uint64Matcher { &raw const (*this).right_ }
}

impl Float64BinopMatcher {
    #[inline]
    pub unsafe fn IsFoldable(this: *const Self) -> bool {
        ValueMatcher_Float64_31::HasResolvedValue(Self::left(this) as *const ValueMatcher_Float64_31)
            && ValueMatcher_Float64_31::HasResolvedValue(Self::right(this) as *const ValueMatcher_Float64_31)
    }
}

impl Float32BinopMatcher {
    #[inline]
    pub unsafe fn IsFoldable(this: *const Self) -> bool {
        (*Self::left(this)).base.HasResolvedValue() && (*Self::right(this)).base.HasResolvedValue()
    }
}

impl Int32BinopMatcher {
    #[inline]
    pub unsafe fn IsFoldable(this: *const Self) -> bool {
        (*Self::left(this)).base.HasResolvedValue() && (*Self::right(this)).base.HasResolvedValue()
    }
}

impl Int64BinopMatcher {
    #[inline]
    pub unsafe fn IsFoldable(this: *const Self) -> bool {
        ValueMatcher_isize_28::HasResolvedValue(Self::left(this) as *const ValueMatcher_isize_28)
            && ValueMatcher_isize_28::HasResolvedValue(Self::right(this) as *const ValueMatcher_isize_28)
    }
}

impl Uint32BinopMatcher {
    #[inline]
    pub unsafe fn IsFoldable(this: *const Self) -> bool {
        (*Self::left(this)).base.HasResolvedValue() && (*Self::right(this)).base.HasResolvedValue()
    }
}

impl Uint64BinopMatcher {
    #[inline]
    pub unsafe fn IsFoldable(this: *const Self) -> bool {
        ValueMatcher_usize_28::HasResolvedValue(Self::left(this) as *const ValueMatcher_usize_28)
            && ValueMatcher_usize_28::HasResolvedValue(Self::right(this) as *const ValueMatcher_usize_28)
    }
}

impl Int32BinopMatcher {
    #[inline]
    pub unsafe fn LeftEqualsRight(this: *const Self) -> bool {
        (*Self::left(this)).base.base.node() == (*Self::right(this)).base.base.node()
    }
}

impl Int64BinopMatcher {
    #[inline]
    pub unsafe fn LeftEqualsRight(this: *const Self) -> bool {
        (*Self::left(this)).base.base.node() == (*Self::right(this)).base.base.node()
    }
}

impl Uint32BinopMatcher {
    #[inline]
    pub unsafe fn LeftEqualsRight(this: *const Self) -> bool {
        (*Self::left(this)).base.base.node() == (*Self::right(this)).base.base.node()
    }
}

impl Uint64BinopMatcher {
    #[inline]
    pub unsafe fn LeftEqualsRight(this: *const Self) -> bool {
        (*Self::left(this)).base.base.node() == (*Self::right(this)).base.base.node()
    }
}

impl Int32BinopMatcher {
    #[inline]
    pub unsafe fn OwnsInput(this: *mut Self, input: *mut Node) -> bool {
        let range_1 = Node::uses(input);
        let mut begin_1: Node_Uses_const_iterator = range_1.begin();
        let end_1: Node_Uses_const_iterator = range_1.end();
        while begin_1.op_ne(end_1) {
            let use_: *mut Node = begin_1.op_deref();
            if use_ != (*this).base.node() {
                return false;
            }
            Node_Uses_const_iterator::op_inc(&raw mut begin_1);
        }
        true
    }
}

impl Int64BinopMatcher {
    #[inline]
    pub unsafe fn OwnsInput(this: *mut Self, input: *mut Node) -> bool {
        let range_1 = Node::uses(input);
        let mut begin_1: Node_Uses_const_iterator = range_1.begin();
        let end_1: Node_Uses_const_iterator = range_1.end();
        while begin_1.op_ne(end_1) {
            let use_: *mut Node = begin_1.op_deref();
            if use_ != (*this).base.node() {
                return false;
            }
            Node_Uses_const_iterator::op_inc(&raw mut begin_1);
        }
        true
    }
}

impl Float64BinopMatcher {
    #[inline]
    pub unsafe fn SwapInputs(this: *mut Self) {
        swap_Float64Matcher(&raw mut (*this).left_, &raw mut (*this).right_);
        // TODO(turbofan): This modification should notify the reducers using
        // BinopMatcher. Alternatively, all reducers (especially value numbering)
        // could ignore the ordering for commutative binops.
        Node::ReplaceInput((*this).base.node(), 0, (*Self::left(this)).base.base.node());
        Node::ReplaceInput((*this).base.node(), 1, (*Self::right(this)).base.base.node());
    }
}

impl Float32BinopMatcher {
    #[inline]
    pub unsafe fn SwapInputs(this: *mut Self) {
        swap_Float32Matcher(&raw mut (*this).left_, &raw mut (*this).right_);
        // TODO(turbofan): This modification should notify the reducers using
        // BinopMatcher. Alternatively, all reducers (especially value numbering)
        // could ignore the ordering for commutative binops.
        Node::ReplaceInput((*this).base.node(), 0, (*Self::left(this)).base.base.node());
        Node::ReplaceInput((*this).base.node(), 1, (*Self::right(this)).base.base.node());
    }
}

impl HeapObjectBinopMatcher {
    #[inline]
    pub unsafe fn SwapInputs(this: *mut Self) {
        swap_HeapObjectMatcher(&raw mut (*this).left_, &raw mut (*this).right_);
        // TODO(turbofan): This modification should notify the reducers using
        // BinopMatcher. Alternatively, all reducers (especially value numbering)
        // could ignore the ordering for commutative binops.
        Node::ReplaceInput((*this).base.node(), 0, (*Self::left(this)).base.base.node());
        Node::ReplaceInput((*this).base.node(), 1, (*Self::right(this)).base.base.node());
    }
}

impl Int32BinopMatcher {
    #[inline]
    pub unsafe fn SwapInputs(this: *mut Self) {
        swap_Int32Matcher(&raw mut (*this).left_, &raw mut (*this).right_);
        // TODO(turbofan): This modification should notify the reducers using
        // BinopMatcher. Alternatively, all reducers (especially value numbering)
        // could ignore the ordering for commutative binops.
        Node::ReplaceInput((*this).base.node(), 0, (*Self::left(this)).base.base.node());
        Node::ReplaceInput((*this).base.node(), 1, (*Self::right(this)).base.base.node());
    }
}

impl Int64BinopMatcher {
    #[inline]
    pub unsafe fn SwapInputs(this: *mut Self) {
        swap_Int64Matcher(&raw mut (*this).left_, &raw mut (*this).right_);
        // TODO(turbofan): This modification should notify the reducers using
        // BinopMatcher. Alternatively, all reducers (especially value numbering)
        // could ignore the ordering for commutative binops.
        Node::ReplaceInput((*this).base.node(), 0, (*Self::left(this)).base.base.node());
        Node::ReplaceInput((*this).base.node(), 1, (*Self::right(this)).base.base.node());
    }
}

impl Uint32BinopMatcher {
    #[inline]
    pub unsafe fn SwapInputs(this: *mut Self) {
        swap_Uint32Matcher(&raw mut (*this).left_, &raw mut (*this).right_);
        // TODO(turbofan): This modification should notify the reducers using
        // BinopMatcher. Alternatively, all reducers (especially value numbering)
        // could ignore the ordering for commutative binops.
        Node::ReplaceInput((*this).base.node(), 0, (*Self::left(this)).base.base.node());
        Node::ReplaceInput((*this).base.node(), 1, (*Self::right(this)).base.base.node());
    }
}

impl Uint64BinopMatcher {
    #[inline]
    pub unsafe fn SwapInputs(this: *mut Self) {
        swap_Uint64Matcher(&raw mut (*this).left_, &raw mut (*this).right_);
        // TODO(turbofan): This modification should notify the reducers using
        // BinopMatcher. Alternatively, all reducers (especially value numbering)
        // could ignore the ordering for commutative binops.
        Node::ReplaceInput((*this).base.node(), 0, (*Self::left(this)).base.base.node());
        Node::ReplaceInput((*this).base.node(), 1, (*Self::right(this)).base.base.node());
    }
}

impl Float64BinopMatcher {
    #[inline]
    pub unsafe fn PutConstantOnRight(this: *mut Self) {
        if ValueMatcher_Float64_31::HasResolvedValue(Self::left(this) as *const ValueMatcher_Float64_31)
            && !ValueMatcher_Float64_31::HasResolvedValue(Self::right(this) as *const ValueMatcher_Float64_31)
        {
            Self::SwapInputs(this);
        }
    }
}

impl Float32BinopMatcher {
    #[inline]
    pub unsafe fn PutConstantOnRight(this: *mut Self) {
        if (*Self::left(this)).base.HasResolvedValue() && !(*Self::right(this)).base.HasResolvedValue() {
            Self::SwapInputs(this);
        }
    }
}

impl HeapObjectBinopMatcher {
    #[inline]
    pub unsafe fn PutConstantOnRight(this: *mut Self) {
        if ValueMatcher_Handle_HeapObject_25::HasResolvedValue(
            Self::left(this) as *const ValueMatcher_Handle_HeapObject_25
        ) && !ValueMatcher_Handle_HeapObject_25::HasResolvedValue(
            Self::right(this) as *const ValueMatcher_Handle_HeapObject_25
        ) {
            Self::SwapInputs(this);
        }
    }
}

impl Int32BinopMatcher {
    #[inline]
    pub unsafe fn PutConstantOnRight(this: *mut Self) {
        if (*Self::left(this)).base.HasResolvedValue() && !(*Self::right(this)).base.HasResolvedValue() {
            Self::SwapInputs(this);
        }
    }
}

impl Int64BinopMatcher {
    #[inline]
    pub unsafe fn PutConstantOnRight(this: *mut Self) {
        if ValueMatcher_isize_28::HasResolvedValue(Self::left(this) as *const ValueMatcher_isize_28)
            && !ValueMatcher_isize_28::HasResolvedValue(Self::right(this) as *const ValueMatcher_isize_28)
        {
            Self::SwapInputs(this);
        }
    }
}

impl Uint32BinopMatcher {
    #[inline]
    pub unsafe fn PutConstantOnRight(this: *mut Self) {
        if (*Self::left(this)).base.HasResolvedValue() && !(*Self::right(this)).base.HasResolvedValue() {
            Self::SwapInputs(this);
        }
    }
}

impl Uint64BinopMatcher {
    #[inline]
    pub unsafe fn PutConstantOnRight(this: *mut Self) {
        if ValueMatcher_usize_28::HasResolvedValue(Self::left(this) as *const ValueMatcher_usize_28)
            && !ValueMatcher_usize_28::HasResolvedValue(Self::right(this) as *const ValueMatcher_usize_28)
        {
            Self::SwapInputs(this);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Int32ScaleMatcher {
    pub scale_: i32,
    pub power_of_two_plus_one_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Int64ScaleMatcher {
    pub scale_: i32,
    pub power_of_two_plus_one_: bool,
}

impl Int32ScaleMatcher {
    #[inline]
    pub unsafe fn new(node: *mut Node, allow_power_of_two_plus_one: bool) -> Self {
        let mut this = Self { scale_: -1, power_of_two_plus_one_: false };
        if Node::InputCount(node) < 2 {
            return this;
        }
        let mut m = rt::room!(Int32BinopMatcher);
        Int32BinopMatcher::ctor(&raw mut m, node);
        if Node::opcode(node) as i32 == 401 {
            if (*Int32BinopMatcher::right(&raw const m)).base.HasResolvedValue() {
                let value = *ValueMatcher_i32_27::ResolvedValue(
                    Int32BinopMatcher::right(&raw const m) as *const ValueMatcher_i32_27
                );
                if value >= 0 && value <= 3 {
                    this.scale_ = value;
                }
            }
        } else if Node::opcode(node) as i32 == 410 {
            if (*Int32BinopMatcher::right(&raw const m)).base.HasResolvedValue() {
                let value = *ValueMatcher_i32_27::ResolvedValue(
                    Int32BinopMatcher::right(&raw const m) as *const ValueMatcher_i32_27
                );
                if value == 1 {
                    this.scale_ = 0;
                } else if value == 2 {
                    this.scale_ = 1;
                } else if value == 4 {
                    this.scale_ = 2;
                } else if value == 8 {
                    this.scale_ = 3;
                } else if allow_power_of_two_plus_one {
                    if value == 3 {
                        this.scale_ = 1;
                        this.power_of_two_plus_one_ = true;
                    } else if value == 5 {
                        this.scale_ = 2;
                        this.power_of_two_plus_one_ = true;
                    } else if value == 9 {
                        this.scale_ = 3;
                        this.power_of_two_plus_one_ = true;
                    }
                }
            }
        }
        this
    }
}

impl Int64ScaleMatcher {
    #[inline]
    pub unsafe fn new(node: *mut Node, allow_power_of_two_plus_one: bool) -> Self {
        let mut this = Self { scale_: -1, power_of_two_plus_one_: false };
        if Node::InputCount(node) < 2 {
            return this;
        }
        let mut m = rt::room!(Int64BinopMatcher);
        Int64BinopMatcher::ctor(&raw mut m, node);
        if Node::opcode(node) as i32 == 421 {
            if ValueMatcher_isize_28::HasResolvedValue(
                Int64BinopMatcher::right(&raw const m) as *const ValueMatcher_isize_28
            ) {
                let value = *ValueMatcher_isize_28::ResolvedValue(
                    Int64BinopMatcher::right(&raw const m) as *const ValueMatcher_isize_28
                );
                if value >= 0 && value <= 3 {
                    this.scale_ = value as i32;
                }
            }
        } else if Node::opcode(node) as i32 == 432 {
            if ValueMatcher_isize_28::HasResolvedValue(
                Int64BinopMatcher::right(&raw const m) as *const ValueMatcher_isize_28
            ) {
                let value = *ValueMatcher_isize_28::ResolvedValue(
                    Int64BinopMatcher::right(&raw const m) as *const ValueMatcher_isize_28
                );
                if value == 1 {
                    this.scale_ = 0;
                } else if value == 2 {
                    this.scale_ = 1;
                } else if value == 4 {
                    this.scale_ = 2;
                } else if value == 8 {
                    this.scale_ = 3;
                } else if allow_power_of_two_plus_one {
                    if value == 3 {
                        this.scale_ = 1;
                        this.power_of_two_plus_one_ = true;
                    } else if value == 5 {
                        this.scale_ = 2;
                        this.power_of_two_plus_one_ = true;
                    } else if value == 9 {
                        this.scale_ = 3;
                        this.power_of_two_plus_one_ = true;
                    }
                }
            }
        }
        this
    }
}

impl Int32ScaleMatcher {
    #[inline]
    pub unsafe fn matches(self) -> bool { self.scale_ != -1 }
}

impl Int64ScaleMatcher {
    #[inline]
    pub unsafe fn matches(self) -> bool { self.scale_ != -1 }
}

impl Int32ScaleMatcher {
    #[inline]
    pub unsafe fn scale(self) -> i32 { self.scale_ }
}

impl Int64ScaleMatcher {
    #[inline]
    pub unsafe fn scale(self) -> i32 { self.scale_ }
}

impl Int32ScaleMatcher {
    #[inline]
    pub unsafe fn power_of_two_plus_one(self) -> bool { self.power_of_two_plus_one_ }
}

impl Int64ScaleMatcher {
    #[inline]
    pub unsafe fn power_of_two_plus_one(self) -> bool { self.power_of_two_plus_one_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Int32AddMatcher {
    pub base: Int32BinopMatcher,
    pub scale_: i32,
    pub power_of_two_plus_one_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Int64AddMatcher {
    pub base: Int64BinopMatcher,
    pub scale_: i32,
    pub power_of_two_plus_one_: bool,
}

impl Int32AddMatcher {
    pub const kAddOpcode: IrOpcode_Value = 406;
}

impl Int64AddMatcher {
    pub const kAddOpcode: IrOpcode_Value = 428;
}

impl Int32AddMatcher {
    pub const kSubOpcode: IrOpcode_Value = 408;
}

impl Int64AddMatcher {
    pub const kSubOpcode: IrOpcode_Value = 430;
}

impl Int32AddMatcher {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, node: *mut Node) {
        Int32BinopMatcher::ctor_bool(
            this as *mut Int32BinopMatcher,
            node,
            Operator::HasProperty(Node::op(node), Operator::kCommutative),
        );
        (*this).scale_ = -1;
        (*this).power_of_two_plus_one_ = false;
        Self::Initialize(this, node, Operator::HasProperty(Node::op(node), Operator::kCommutative));
    }
}

impl Int64AddMatcher {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, node: *mut Node) {
        Int64BinopMatcher::ctor_bool(
            this as *mut Int64BinopMatcher,
            node,
            Operator::HasProperty(Node::op(node), Operator::kCommutative),
        );
        (*this).scale_ = -1;
        (*this).power_of_two_plus_one_ = false;
        Self::Initialize(this, node, Operator::HasProperty(Node::op(node), Operator::kCommutative));
    }
}

impl Int32AddMatcher {
    #[inline]
    pub unsafe fn Initialize(this: *mut Self, node: *mut Node, allow_input_swap: bool) {
        let left_matcher =
            Int32ScaleMatcher::new((*Int32BinopMatcher::left(this as *const Int32BinopMatcher)).base.base.node(), true);
        if left_matcher.matches() {
            (*this).scale_ = left_matcher.scale();
            (*this).power_of_two_plus_one_ = left_matcher.power_of_two_plus_one();
            return;
        }
        if !allow_input_swap {
            return;
        }
        let right_matcher = Int32ScaleMatcher::new(
            (*Int32BinopMatcher::right(this as *const Int32BinopMatcher)).base.base.node(),
            true,
        );
        if right_matcher.matches() {
            (*this).scale_ = right_matcher.scale();
            (*this).power_of_two_plus_one_ = right_matcher.power_of_two_plus_one();
            Int32BinopMatcher::SwapInputs(this as *mut Int32BinopMatcher);
            return;
        }
        if (*Int32BinopMatcher::left(this as *const Int32BinopMatcher)).base.base.opcode() as i32
            != Self::kSubOpcode as i32
            && (*Int32BinopMatcher::left(this as *const Int32BinopMatcher)).base.base.opcode() as i32
                != Self::kAddOpcode as i32
            && ((*Int32BinopMatcher::right(this as *const Int32BinopMatcher)).base.base.opcode() as i32
                == Self::kAddOpcode as i32
                || (*Int32BinopMatcher::right(this as *const Int32BinopMatcher)).base.base.opcode() as i32
                    == Self::kSubOpcode as i32)
        {
            Int32BinopMatcher::SwapInputs(this as *mut Int32BinopMatcher);
        }
    }
}

impl Int64AddMatcher {
    #[inline]
    pub unsafe fn Initialize(this: *mut Self, node: *mut Node, allow_input_swap: bool) {
        let left_matcher =
            Int64ScaleMatcher::new((*Int64BinopMatcher::left(this as *const Int64BinopMatcher)).base.base.node(), true);
        if left_matcher.matches() {
            (*this).scale_ = left_matcher.scale();
            (*this).power_of_two_plus_one_ = left_matcher.power_of_two_plus_one();
            return;
        }
        if !allow_input_swap {
            return;
        }
        let right_matcher = Int64ScaleMatcher::new(
            (*Int64BinopMatcher::right(this as *const Int64BinopMatcher)).base.base.node(),
            true,
        );
        if right_matcher.matches() {
            (*this).scale_ = right_matcher.scale();
            (*this).power_of_two_plus_one_ = right_matcher.power_of_two_plus_one();
            Int64BinopMatcher::SwapInputs(this as *mut Int64BinopMatcher);
            return;
        }
        if (*Int64BinopMatcher::left(this as *const Int64BinopMatcher)).base.base.opcode() as i32
            != Self::kSubOpcode as i32
            && (*Int64BinopMatcher::left(this as *const Int64BinopMatcher)).base.base.opcode() as i32
                != Self::kAddOpcode as i32
            && ((*Int64BinopMatcher::right(this as *const Int64BinopMatcher)).base.base.opcode() as i32
                == Self::kAddOpcode as i32
                || (*Int64BinopMatcher::right(this as *const Int64BinopMatcher)).base.base.opcode() as i32
                    == Self::kSubOpcode as i32)
        {
            Int64BinopMatcher::SwapInputs(this as *mut Int64BinopMatcher);
        }
    }
}

pub type DisplacementMode = u32;
pub const kPositiveDisplacement: DisplacementMode = 0;
pub const kNegativeDisplacement: DisplacementMode = 1;

pub type AddressOption = u8;
pub mod address_option {
    pub const kAllowNone: u8 = 0;
    pub const kAllowInputSwap: u8 = 1 << 0;
    pub const kAllowScale: u8 = 1 << 1;
    pub const kAllowAll: u8 = kAllowInputSwap | kAllowScale;
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn op_or(lhs: AddressOption, rhs: AddressOption) -> AddressOptions {
    op_or_AddressOptions_ref_AddressOption(AddressOptions::new_AddressOption(lhs), rhs)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BranchMatcher {
    pub base: NodeMatcher,
    pub if_true_: *mut Node,
    pub if_false_: *mut Node,
}

impl BranchMatcher {
    #[inline]
    pub unsafe fn Matched(this: *const Self) -> bool { !(*this).if_true_.is_null() && !(*this).if_false_.is_null() }

    #[inline]
    pub unsafe fn Branch(this: *const Self) -> *mut Node { (*this).base.node() }

    #[inline]
    pub unsafe fn IfTrue(this: *const Self) -> *mut Node { (*this).if_true_ }

    #[inline]
    pub unsafe fn IfFalse(this: *const Self) -> *mut Node { (*this).if_false_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DiamondMatcher {
    pub base: NodeMatcher,
    pub branch_: *mut Node,
    pub if_true_: *mut Node,
    pub if_false_: *mut Node,
}

impl DiamondMatcher {
    #[inline]
    pub unsafe fn Matched(this: *const Self) -> bool { !(*this).branch_.is_null() }

    #[inline]
    pub unsafe fn Branch(this: *const Self) -> *mut Node { (*this).branch_ }

    #[inline]
    pub unsafe fn IfTrue(this: *const Self) -> *mut Node { (*this).if_true_ }

    #[inline]
    pub unsafe fn IfFalse(this: *const Self) -> *mut Node { (*this).if_false_ }

    #[inline]
    pub unsafe fn Merge(this: *const Self) -> *mut Node { (*this).base.node() }
}
