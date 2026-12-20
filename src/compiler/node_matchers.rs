// Copyright 2014 the V8 project authors. All rights reserved.
// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/node-matchers.cc, src/compiler/node-matchers.h

use crate::lib::__math::traits::{isnan, isnormal_f64};
use crate::lib::__utility::swap::__Cr_swap_T_T_41_32cc5;
use crate::src::base::bits::IsPowerOfTwo_usize;
use crate::src::base::bounds::{IsInRange_isize_isize, base_IsInRange_T_T_T_20_45e13};
use crate::src::base::flags::{Flags, base_op_or_T_T_62dcf};
use crate::src::base::logging::V8_Fatal;
use crate::src::base::numbers::double::Double;
use crate::src::codegen::external_reference::{ExternalReference, op_eq};
use crate::src::compiler::heap_refs::HeapObjectRef;
use crate::src::compiler::js_heap_broker::{JSHeapBroker, MakeRefAssumeMemoryFence_HeapObject};
use crate::src::compiler::node::{Node, Node_UseEdges_iterator, Node_Uses_const_iterator};
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::{IrOpcode, IrOpcode_Value};
use crate::src::compiler::operator::{
    OpEqualTo_f32, OpEqualTo_f64, OpHash_f32, OpHash_f64, OpParameter, Operator, Operator_Property,
    compiler_OpEqualTo_47585, compiler_OpEqualTo_686cf, compiler_OpHash_b52b5, compiler_OpHash_e91c9,
};
use crate::src::copies::lib::__math::traits::{signbit_void, signbit_void_f64};
use crate::src::copies::lib::__utility::swap::{swap_Float32Matcher, swap_Float64Matcher, swap_HeapObjectMatcher};
use crate::src::handles::handles::Handle;
use crate::src::objects::heap_object::HeapObject;
use crate::src::utils::boxed_float::Float64;

impl NodeMatcher {
    pub unsafe fn IsComparison(this: *const Self) -> bool { IrOpcode::IsComparisonOpcode((*this).opcode()) }
}

impl BranchMatcher {
    pub unsafe fn ctor(this: *mut Self, branch: *mut Node) {
        *(this as *mut NodeMatcher) = NodeMatcher::new(branch);
        (*this).if_true_ = std::ptr::null_mut::<Node>();
        (*this).if_false_ = std::ptr::null_mut::<Node>();
        if Node::opcode(branch) != IrOpcode::kBranch {
            return;
        }
        let range_1 = Node::uses(branch);
        let mut begin_1 = range_1.begin();
        let end_1 = range_1.end();
        while begin_1.op_ne(end_1) {
            let use_ = begin_1.op_deref();
            if Node::opcode(use_) == IrOpcode::kIfTrue {
                (*this).if_true_ = use_;
            } else if Node::opcode(use_) == IrOpcode::kIfFalse {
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
        if Node::opcode(merge) != IrOpcode::kMerge {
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
        if Node::opcode(branch) != IrOpcode::kBranch {
            return;
        }
        if Node::opcode(input0) == IrOpcode::kIfTrue && Node::opcode(input1) == IrOpcode::kIfFalse {
            (*this).branch_ = branch;
            (*this).if_true_ = input0;
            (*this).if_false_ = input1;
        } else if Node::opcode(input0) == IrOpcode::kIfFalse && Node::opcode(input1) == IrOpcode::kIfTrue {
            (*this).branch_ = branch;
            (*this).if_true_ = input1;
            (*this).if_false_ = input0;
        }
    }
}

/// A pattern matcher for nodes.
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
    pub unsafe fn IsAllocate(self) -> bool { self.opcode() == IrOpcode::kAllocate }

    #[inline]
    pub unsafe fn IsBitcastTaggedToWordForTagAndSmiBits(self) -> bool {
        self.opcode() == IrOpcode::kBitcastTaggedToWordForTagAndSmiBits
    }

    #[inline]
    pub unsafe fn IsBitcastWordToTaggedSigned(self) -> bool { self.opcode() == IrOpcode::kBitcastWordToTaggedSigned }

    #[inline]
    pub unsafe fn IsBooleanNot(self) -> bool { self.opcode() == IrOpcode::kBooleanNot }

    #[inline]
    pub unsafe fn IsChangeBitToTagged(self) -> bool { self.opcode() == IrOpcode::kChangeBitToTagged }

    #[inline]
    pub unsafe fn IsChangeFloat32ToFloat64(self) -> bool { self.opcode() == IrOpcode::kChangeFloat32ToFloat64 }

    #[inline]
    pub unsafe fn IsChangeFloat64OrUndefinedToTagged(self) -> bool {
        self.opcode() == IrOpcode::kChangeFloat64OrUndefinedToTagged
    }

    #[inline]
    pub unsafe fn IsChangeFloat64ToInt64(self) -> bool { self.opcode() == IrOpcode::kChangeFloat64ToInt64 }

    #[inline]
    pub unsafe fn IsChangeFloat64ToTagged(self) -> bool { self.opcode() == IrOpcode::kChangeFloat64ToTagged }

    #[inline]
    pub unsafe fn IsChangeFloat64ToTaggedPointer(self) -> bool {
        self.opcode() == IrOpcode::kChangeFloat64ToTaggedPointer
    }

    #[inline]
    pub unsafe fn IsChangeInt31ToTaggedSigned(self) -> bool { self.opcode() == IrOpcode::kChangeInt31ToTaggedSigned }

    #[inline]
    pub unsafe fn IsChangeInt32ToFloat64(self) -> bool { self.opcode() == IrOpcode::kChangeInt32ToFloat64 }

    #[inline]
    pub unsafe fn IsChangeInt32ToInt64(self) -> bool { self.opcode() == IrOpcode::kChangeInt32ToInt64 }

    #[inline]
    pub unsafe fn IsChangeInt32ToTagged(self) -> bool { self.opcode() == IrOpcode::kChangeInt32ToTagged }

    #[inline]
    pub unsafe fn IsChangeInt64ToFloat64(self) -> bool { self.opcode() == IrOpcode::kChangeInt64ToFloat64 }

    #[inline]
    pub unsafe fn IsChangeTaggedSignedToInt32(self) -> bool { self.opcode() == IrOpcode::kChangeTaggedSignedToInt32 }

    #[inline]
    pub unsafe fn IsChangeTaggedToBit(self) -> bool { self.opcode() == IrOpcode::kChangeTaggedToBit }

    #[inline]
    pub unsafe fn IsChangeTaggedToTaggedPointer(self) -> bool {
        self.opcode() == IrOpcode::kChangeTaggedToTaggedPointer
    }

    #[inline]
    pub unsafe fn IsChangeTaggedToTaggedSigned(self) -> bool { self.opcode() == IrOpcode::kChangeTaggedToTaggedSigned }

    #[inline]
    pub unsafe fn IsChangeUint32ToFloat64(self) -> bool { self.opcode() == IrOpcode::kChangeUint32ToFloat64 }

    #[inline]
    pub unsafe fn IsChangeUint32ToTagged(self) -> bool { self.opcode() == IrOpcode::kChangeUint32ToTagged }

    #[inline]
    pub unsafe fn IsChangeUint32ToUint64(self) -> bool { self.opcode() == IrOpcode::kChangeUint32ToUint64 }

    #[inline]
    pub unsafe fn IsCheckClosure(self) -> bool { self.opcode() == IrOpcode::kCheckClosure }

    #[inline]
    pub unsafe fn IsCheckHeapObject(self) -> bool { self.opcode() == IrOpcode::kCheckHeapObject }

    #[inline]
    pub unsafe fn IsCheckSmi(self) -> bool { self.opcode() == IrOpcode::kCheckSmi }

    #[inline]
    pub unsafe fn IsFloat32RoundDown(self) -> bool { self.opcode() == IrOpcode::kFloat32RoundDown }

    #[inline]
    pub unsafe fn IsFloat64RoundDown(self) -> bool { self.opcode() == IrOpcode::kFloat64RoundDown }

    #[inline]
    pub unsafe fn IsHeapConstant(self) -> bool { self.opcode() == IrOpcode::kHeapConstant }

    #[inline]
    pub unsafe fn IsInt32Add(self) -> bool { self.opcode() == IrOpcode::kInt32Add }

    #[inline]
    pub unsafe fn IsInt32Constant(self) -> bool { self.opcode() == IrOpcode::kInt32Constant }

    #[inline]
    pub unsafe fn IsInt32Mul(self) -> bool { self.opcode() == IrOpcode::kInt32Mul }

    #[inline]
    pub unsafe fn IsInt32Sub(self) -> bool { self.opcode() == IrOpcode::kInt32Sub }

    #[inline]
    pub unsafe fn IsInt64Add(self) -> bool { self.opcode() == IrOpcode::kInt64Add }

    #[inline]
    pub unsafe fn IsInt64Constant(self) -> bool { self.opcode() == IrOpcode::kInt64Constant }

    #[inline]
    pub unsafe fn IsInt64Mul(self) -> bool { self.opcode() == IrOpcode::kInt64Mul }

    #[inline]
    pub unsafe fn IsInt64Sub(self) -> bool { self.opcode() == IrOpcode::kInt64Sub }

    #[inline]
    pub unsafe fn IsJSCreate(self) -> bool { self.opcode() == IrOpcode::kJSCreate }

    #[inline]
    pub unsafe fn IsJSCreateClosure(self) -> bool { self.opcode() == IrOpcode::kJSCreateClosure }

    #[inline]
    pub unsafe fn IsLoad(self) -> bool { self.opcode() == IrOpcode::kLoad }

    #[inline]
    pub unsafe fn IsPhi(self) -> bool { self.opcode() == IrOpcode::kPhi }

    #[inline]
    pub unsafe fn IsStore(self) -> bool { self.opcode() == IrOpcode::kStore }

    #[inline]
    pub unsafe fn IsTruncateInt64ToInt32(self) -> bool { self.opcode() == IrOpcode::kTruncateInt64ToInt32 }

    #[inline]
    pub unsafe fn IsWord32And(self) -> bool { self.opcode() == IrOpcode::kWord32And }

    #[inline]
    pub unsafe fn IsWord32Equal(self) -> bool { self.opcode() == IrOpcode::kWord32Equal }

    #[inline]
    pub unsafe fn IsWord32Or(self) -> bool { self.opcode() == IrOpcode::kWord32Or }

    #[inline]
    pub unsafe fn IsWord32Sar(self) -> bool { self.opcode() == IrOpcode::kWord32Sar }

    #[inline]
    pub unsafe fn IsWord32Shl(self) -> bool { self.opcode() == IrOpcode::kWord32Shl }

    #[inline]
    pub unsafe fn IsWord32Shr(self) -> bool { self.opcode() == IrOpcode::kWord32Shr }

    #[inline]
    pub unsafe fn IsWord32Xor(self) -> bool { self.opcode() == IrOpcode::kWord32Xor }

    #[inline]
    pub unsafe fn IsWord64And(self) -> bool { self.opcode() == IrOpcode::kWord64And }

    #[inline]
    pub unsafe fn IsWord64Sar(self) -> bool { self.opcode() == IrOpcode::kWord64Sar }

    #[inline]
    pub unsafe fn IsWord64Shl(self) -> bool { self.opcode() == IrOpcode::kWord64Shl }

    #[inline]
    pub unsafe fn IsWord64Shr(self) -> bool { self.opcode() == IrOpcode::kWord64Shr }

    #[inline]
    pub unsafe fn IsWord64Xor(self) -> bool { self.opcode() == IrOpcode::kWord64Xor }
}

#[inline]
pub unsafe fn SkipValueIdentities(mut node: *mut Node) -> *mut Node {
    while NodeProperties::IsValueIdentity(node, &raw mut node) {}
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
pub struct ValueMatcher<T, const kOpcode: u32> {
    pub base: NodeMatcher,
    pub resolved_value_: T,
    pub has_resolved_value_: bool,
}

impl<T: Copy, const kOpcode: u32> ValueMatcher<T, kOpcode> {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        *(this as *mut NodeMatcher) = (*p1).base;
        (*this).resolved_value_ = (*p1).resolved_value_;
        (*this).has_resolved_value_ = (*p1).has_resolved_value_;
        this
    }

    #[inline]
    pub unsafe fn compiler_HasResolvedValue_const_eb855(this: *const Self) -> bool { (*this).has_resolved_value_ }

    #[inline]
    pub unsafe fn compiler_HasResolvedValue_const_a8ed3(self) -> bool { self.has_resolved_value_ }

    #[inline]
    pub unsafe fn compiler_ResolvedValue_const_3004d(this: *const Self) -> *const T {
        rt::check!(Self::compiler_HasResolvedValue_const_eb855(this), V8_Fatal, c"HasResolvedValue()");
        &raw const (*this).resolved_value_
    }

    #[inline]
    pub unsafe fn compiler_ResolvedValue_const_d18cd(this: *const Self) -> *const T {
        rt::check!((*this).compiler_HasResolvedValue_const_a8ed3(), V8_Fatal, c"HasResolvedValue()");
        &raw const (*this).resolved_value_
    }
}

pub type ValueMatcher_Handle_HeapObject_25 = ValueMatcher<Handle<HeapObject>, 25>;

impl ValueMatcher<f64, 23> {
    #[inline]
    pub unsafe fn compiler_new_Node_ptr_038a6(mut node: *mut Node) -> Self {
        let mut this = Self { base: NodeMatcher::new(node), resolved_value_: 0.0, has_resolved_value_: false };
        node = SkipValueIdentities(node);
        this.has_resolved_value_ = Node::opcode(node) == 23;
        if this.has_resolved_value_ {
            this.resolved_value_ = *OpParameter::<f64, OpEqualTo_f64, OpHash_f64>(Node::op(node));
        }
        this
    }
}

impl ValueMatcher<f32, 30> {
    #[inline]
    pub unsafe fn compiler_new_Node_ptr_efc80(mut node: *mut Node) -> Self {
        let mut this = Self { base: NodeMatcher::new(node), resolved_value_: 0.0, has_resolved_value_: false };
        node = SkipValueIdentities(node);
        this.has_resolved_value_ = Node::opcode(node) == 30;
        if this.has_resolved_value_ {
            this.resolved_value_ = *OpParameter::<f32, OpEqualTo_f32, OpHash_f32>(Node::op(node));
        }
        this
    }
}

impl ValueMatcher<i32, 27> {
    #[inline]
    pub unsafe fn compiler_new_Node_ptr_a4f9d(mut node: *mut Node) -> Self {
        let mut this = Self { base: NodeMatcher::new(node), resolved_value_: 0, has_resolved_value_: false };
        node = SkipValueIdentities(node);
        this.has_resolved_value_ = Node::opcode(node) == 27;
        if this.has_resolved_value_ {
            this.resolved_value_ =
                *OpParameter::<i32, compiler_OpEqualTo_686cf<i32>, compiler_OpHash_b52b5<i32>>(Node::op(node));
        }
        this
    }
}

impl ValueMatcher<ExternalReference, 22> {
    #[inline]
    pub unsafe fn compiler_new_Node_ptr_356ac(mut node: *mut Node) -> Self {
        let mut this = Self {
            base: NodeMatcher::new(node),
            resolved_value_: ExternalReference::new(),
            has_resolved_value_: false,
        };
        node = SkipValueIdentities(node);
        this.has_resolved_value_ = Node::opcode(node) == 22;
        if this.has_resolved_value_ {
            this.resolved_value_ = *OpParameter::<
                ExternalReference,
                compiler_OpEqualTo_686cf<ExternalReference>,
                compiler_OpHash_b52b5<ExternalReference>,
            >(Node::op(node));
        }
        this
    }
}

impl ValueMatcher<Float64, 31> {
    #[inline]
    pub unsafe fn compiler_new_Node_ptr_b1b3c(mut node: *mut Node) -> Self {
        let mut this =
            Self { base: NodeMatcher::new(node), resolved_value_: Float64::new(), has_resolved_value_: false };
        node = SkipValueIdentities(node);
        this.has_resolved_value_ = Node::opcode(node) == 31;
        if this.has_resolved_value_ {
            this.resolved_value_ =
                *OpParameter::<Float64, compiler_OpEqualTo_686cf<Float64>, compiler_OpHash_b52b5<Float64>>(Node::op(
                    node,
                ));
        }
        this
    }
}

impl ValueMatcher_Handle_HeapObject_25 {
    #[inline]
    pub unsafe fn compiler_new_Node_ptr_293c8(mut node: *mut Node) -> Self {
        let mut this = Self {
            base: NodeMatcher::new(node),
            resolved_value_: Handle::<HeapObject>::new(),
            has_resolved_value_: false,
        };
        node = SkipValueIdentities(node);
        this.has_resolved_value_ = Node::opcode(node) == 25;
        if this.has_resolved_value_ {
            this.resolved_value_ = *OpParameter::<
                Handle<HeapObject>,
                compiler_OpEqualTo_47585<Handle<HeapObject>>,
                compiler_OpHash_e91c9<Handle<HeapObject>>,
            >(Node::op(node));
        }
        this
    }
}

impl ValueMatcher<u32, 27> {
    #[inline]
    pub unsafe fn compiler_new_Node_ptr_6c79d(mut node: *mut Node) -> Self {
        let mut this = Self { base: NodeMatcher::new(node), resolved_value_: 0, has_resolved_value_: false };
        node = SkipValueIdentities(node);
        this.has_resolved_value_ = Node::opcode(node) == IrOpcode::kInt32Constant;
        if this.has_resolved_value_ {
            this.resolved_value_ =
                *OpParameter::<i32, compiler_OpEqualTo_686cf<i32>, compiler_OpHash_b52b5<i32>>(Node::op(node)) as u32;
        }
        this
    }
}

impl ValueMatcher<isize, 28> {
    #[inline]
    pub unsafe fn compiler_new_Node_ptr_d3290(mut node: *mut Node) -> Self {
        let mut this = Self { base: NodeMatcher::new(node), resolved_value_: 0, has_resolved_value_: false };
        node = SkipValueIdentities(node);
        if Node::opcode(node) == IrOpcode::kInt32Constant {
            this.resolved_value_ =
                *OpParameter::<i32, compiler_OpEqualTo_686cf<i32>, compiler_OpHash_b52b5<i32>>(Node::op(node)) as isize;
            this.has_resolved_value_ = true;
        } else if Node::opcode(node) == IrOpcode::kInt64Constant {
            this.resolved_value_ =
                *OpParameter::<isize, compiler_OpEqualTo_686cf<isize>, compiler_OpHash_b52b5<isize>>(Node::op(node));
            this.has_resolved_value_ = true;
        }
        this
    }
}

impl ValueMatcher<usize, 28> {
    #[inline]
    pub unsafe fn compiler_new_Node_ptr_e384c(mut node: *mut Node) -> Self {
        let mut this = Self { base: NodeMatcher::new(node), resolved_value_: 0, has_resolved_value_: false };
        node = SkipValueIdentities(node);
        if Node::opcode(node) == IrOpcode::kInt32Constant {
            this.resolved_value_ =
                *OpParameter::<i32, compiler_OpEqualTo_686cf<i32>, compiler_OpHash_b52b5<i32>>(Node::op(node)) as u32
                    as usize;
            this.has_resolved_value_ = true;
        } else if Node::opcode(node) == IrOpcode::kInt64Constant {
            this.resolved_value_ =
                *OpParameter::<isize, compiler_OpEqualTo_686cf<isize>, compiler_OpHash_b52b5<isize>>(Node::op(node))
                    as usize;
            this.has_resolved_value_ = true;
        }
        this
    }
}

/// A pattern matcher for integer constants.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntMatcher<T, const kOpcode: u32> {
    pub base: ValueMatcher<T, kOpcode>,
}

impl<T: Copy, const kOpcode: u32> IntMatcher<T, kOpcode> {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        ValueMatcher::<T, kOpcode>::op_assign(
            this as *mut ValueMatcher<T, kOpcode>,
            p1 as *mut ValueMatcher<T, kOpcode>,
        );
        this
    }
}

impl IntMatcher<i32, 27> {
    #[inline]
    pub unsafe fn compiler_new_Node_ptr_ebc54(node: *mut Node) -> Self {
        Self { base: ValueMatcher::<i32, 27>::compiler_new_Node_ptr_a4f9d(node) }
    }

    #[inline]
    pub unsafe fn Is(this: *const Self, value: *const i32) -> bool {
        (*this).base.compiler_HasResolvedValue_const_a8ed3()
            && *ValueMatcher::<i32, 27>::compiler_ResolvedValue_const_d18cd(this as *const ValueMatcher<i32, 27>)
                == *value
    }

    #[inline]
    pub unsafe fn IsInRange(this: *const Self, low: *const i32, high: *const i32) -> bool {
        (*this).base.compiler_HasResolvedValue_const_a8ed3()
            && base_IsInRange_T_T_T_20_45e13(
                *ValueMatcher::<i32, 27>::compiler_ResolvedValue_const_d18cd(this as *const ValueMatcher<i32, 27>),
                *low,
                *high,
            )
    }

    #[inline]
    pub unsafe fn IsMultipleOf(this: *const Self, n: i32) -> bool {
        (*this).base.compiler_HasResolvedValue_const_a8ed3()
            && rt::rem(
                *ValueMatcher::<i32, 27>::compiler_ResolvedValue_const_d18cd(this as *const ValueMatcher<i32, 27>),
                n,
            ) == 0
    }

    #[inline]
    pub unsafe fn compiler_IsPowerOf2_const_c08d4(this: *const Self) -> bool {
        (*this).base.compiler_HasResolvedValue_const_a8ed3()
            && *ValueMatcher::<i32, 27>::compiler_ResolvedValue_const_d18cd(this as *const ValueMatcher<i32, 27>) > 0
            && (*ValueMatcher::<i32, 27>::compiler_ResolvedValue_const_d18cd(this as *const ValueMatcher<i32, 27>)
                & (*ValueMatcher::<i32, 27>::compiler_ResolvedValue_const_d18cd(this as *const ValueMatcher<i32, 27>))
                    .wrapping_sub(1))
                == 0
    }

    #[inline]
    pub unsafe fn compiler_IsNegativePowerOf2_const_7de7b(this: *const Self) -> bool {
        (*this).base.compiler_HasResolvedValue_const_a8ed3()
            && *ValueMatcher::<i32, 27>::compiler_ResolvedValue_const_d18cd(this as *const ValueMatcher<i32, 27>) < 0
            && (*ValueMatcher::<i32, 27>::compiler_ResolvedValue_const_d18cd(this as *const ValueMatcher<i32, 27>)
                == i32::MIN
                || ((*ValueMatcher::<i32, 27>::compiler_ResolvedValue_const_d18cd(
                    this as *const ValueMatcher<i32, 27>,
                ))
                .wrapping_neg()
                    & (*ValueMatcher::<i32, 27>::compiler_ResolvedValue_const_d18cd(
                        this as *const ValueMatcher<i32, 27>,
                    ))
                    .wrapping_neg()
                    .wrapping_sub(1))
                    == 0)
    }

    #[inline]
    pub unsafe fn IsNegative(this: *const Self) -> bool {
        (*this).base.compiler_HasResolvedValue_const_a8ed3()
            && *ValueMatcher::<i32, 27>::compiler_ResolvedValue_const_d18cd(this as *const ValueMatcher<i32, 27>) < 0
    }
}

impl IntMatcher<isize, 28> {
    #[inline]
    pub unsafe fn compiler_new_Node_ptr_407c1(node: *mut Node) -> Self {
        Self { base: ValueMatcher::<isize, 28>::compiler_new_Node_ptr_d3290(node) }
    }

    #[inline]
    pub unsafe fn Is_isize_ref(this: *const Self, value: *const isize) -> bool {
        ValueMatcher::<isize, 28>::compiler_HasResolvedValue_const_eb855(this as *const ValueMatcher<isize, 28>)
            && *ValueMatcher::<isize, 28>::compiler_ResolvedValue_const_3004d(this as *const ValueMatcher<isize, 28>)
                == *value
    }

    #[inline]
    pub unsafe fn IsInRange_isize_ref(this: *const Self, low: *const isize, high: *const isize) -> bool {
        ValueMatcher::<isize, 28>::compiler_HasResolvedValue_const_eb855(this as *const ValueMatcher<isize, 28>)
            && IsInRange_isize_isize(
                *ValueMatcher::<isize, 28>::compiler_ResolvedValue_const_3004d(this as *const ValueMatcher<isize, 28>),
                *low,
                *high,
            )
    }

    #[inline]
    pub unsafe fn IsMultipleOf_isize(this: *const Self, n: isize) -> bool {
        ValueMatcher::<isize, 28>::compiler_HasResolvedValue_const_eb855(this as *const ValueMatcher<isize, 28>)
            && rt::rem(
                *ValueMatcher::<isize, 28>::compiler_ResolvedValue_const_3004d(this as *const ValueMatcher<isize, 28>),
                n,
            ) == 0
    }

    #[inline]
    pub unsafe fn compiler_IsPowerOf2_const_31202(this: *const Self) -> bool {
        ValueMatcher::<isize, 28>::compiler_HasResolvedValue_const_eb855(this as *const ValueMatcher<isize, 28>)
            && *ValueMatcher::<isize, 28>::compiler_ResolvedValue_const_3004d(this as *const ValueMatcher<isize, 28>)
                > 0
            && (*ValueMatcher::<isize, 28>::compiler_ResolvedValue_const_3004d(this as *const ValueMatcher<isize, 28>)
                & (*ValueMatcher::<isize, 28>::compiler_ResolvedValue_const_3004d(
                    this as *const ValueMatcher<isize, 28>,
                ))
                .wrapping_sub(1))
                == 0
    }

    #[inline]
    pub unsafe fn compiler_IsNegativePowerOf2_const_bb7fa(this: *const Self) -> bool {
        ValueMatcher::<isize, 28>::compiler_HasResolvedValue_const_eb855(this as *const ValueMatcher<isize, 28>)
            && *ValueMatcher::<isize, 28>::compiler_ResolvedValue_const_3004d(this as *const ValueMatcher<isize, 28>)
                < 0
            && (*ValueMatcher::<isize, 28>::compiler_ResolvedValue_const_3004d(this as *const ValueMatcher<isize, 28>)
                == isize::MIN
                || ((*ValueMatcher::<isize, 28>::compiler_ResolvedValue_const_3004d(
                    this as *const ValueMatcher<isize, 28>,
                ))
                .wrapping_neg()
                    & (*ValueMatcher::<isize, 28>::compiler_ResolvedValue_const_3004d(
                        this as *const ValueMatcher<isize, 28>,
                    ))
                    .wrapping_neg()
                    .wrapping_sub(1))
                    == 0)
    }
}

impl IntMatcher<u32, 27> {
    #[inline]
    pub unsafe fn compiler_new_Node_ptr_d60cc(node: *mut Node) -> Self {
        Self { base: ValueMatcher::<u32, 27>::compiler_new_Node_ptr_6c79d(node) }
    }

    #[inline]
    pub unsafe fn Is_u32_ref(this: *const Self, value: *const u32) -> bool {
        (*this).base.compiler_HasResolvedValue_const_a8ed3()
            && *ValueMatcher::<u32, 27>::compiler_ResolvedValue_const_d18cd(this as *const ValueMatcher<u32, 27>)
                == *value
    }
}

impl IntMatcher<usize, 28> {
    #[inline]
    pub unsafe fn compiler_new_Node_ptr_dacc9(node: *mut Node) -> Self {
        Self { base: ValueMatcher::<usize, 28>::compiler_new_Node_ptr_e384c(node) }
    }

    #[inline]
    pub unsafe fn Is_usize_ref(this: *const Self, value: *const usize) -> bool {
        ValueMatcher::<usize, 28>::compiler_HasResolvedValue_const_eb855(this as *const ValueMatcher<usize, 28>)
            && *ValueMatcher::<usize, 28>::compiler_ResolvedValue_const_3004d(this as *const ValueMatcher<usize, 28>)
                == *value
    }
}

/// A pattern matcher for floating point constants.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FloatMatcher<T, const kOpcode: u32> {
    pub base: ValueMatcher<T, kOpcode>,
}

impl FloatMatcher<f32, 30> {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        ValueMatcher::<f32, 30>::op_assign(this as *mut ValueMatcher<f32, 30>, p1 as *mut ValueMatcher<f32, 30>);
        this
    }

    #[inline]
    pub unsafe fn compiler_new_Node_ptr_b32af(node: *mut Node) -> Self {
        Self { base: ValueMatcher::<f32, 30>::compiler_new_Node_ptr_efc80(node) }
    }

    #[inline]
    pub unsafe fn Is(this: *const Self, value: *const f32) -> bool {
        (*this).base.compiler_HasResolvedValue_const_a8ed3()
            && *ValueMatcher::<f32, 30>::compiler_ResolvedValue_const_d18cd(this as *const ValueMatcher<f32, 30>)
                == *value
    }

    #[inline]
    pub unsafe fn IsMinusZero(this: *const Self) -> bool {
        Self::Is(this, &(0.0f64 as f32))
            && signbit_void(*ValueMatcher::<f32, 30>::compiler_ResolvedValue_const_d18cd(
                this as *const ValueMatcher<f32, 30>,
            ))
    }

    #[inline]
    pub unsafe fn IsNaN(this: *const Self) -> bool {
        (*this).base.compiler_HasResolvedValue_const_a8ed3()
            && isnan(*ValueMatcher::<f32, 30>::compiler_ResolvedValue_const_d18cd(this as *const ValueMatcher<f32, 30>))
    }

    #[inline]
    pub unsafe fn IsZero(this: *const Self) -> bool {
        Self::Is(this, &(0.0f64 as f32))
            && !signbit_void(*ValueMatcher::<f32, 30>::compiler_ResolvedValue_const_d18cd(
                this as *const ValueMatcher<f32, 30>,
            ))
    }
}

impl FloatMatcher<f64, 23> {
    #[inline]
    pub unsafe fn compiler_new_Node_ptr_1260b(node: *mut Node) -> Self {
        Self { base: ValueMatcher::<f64, 23>::compiler_new_Node_ptr_038a6(node) }
    }

    #[inline]
    pub unsafe fn Is_f64_ref(this: *const Self, value: *const f64) -> bool {
        ValueMatcher::<f64, 23>::compiler_HasResolvedValue_const_eb855(this as *const ValueMatcher<f64, 23>)
            && *ValueMatcher::<f64, 23>::compiler_ResolvedValue_const_3004d(this as *const ValueMatcher<f64, 23>)
                == *value
    }

    #[inline]
    pub unsafe fn IsInRange(this: *const Self, low: *const f64, high: *const f64) -> bool {
        ValueMatcher::<f64, 23>::compiler_HasResolvedValue_const_eb855(this as *const ValueMatcher<f64, 23>)
            && *low
                <= *ValueMatcher::<f64, 23>::compiler_ResolvedValue_const_3004d(this as *const ValueMatcher<f64, 23>)
            && *ValueMatcher::<f64, 23>::compiler_ResolvedValue_const_3004d(this as *const ValueMatcher<f64, 23>)
                <= *high
    }

    #[inline]
    pub unsafe fn IsInteger(this: *const Self) -> bool {
        ValueMatcher::<f64, 23>::compiler_HasResolvedValue_const_eb855(this as *const ValueMatcher<f64, 23>)
            && rt::math::nearbyint(*ValueMatcher::<f64, 23>::compiler_ResolvedValue_const_3004d(
                this as *const ValueMatcher<f64, 23>,
            )) == *ValueMatcher::<f64, 23>::compiler_ResolvedValue_const_3004d(this as *const ValueMatcher<f64, 23>)
    }
}

/// A pattern matcher for floating point constants.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Float64Matcher {
    pub base: ValueMatcher<Float64, 31>,
}

impl Float64Matcher {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        ValueMatcher::<Float64, 31>::op_assign(
            this as *mut ValueMatcher<Float64, 31>,
            p1 as *mut ValueMatcher<Float64, 31>,
        );
        this
    }

    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self {
        Self { base: ValueMatcher::<Float64, 31>::compiler_new_Node_ptr_b1b3c(node) }
    }

    #[inline]
    pub unsafe fn ScalarValue(this: *const Self) -> f64 {
        Float64::get_scalar(ValueMatcher::<Float64, 31>::compiler_ResolvedValue_const_3004d(
            this as *const ValueMatcher<Float64, 31>,
        ))
    }

    #[inline]
    pub unsafe fn Is(this: *const Self, value: *const f64) -> bool {
        // Compare double with ScalarValue so that we get IEEE comparison semantics.
        ValueMatcher::<Float64, 31>::compiler_HasResolvedValue_const_eb855(this as *const ValueMatcher<Float64, 31>)
            && Self::ScalarValue(this) == *value
    }

    #[inline]
    pub unsafe fn IsMinusZero(this: *const Self) -> bool {
        Self::Is(this, &0.0) && signbit_void_f64(Self::ScalarValue(this))
    }

    #[inline]
    pub unsafe fn IsNaN(this: *const Self) -> bool {
        ValueMatcher::<Float64, 31>::compiler_HasResolvedValue_const_eb855(this as *const ValueMatcher<Float64, 31>)
            && Float64::is_nan(ValueMatcher::<Float64, 31>::compiler_ResolvedValue_const_3004d(
                this as *const ValueMatcher<Float64, 31>,
            ))
    }

    #[inline]
    pub unsafe fn IsZero(this: *const Self) -> bool {
        Self::Is(this, &0.0) && !signbit_void_f64(Self::ScalarValue(this))
    }

    #[inline]
    pub unsafe fn IsNormal(this: *const Self) -> bool {
        ValueMatcher::<Float64, 31>::compiler_HasResolvedValue_const_eb855(this as *const ValueMatcher<Float64, 31>)
            && isnormal_f64(Self::ScalarValue(this))
    }

    #[inline]
    pub unsafe fn IsPositiveOrNegativePowerOf2(this: *const Self) -> bool {
        if !ValueMatcher::<Float64, 31>::compiler_HasResolvedValue_const_eb855(this as *const ValueMatcher<Float64, 31>)
            || Self::ScalarValue(this) == 0.0
        {
            return false;
        }
        let value = Double::new_usize(
            (*ValueMatcher::<Float64, 31>::compiler_ResolvedValue_const_3004d(
                this as *const ValueMatcher<Float64, 31>,
            ))
            .get_bits(),
        );
        !value.IsInfinite() && IsPowerOfTwo_usize(value.Significand())
    }
}

/// A pattern matcher for heap object constants.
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
    pub unsafe fn new(node: *mut Node) -> Self {
        Self { base: ValueMatcher_Handle_HeapObject_25::compiler_new_Node_ptr_293c8(node) }
    }

    #[inline]
    pub unsafe fn Is(this: *const Self, value: *const Handle<HeapObject>) -> bool {
        ValueMatcher_Handle_HeapObject_25::compiler_HasResolvedValue_const_eb855(
            this as *const ValueMatcher_Handle_HeapObject_25,
        ) && (*ValueMatcher_Handle_HeapObject_25::compiler_ResolvedValue_const_3004d(
            this as *const ValueMatcher_Handle_HeapObject_25,
        ))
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
            *ValueMatcher_Handle_HeapObject_25::compiler_ResolvedValue_const_3004d(
                this as *const ValueMatcher_Handle_HeapObject_25,
            ),
        )
    }
}

/// A pattern matcher for external reference constants.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalReferenceMatcher {
    pub base: ValueMatcher<ExternalReference, 22>,
}

impl ExternalReferenceMatcher {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self {
        Self { base: ValueMatcher::<ExternalReference, 22>::compiler_new_Node_ptr_356ac(node) }
    }

    #[inline]
    pub unsafe fn Is(this: *const Self, value: *const ExternalReference) -> bool {
        ValueMatcher::<ExternalReference, 22>::compiler_HasResolvedValue_const_eb855(
            this as *const ValueMatcher<ExternalReference, 22>,
        ) && op_eq(
            *ValueMatcher::<ExternalReference, 22>::compiler_ResolvedValue_const_3004d(
                this as *const ValueMatcher<ExternalReference, 22>,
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
    pub left_: Left,
    pub right_: Left,
}

pub type Float32BinopMatcher = BinopMatcher<FloatMatcher<f32, 30>, 17>;

pub type Int32BinopMatcher = BinopMatcher<IntMatcher<i32, 27>, 4>;

pub type Int64BinopMatcher = BinopMatcher<IntMatcher<isize, 28>, 5>;

pub type Uint32BinopMatcher = BinopMatcher<IntMatcher<u32, 27>, 4>;

pub type Uint64BinopMatcher = BinopMatcher<IntMatcher<usize, 28>, 5>;

impl BinopMatcher<Float64Matcher, 18> {
    #[inline]
    pub unsafe fn compiler_ctor_Node_ptr_074c4(this: *mut Self, node: *mut Node) {
        *(this as *mut NodeMatcher) = NodeMatcher::new(node);
        (*this).left_ = Float64Matcher::new((*this).base.InputAt(0));
        (*this).right_ = Float64Matcher::new((*this).base.InputAt(1));
        if (*this).base.HasProperty(Operator::kCommutative) {
            Self::compiler_PutConstantOnRight_07e8f(this);
        }
    }

    #[inline]
    pub unsafe fn compiler_SwapInputs_a209e(this: *mut Self) {
        swap_Float64Matcher(&raw mut (*this).left_, &raw mut (*this).right_);
        // TODO(turbofan): This modification should notify the reducers using
        // BinopMatcher. Alternatively, all reducers (especially value numbering)
        // could ignore the ordering for commutative binops.
        Node::ReplaceInput((*this).base.node(), 0, (*Self::left(this)).base.base.node());
        Node::ReplaceInput((*this).base.node(), 1, (*Self::right(this)).base.base.node());
    }

    #[inline]
    pub unsafe fn compiler_PutConstantOnRight_07e8f(this: *mut Self) {
        if ValueMatcher::<Float64, 31>::compiler_HasResolvedValue_const_eb855(
            Self::left(this) as *const ValueMatcher<Float64, 31>
        ) && !ValueMatcher::<Float64, 31>::compiler_HasResolvedValue_const_eb855(
            Self::right(this) as *const ValueMatcher<Float64, 31>
        ) {
            Self::compiler_SwapInputs_a209e(this);
        }
    }
}

impl Float32BinopMatcher {
    #[inline]
    pub unsafe fn compiler_ctor_Node_ptr_b6581(this: *mut Self, node: *mut Node) {
        *(this as *mut NodeMatcher) = NodeMatcher::new(node);
        (*this).left_ = FloatMatcher::<f32, 30>::compiler_new_Node_ptr_b32af((*this).base.InputAt(0));
        (*this).right_ = FloatMatcher::<f32, 30>::compiler_new_Node_ptr_b32af((*this).base.InputAt(1));
        if (*this).base.HasProperty(Operator::kCommutative) {
            Self::compiler_PutConstantOnRight_5c0b1(this);
        }
    }

    #[inline]
    pub unsafe fn compiler_IsFoldable_const_f8079(this: *const Self) -> bool {
        (*Self::left(this)).base.compiler_HasResolvedValue_const_a8ed3()
            && (*Self::right(this)).base.compiler_HasResolvedValue_const_a8ed3()
    }

    #[inline]
    pub unsafe fn compiler_SwapInputs_b4895(this: *mut Self) {
        swap_Float32Matcher(&raw mut (*this).left_, &raw mut (*this).right_);
        // TODO(turbofan): This modification should notify the reducers using
        // BinopMatcher. Alternatively, all reducers (especially value numbering)
        // could ignore the ordering for commutative binops.
        Node::ReplaceInput((*this).base.node(), 0, (*Self::left(this)).base.base.node());
        Node::ReplaceInput((*this).base.node(), 1, (*Self::right(this)).base.base.node());
    }

    #[inline]
    pub unsafe fn compiler_PutConstantOnRight_5c0b1(this: *mut Self) {
        if (*Self::left(this)).base.compiler_HasResolvedValue_const_a8ed3()
            && !(*Self::right(this)).base.compiler_HasResolvedValue_const_a8ed3()
        {
            Self::compiler_SwapInputs_b4895(this);
        }
    }
}

impl BinopMatcher<HeapObjectMatcher, 9> {
    #[inline]
    pub unsafe fn compiler_ctor_Node_ptr_03fa5(this: *mut Self, node: *mut Node) {
        *(this as *mut NodeMatcher) = NodeMatcher::new(node);
        (*this).left_ = HeapObjectMatcher::new((*this).base.InputAt(0));
        (*this).right_ = HeapObjectMatcher::new((*this).base.InputAt(1));
        if (*this).base.HasProperty(Operator::kCommutative) {
            Self::compiler_PutConstantOnRight_35dee(this);
        }
    }

    #[inline]
    pub unsafe fn compiler_SwapInputs_d1796(this: *mut Self) {
        swap_HeapObjectMatcher(&raw mut (*this).left_, &raw mut (*this).right_);
        // TODO(turbofan): This modification should notify the reducers using
        // BinopMatcher. Alternatively, all reducers (especially value numbering)
        // could ignore the ordering for commutative binops.
        Node::ReplaceInput((*this).base.node(), 0, (*Self::left(this)).base.base.node());
        Node::ReplaceInput((*this).base.node(), 1, (*Self::right(this)).base.base.node());
    }

    #[inline]
    pub unsafe fn compiler_PutConstantOnRight_35dee(this: *mut Self) {
        if ValueMatcher_Handle_HeapObject_25::compiler_HasResolvedValue_const_eb855(
            Self::left(this) as *const ValueMatcher_Handle_HeapObject_25
        ) && !ValueMatcher_Handle_HeapObject_25::compiler_HasResolvedValue_const_eb855(
            Self::right(this) as *const ValueMatcher_Handle_HeapObject_25
        ) {
            Self::compiler_SwapInputs_d1796(this);
        }
    }
}

impl Int32BinopMatcher {
    #[inline]
    pub unsafe fn compiler_ctor_Node_ptr_49410(this: *mut Self, node: *mut Node) {
        *(this as *mut NodeMatcher) = NodeMatcher::new(node);
        (*this).left_ = IntMatcher::<i32, 27>::compiler_new_Node_ptr_ebc54((*this).base.InputAt(0));
        (*this).right_ = IntMatcher::<i32, 27>::compiler_new_Node_ptr_ebc54((*this).base.InputAt(1));
        if (*this).base.HasProperty(Operator::kCommutative) {
            Self::compiler_PutConstantOnRight_58d97(this);
        }
    }

    #[inline]
    pub unsafe fn compiler_ctor_Node_ptr_bool_ef23e(this: *mut Self, node: *mut Node, allow_input_swap: bool) {
        *(this as *mut NodeMatcher) = NodeMatcher::new(node);
        (*this).left_ = IntMatcher::<i32, 27>::compiler_new_Node_ptr_ebc54((*this).base.InputAt(0));
        (*this).right_ = IntMatcher::<i32, 27>::compiler_new_Node_ptr_ebc54((*this).base.InputAt(1));
        if allow_input_swap {
            Self::compiler_PutConstantOnRight_58d97(this);
        }
    }
}

impl Int64BinopMatcher {
    #[inline]
    pub unsafe fn compiler_ctor_Node_ptr_0a5ae(this: *mut Self, node: *mut Node) {
        *(this as *mut NodeMatcher) = NodeMatcher::new(node);
        (*this).left_ = IntMatcher::<isize, 28>::compiler_new_Node_ptr_407c1((*this).base.InputAt(0));
        (*this).right_ = IntMatcher::<isize, 28>::compiler_new_Node_ptr_407c1((*this).base.InputAt(1));
        if (*this).base.HasProperty(Operator::kCommutative) {
            Self::compiler_PutConstantOnRight_c9c93(this);
        }
    }

    #[inline]
    pub unsafe fn compiler_ctor_Node_ptr_bool_21689(this: *mut Self, node: *mut Node, allow_input_swap: bool) {
        *(this as *mut NodeMatcher) = NodeMatcher::new(node);
        (*this).left_ = IntMatcher::<isize, 28>::compiler_new_Node_ptr_407c1((*this).base.InputAt(0));
        (*this).right_ = IntMatcher::<isize, 28>::compiler_new_Node_ptr_407c1((*this).base.InputAt(1));
        if allow_input_swap {
            Self::compiler_PutConstantOnRight_c9c93(this);
        }
    }
}

impl Uint32BinopMatcher {
    #[inline]
    pub unsafe fn compiler_ctor_Node_ptr_09780(this: *mut Self, node: *mut Node) {
        *(this as *mut NodeMatcher) = NodeMatcher::new(node);
        (*this).left_ = IntMatcher::<u32, 27>::compiler_new_Node_ptr_d60cc((*this).base.InputAt(0));
        (*this).right_ = IntMatcher::<u32, 27>::compiler_new_Node_ptr_d60cc((*this).base.InputAt(1));
        if (*this).base.HasProperty(Operator::kCommutative) {
            Self::compiler_PutConstantOnRight_58d97(this);
        }
    }
}

impl Uint64BinopMatcher {
    #[inline]
    pub unsafe fn compiler_ctor_Node_ptr_5a392(this: *mut Self, node: *mut Node) {
        *(this as *mut NodeMatcher) = NodeMatcher::new(node);
        (*this).left_ = IntMatcher::<usize, 28>::compiler_new_Node_ptr_dacc9((*this).base.InputAt(0));
        (*this).right_ = IntMatcher::<usize, 28>::compiler_new_Node_ptr_dacc9((*this).base.InputAt(1));
        if (*this).base.HasProperty(Operator::kCommutative) {
            Self::compiler_PutConstantOnRight_c9c93(this);
        }
    }
}

impl<Left: Copy, const REP: u8> BinopMatcher<Left, REP> {
    #[inline]
    pub unsafe fn left(this: *const Self) -> *const Left { &raw const (*this).left_ }

    #[inline]
    pub unsafe fn right(this: *const Self) -> *const Left { &raw const (*this).right_ }

    #[inline]
    pub unsafe fn compiler_IsFoldable_const_8dc67<T: Copy, const N: u32>(this: *const Self) -> bool {
        ValueMatcher::<T, N>::compiler_HasResolvedValue_const_eb855(Self::left(this) as *const ValueMatcher<T, N>)
            && ValueMatcher::<T, N>::compiler_HasResolvedValue_const_eb855(
                Self::right(this) as *const ValueMatcher<T, N>
            )
    }
}

impl<T: Copy> BinopMatcher<IntMatcher<T, 27>, 4> {
    #[inline]
    pub unsafe fn compiler_IsFoldable_const_60931(this: *const Self) -> bool {
        (*Self::left(this)).base.compiler_HasResolvedValue_const_a8ed3()
            && (*Self::right(this)).base.compiler_HasResolvedValue_const_a8ed3()
    }

    #[inline]
    pub unsafe fn compiler_PutConstantOnRight_58d97(this: *mut Self) {
        if (*Self::left(this)).base.compiler_HasResolvedValue_const_a8ed3()
            && !(*Self::right(this)).base.compiler_HasResolvedValue_const_a8ed3()
        {
            Self::compiler_SwapInputs_26f4d(this);
        }
    }
}

impl<T: Copy, const N: u32, const REP: u8> BinopMatcher<IntMatcher<T, N>, REP> {
    #[inline]
    pub unsafe fn LeftEqualsRight(this: *const Self) -> bool {
        (*Self::left(this)).base.base.node() == (*Self::right(this)).base.base.node()
    }

    #[inline]
    pub unsafe fn OwnsInput(this: *mut Self, input: *mut Node) -> bool {
        let range_1 = Node::uses(input);
        let mut begin_1 = range_1.begin();
        let end_1 = range_1.end();
        while begin_1.op_ne(end_1) {
            let use_ = begin_1.op_deref();
            if use_ != (*this).base.node() {
                return false;
            }
            Node_Uses_const_iterator::op_inc(&raw mut begin_1);
        }
        true
    }

    #[inline]
    pub unsafe fn compiler_SwapInputs_26f4d(this: *mut Self) {
        __Cr_swap_T_T_41_32cc5::<T, N>(&raw mut (*this).left_, &raw mut (*this).right_);
        // TODO(turbofan): This modification should notify the reducers using
        // BinopMatcher. Alternatively, all reducers (especially value numbering)
        // could ignore the ordering for commutative binops.
        Node::ReplaceInput((*this).base.node(), 0, (*Self::left(this)).base.base.node());
        Node::ReplaceInput((*this).base.node(), 1, (*Self::right(this)).base.base.node());
    }
}

impl<T: Copy> BinopMatcher<IntMatcher<T, 28>, 5> {
    #[inline]
    pub unsafe fn compiler_PutConstantOnRight_c9c93(this: *mut Self) {
        if ValueMatcher::<T, 28>::compiler_HasResolvedValue_const_eb855(Self::left(this) as *const ValueMatcher<T, 28>)
            && !ValueMatcher::<T, 28>::compiler_HasResolvedValue_const_eb855(
                Self::right(this) as *const ValueMatcher<T, 28>
            )
        {
            Self::compiler_SwapInputs_26f4d(this);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScaleMatcher<BinopMatcher, const kMulOpcode: u32, const kShiftOpcode: u32> {
    pub scale_: i32,
    pub power_of_two_plus_one_: bool,
    pub _of: std::marker::PhantomData<BinopMatcher>,
}

pub type Int32ScaleMatcher = ScaleMatcher<Int32BinopMatcher, 410, 401>;

pub type Int64ScaleMatcher = ScaleMatcher<Int64BinopMatcher, 432, 421>;

impl Int32ScaleMatcher {
    #[inline]
    pub unsafe fn compiler_new_Node_ptr_bool_4e613(node: *mut Node, allow_power_of_two_plus_one: bool) -> Self {
        let mut this = Self { scale_: -1, power_of_two_plus_one_: false, _of: std::marker::PhantomData };
        if Node::InputCount(node) < 2 {
            return this;
        }
        rt::local!(m, Int32BinopMatcher);
        Int32BinopMatcher::compiler_ctor_Node_ptr_49410(m, node);
        if Node::opcode(node) == 401 {
            if (*Int32BinopMatcher::right(m)).base.compiler_HasResolvedValue_const_a8ed3() {
                let value = *ValueMatcher::<i32, 27>::compiler_ResolvedValue_const_d18cd(
                    Int32BinopMatcher::right(m) as *const ValueMatcher<i32, 27>
                );
                if value >= 0 && value <= 3 {
                    this.scale_ = value;
                }
            }
        } else if Node::opcode(node) == 410 {
            if (*Int32BinopMatcher::right(m)).base.compiler_HasResolvedValue_const_a8ed3() {
                let value = *ValueMatcher::<i32, 27>::compiler_ResolvedValue_const_d18cd(
                    Int32BinopMatcher::right(m) as *const ValueMatcher<i32, 27>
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
    pub unsafe fn compiler_new_Node_ptr_bool_23edf(node: *mut Node, allow_power_of_two_plus_one: bool) -> Self {
        let mut this = Self { scale_: -1, power_of_two_plus_one_: false, _of: std::marker::PhantomData };
        if Node::InputCount(node) < 2 {
            return this;
        }
        rt::local!(m, Int64BinopMatcher);
        Int64BinopMatcher::compiler_ctor_Node_ptr_0a5ae(m, node);
        if Node::opcode(node) == 421 {
            if ValueMatcher::<isize, 28>::compiler_HasResolvedValue_const_eb855(
                Int64BinopMatcher::right(m) as *const ValueMatcher<isize, 28>
            ) {
                let value = *ValueMatcher::<isize, 28>::compiler_ResolvedValue_const_3004d(
                    Int64BinopMatcher::right(m) as *const ValueMatcher<isize, 28>
                );
                if value >= 0 && value <= 3 {
                    this.scale_ = value as i32;
                }
            }
        } else if Node::opcode(node) == 432 {
            if ValueMatcher::<isize, 28>::compiler_HasResolvedValue_const_eb855(
                Int64BinopMatcher::right(m) as *const ValueMatcher<isize, 28>
            ) {
                let value = *ValueMatcher::<isize, 28>::compiler_ResolvedValue_const_3004d(
                    Int64BinopMatcher::right(m) as *const ValueMatcher<isize, 28>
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

impl<T: Copy, const N: u32, const M: u8, const kMulOpcode: u32, const kShiftOpcode: u32>
    ScaleMatcher<BinopMatcher<IntMatcher<T, N>, M>, kMulOpcode, kShiftOpcode>
{
    #[inline]
    pub unsafe fn matches(self) -> bool { self.scale_ != -1 }

    #[inline]
    pub unsafe fn scale(self) -> i32 { self.scale_ }

    #[inline]
    pub unsafe fn power_of_two_plus_one(self) -> bool { self.power_of_two_plus_one_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddMatcher<
    BinopMatcher,
    const AddOpcode: u32,
    const SubOpcode: u32,
    const kMulOpcode: u32,
    const kShiftOpcode: u32,
> {
    pub base: BinopMatcher,
    pub scale_: i32,
    pub power_of_two_plus_one_: bool,
}

pub type Int32AddMatcher = AddMatcher<Int32BinopMatcher, 406, 408, 410, 401>;

pub type Int64AddMatcher = AddMatcher<Int64BinopMatcher, 428, 430, 432, 421>;

impl Int32AddMatcher {
    pub const compiler_kAddOpcode_ae579: IrOpcode_Value = 406;

    pub const compiler_kSubOpcode_6c937: IrOpcode_Value = 408;

    #[inline]
    pub unsafe fn compiler_ctor_Node_ptr_0f267(this: *mut Self, node: *mut Node) {
        Int32BinopMatcher::compiler_ctor_Node_ptr_bool_ef23e(
            this as *mut Int32BinopMatcher,
            node,
            Operator::HasProperty(Node::op(node), Operator::kCommutative),
        );
        (*this).scale_ = -1;
        (*this).power_of_two_plus_one_ = false;
        Self::compiler_Initialize_Node_ptr_bool_05314(
            this,
            node,
            Operator::HasProperty(Node::op(node), Operator::kCommutative),
        );
    }

    #[inline]
    pub unsafe fn compiler_Initialize_Node_ptr_bool_05314(this: *mut Self, node: *mut Node, allow_input_swap: bool) {
        let left_matcher = Int32ScaleMatcher::compiler_new_Node_ptr_bool_4e613(
            (*Int32BinopMatcher::left(this as *const Int32BinopMatcher)).base.base.node(),
            true,
        );
        if left_matcher.matches() {
            (*this).scale_ = left_matcher.scale();
            (*this).power_of_two_plus_one_ = left_matcher.power_of_two_plus_one();
            return;
        }
        if !allow_input_swap {
            return;
        }
        let right_matcher = Int32ScaleMatcher::compiler_new_Node_ptr_bool_4e613(
            (*Int32BinopMatcher::right(this as *const Int32BinopMatcher)).base.base.node(),
            true,
        );
        if right_matcher.matches() {
            (*this).scale_ = right_matcher.scale();
            (*this).power_of_two_plus_one_ = right_matcher.power_of_two_plus_one();
            Int32BinopMatcher::compiler_SwapInputs_26f4d(this as *mut Int32BinopMatcher);
            return;
        }
        if (*Int32BinopMatcher::left(this as *const Int32BinopMatcher)).base.base.opcode()
            != Self::compiler_kSubOpcode_6c937
            && (*Int32BinopMatcher::left(this as *const Int32BinopMatcher)).base.base.opcode()
                != Self::compiler_kAddOpcode_ae579
            && ((*Int32BinopMatcher::right(this as *const Int32BinopMatcher)).base.base.opcode()
                == Self::compiler_kAddOpcode_ae579
                || (*Int32BinopMatcher::right(this as *const Int32BinopMatcher)).base.base.opcode()
                    == Self::compiler_kSubOpcode_6c937)
        {
            Int32BinopMatcher::compiler_SwapInputs_26f4d(this as *mut Int32BinopMatcher);
        }
    }
}

impl Int64AddMatcher {
    pub const compiler_kAddOpcode_8405a: IrOpcode_Value = 428;

    pub const compiler_kSubOpcode_c4a0a: IrOpcode_Value = 430;

    #[inline]
    pub unsafe fn compiler_ctor_Node_ptr_095cf(this: *mut Self, node: *mut Node) {
        Int64BinopMatcher::compiler_ctor_Node_ptr_bool_21689(
            this as *mut Int64BinopMatcher,
            node,
            Operator::HasProperty(Node::op(node), Operator::kCommutative),
        );
        (*this).scale_ = -1;
        (*this).power_of_two_plus_one_ = false;
        Self::compiler_Initialize_Node_ptr_bool_df973(
            this,
            node,
            Operator::HasProperty(Node::op(node), Operator::kCommutative),
        );
    }

    #[inline]
    pub unsafe fn compiler_Initialize_Node_ptr_bool_df973(this: *mut Self, node: *mut Node, allow_input_swap: bool) {
        let left_matcher = Int64ScaleMatcher::compiler_new_Node_ptr_bool_23edf(
            (*Int64BinopMatcher::left(this as *const Int64BinopMatcher)).base.base.node(),
            true,
        );
        if left_matcher.matches() {
            (*this).scale_ = left_matcher.scale();
            (*this).power_of_two_plus_one_ = left_matcher.power_of_two_plus_one();
            return;
        }
        if !allow_input_swap {
            return;
        }
        let right_matcher = Int64ScaleMatcher::compiler_new_Node_ptr_bool_23edf(
            (*Int64BinopMatcher::right(this as *const Int64BinopMatcher)).base.base.node(),
            true,
        );
        if right_matcher.matches() {
            (*this).scale_ = right_matcher.scale();
            (*this).power_of_two_plus_one_ = right_matcher.power_of_two_plus_one();
            Int64BinopMatcher::compiler_SwapInputs_26f4d(this as *mut Int64BinopMatcher);
            return;
        }
        if (*Int64BinopMatcher::left(this as *const Int64BinopMatcher)).base.base.opcode()
            != Self::compiler_kSubOpcode_c4a0a
            && (*Int64BinopMatcher::left(this as *const Int64BinopMatcher)).base.base.opcode()
                != Self::compiler_kAddOpcode_8405a
            && ((*Int64BinopMatcher::right(this as *const Int64BinopMatcher)).base.base.opcode()
                == Self::compiler_kAddOpcode_8405a
                || (*Int64BinopMatcher::right(this as *const Int64BinopMatcher)).base.base.opcode()
                    == Self::compiler_kSubOpcode_c4a0a)
        {
            Int64BinopMatcher::compiler_SwapInputs_26f4d(this as *mut Int64BinopMatcher);
        }
    }
}

impl<
    T: Copy,
    const N: u32,
    const M: u8,
    const AddOpcode: u32,
    const SubOpcode: u32,
    const kMulOpcode: u32,
    const kShiftOpcode: u32,
> AddMatcher<BinopMatcher<IntMatcher<T, N>, M>, AddOpcode, SubOpcode, kMulOpcode, kShiftOpcode>
{
    #[inline]
    pub unsafe fn HasIndexInput(this: *const Self) -> bool { (*this).scale_ != -1 }

    #[inline]
    pub unsafe fn IndexInput(this: *const Self) -> *mut Node {
        Node::InputAt(
            (*BinopMatcher::<IntMatcher<T, N>, M>::left(this as *const BinopMatcher<IntMatcher<T, N>, M>))
                .base
                .base
                .node(),
            0,
        )
    }

    #[inline]
    pub unsafe fn scale(this: *const Self) -> i32 { (*this).scale_ }

    #[inline]
    pub unsafe fn power_of_two_plus_one(this: *const Self) -> bool { (*this).power_of_two_plus_one_ }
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
pub unsafe fn op_or(lhs: AddressOption, rhs: AddressOption) -> Flags<u8, u8> {
    base_op_or_T_T_62dcf(Flags::<u8, u8>::base_new_T_a7beb(lhs), rhs)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaseWithIndexAndDisplacementMatcher<AddMatcher> {
    pub matches_: bool,
    pub index_: *mut Node,
    pub scale_: i32,
    pub base_: *mut Node,
    pub displacement_: *mut Node,
    pub displacement_mode_: DisplacementMode,
    pub _of: std::marker::PhantomData<AddMatcher>,
}

impl<T: Copy, const N: u32, const M: u8, const K: u32, const L: u32, const N2: u32, const N2_2: u32>
    BaseWithIndexAndDisplacementMatcher<AddMatcher<BinopMatcher<IntMatcher<T, N>, M>, K, L, N2, N2_2>>
{
    #[inline]
    pub unsafe fn matches(this: *const Self) -> bool { (*this).matches_ }

    #[inline]
    pub unsafe fn index(this: *const Self) -> *mut Node { (*this).index_ }

    #[inline]
    pub unsafe fn scale(this: *const Self) -> i32 { (*this).scale_ }

    #[inline]
    pub unsafe fn base(this: *const Self) -> *mut Node { (*this).base_ }

    #[inline]
    pub unsafe fn displacement(this: *const Self) -> *mut Node { (*this).displacement_ }

    #[inline]
    pub unsafe fn displacement_mode(this: *const Self) -> DisplacementMode { (*this).displacement_mode_ }

    /// Warning: When {node} is used by a Add/Sub instruction, this function does
    /// not guarantee the Add/Sub will be part of a addressing operand.
    #[inline]
    pub unsafe fn OwnedByAddressingOperand(node: *mut Node) -> bool {
        let range_1 = Node::use_edges(node);
        let mut begin_1 = range_1.begin();
        let end_1 = range_1.end();
        while begin_1.op_ne(end_1) {
            let use_ = begin_1.op_deref();
            let from = use_.from();
            match Node::opcode(from) {
                IrOpcode::kLoad
                | IrOpcode::kLoadImmutable
                | IrOpcode::kTrappingLoad
                | IrOpcode::kLoadTrapOnNull
                | IrOpcode::kInt32Add
                | IrOpcode::kInt64Add => {
                    // Skip addressing uses.
                }
                IrOpcode::kInt32Sub => {
                    // If the subtrahend is not a constant, it is not an addressing use.
                    if Node::opcode(Node::InputAt(from, 1)) != IrOpcode::kInt32Constant {
                        return false;
                    }
                }
                IrOpcode::kInt64Sub => {
                    // If the subtrahend is not a constant, it is not an addressing use.
                    if Node::opcode(Node::InputAt(from, 1)) != IrOpcode::kInt64Constant {
                        return false;
                    }
                }
                IrOpcode::kStore | IrOpcode::kTrappingStore | IrOpcode::kStoreTrapOnNull => {
                    // If the stored value is this node, it is not an addressing use.
                    if Node::InputAt(from, 2) == node {
                        return false;
                    }
                }
                _ => {
                    // Non-addressing use found.
                    return false;
                }
            }
            Node_UseEdges_iterator::op_inc(&raw mut begin_1);
        }
        true
    }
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
