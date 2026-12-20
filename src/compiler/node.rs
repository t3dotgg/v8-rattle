// Copyright 2013 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/node.cc, src/compiler/node.h

use std::ptr;
use crate::lib::ostream::{ostream, print_str};
use crate::src::base::bit_field::{
    BIT_FIELD_MASK_1, BIT_FIELD_SHIFT_0, BIT_FIELD_SHIFT_1, BIT_FIELD_SHIFT_24, BIT_FIELD_SHIFT_28, BitField,
};
use crate::src::base::flags::Eq;
use crate::src::base::hashing::{Begin, End};
use crate::src::base::logging::{check, check_implies, v8_fatal};
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::operator::{OpShl, Operator, print_operator};
use crate::src::compiler::turbofan_types::Type;
use crate::src::copies::lib::ostream::endl;
use crate::src::utils::ostreams::StdoutStream;
use crate::src::zone::zone::Zone;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{Deref, Inc_2, Ne};

/// A Node is the basic primitive of graphs. Nodes are chained together by
/// input/use chains but by default otherwise contain only an identifying number
/// which specific applications of graphs and nodes can use to index auxiliary
/// out-of-line data, especially transient data.
///
/// In addition Nodes only contain a mutable Operator that may change during
/// compilation, e.g. during lowering passes. Other information that needs to be
/// associated with Nodes during compilation must be stored out-of-line indexed
/// by the Node's id.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Node {
    pub op: *const Operator,
    pub type_: Type,
    pub mark: u32,
    pub bit_field: u32,
    pub first_use: *mut NodeUse,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UseEdges {
    pub node: *mut Node,
}

impl UseEdges {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeUses {
    pub node: *mut Node,
}

impl NodeUses {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node } }
}

/// Out of line storage for inputs when the number of inputs overflowed the
/// capacity of the inline-allocated space.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OutOfLineInputs {
    pub node: *mut Node,
    pub count: i32,
    pub capacity: i32,
}

/// A link in the use chain for a node. Every input {i} to a node {n} has an
/// associated {Use} which is linked into the use chain of the {i} node.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeUse {
    pub next: *mut NodeUse,
    pub prev: *mut NodeUse,
    pub bit_field: u32,
}

impl NodeUse {
    #[inline]
    pub unsafe fn input_index(this: *const Self) -> i32 {
        BitField::<u32, 1, 31, u32>::decode::<{ BIT_FIELD_MASK_1 }, { BIT_FIELD_SHIFT_1 }>((*this).bit_field) as i32
    }

    #[inline]
    pub unsafe fn is_inline_use(this: *const Self) -> bool {
        <BitField<bool, 0, 1>>::decode::<{ <BitField<bool, 0, 1>>::MASK_BOOL }>((*this).bit_field)
    }

    #[inline]
    pub unsafe fn input_ptr(this: *mut Self) -> *mut *mut Node {
        let index = Self::input_index(this);
        let start = this.add(1).offset(index as isize);
        let inputs: *mut *mut Node = if Self::is_inline_use(this) {
            Node::inline_inputs(start as *const Node)
        } else {
            OutOfLineInputs::inputs(start as *mut OutOfLineInputs)
        };
        inputs.offset(index as isize)
    }

    #[inline]
    pub unsafe fn from(this: *mut Self) -> *mut Node {
        let start = this.add(1).offset(Self::input_index(this) as isize);
        if Self::is_inline_use(this) { start as *mut Node } else { (*(start as *mut OutOfLineInputs)).node }
    }
}

impl Node {
    #[inline]
    pub unsafe fn op(this: *const Self) -> *const Operator { (*this).op }

    #[inline]
    // DCHECK_GE(IrOpcode::LAST, op->opcode());
    pub unsafe fn opcode(this: *const Self) -> IrOpcodeValue {
        IrOpcodeValue::from_raw(Operator::opcode((*this).op) as u32)
    }

    #[inline]
    pub unsafe fn id(this: *const Self) -> u32 {
        BitField::<u32, 0, 24, u32>::decode::<{ BitField::<u32, 0, 24, u32>::MASK_U32 }, { BIT_FIELD_SHIFT_0 }>(
            (*this).bit_field,
        )
    }

    #[inline]
    pub unsafe fn input_count(this: *const Self) -> i32 {
        (if Self::has_inline_inputs(this) {
            BitField::<u32, 24, 4, u32>::decode::<{ BitField::<u32, 24, 4, u32>::MASK_U32 }, { BIT_FIELD_SHIFT_24 }>(
                (*this).bit_field,
            )
        } else {
            (*Self::outline_inputs(this)).count as u32
        }) as i32
    }

    #[inline]
    // DCHECK_LE(0, index);
    // DCHECK_LT(index, InputCount());
    pub unsafe fn input_at(this: *const Self, index: i32) -> *mut Self { *Self::get_input_ptr_const(this, index) }

    #[inline]
    pub unsafe fn replace_input(this: *mut Self, index: i32, new_to: *mut Self) {
        rt::dcheck!(0 <= index);
        rt::dcheck!(index < Self::input_count(this));
        let input_ptr = Self::get_input_ptr(this, index);
        let old_to = *input_ptr;
        if old_to != new_to {
            let use_ = Self::get_use_ptr(this, index);
            if !old_to.is_null() {
                Self::remove_use(old_to, use_);
            }
            *input_ptr = new_to;
            if !new_to.is_null() {
                Self::append_use(new_to, use_);
            }
        }
    }

    #[inline]
    pub unsafe fn use_edges(this: *mut Self) -> UseEdges { UseEdges::new(this) }

    #[inline]
    pub unsafe fn uses(this: *mut Self) -> NodeUses { NodeUses::new(this) }

    #[inline]
    pub unsafe fn print(this: *const Self) { Self::print_with_depth(this, 1); }

    #[inline]
    pub unsafe fn inline_inputs(this: *const Self) -> *mut *mut Self { Self::inputs_location(this) as *mut *mut Self }

    #[inline]
    pub unsafe fn outline_inputs(this: *const Self) -> *mut OutOfLineInputs {
        *(Self::inputs_location(this) as *mut *mut OutOfLineInputs)
    }

    #[inline]
    pub unsafe fn set_outline_inputs(this: *mut Self, outline: *mut OutOfLineInputs) {
        *(Self::inputs_location(this) as *mut *mut OutOfLineInputs) = outline;
    }

    #[inline]
    pub unsafe fn get_input_ptr_const(this: *const Self, input_index: i32) -> *const *mut Self {
        if Self::has_inline_inputs(this) {
            Self::inline_inputs(this).offset(input_index as isize)
        } else {
            OutOfLineInputs::inputs(Self::outline_inputs(this)).offset(input_index as isize)
        }
    }

    #[inline]
    pub unsafe fn get_input_ptr(this: *mut Self, input_index: i32) -> *mut *mut Self {
        if Self::has_inline_inputs(this) {
            Self::inline_inputs(this).offset(input_index as isize)
        } else {
            OutOfLineInputs::inputs(Self::outline_inputs(this)).offset(input_index as isize)
        }
    }

    #[inline]
    pub unsafe fn get_use_ptr(this: *mut Self, input_index: i32) -> *mut NodeUse {
        let ptr: *mut NodeUse = if Self::has_inline_inputs(this) {
            this as *mut NodeUse
        } else {
            Self::outline_inputs(this) as *mut NodeUse
        };
        ptr.offset((-1 - input_index) as isize)
    }

    /// Only NodeProperties should manipulate the op.
    #[inline]
    pub unsafe fn set_op(this: *mut Self, op: *const Operator) { (*this).op = op; }

    /// Only NodeProperties should manipulate the type.
    #[inline]
    pub unsafe fn type_(this: *const Self) -> Type { (*this).type_ }

    #[inline]
    pub unsafe fn set_type(this: *mut Self, type_: Type) { (*this).type_ = type_; }

    /// Only NodeMarkers should manipulate the marks on nodes.
    #[inline]
    pub unsafe fn mark(this: *const Self) -> u32 { (*this).mark }

    #[inline]
    pub unsafe fn set_mark(this: *mut Self, mark: u32) { (*this).mark = mark; }

    #[inline]
    pub unsafe fn has_inline_inputs(this: *const Self) -> bool {
        BitField::<u32, 24, 4, u32>::decode::<{ BitField::<u32, 24, 4, u32>::MASK_U32 }, { BIT_FIELD_SHIFT_24 }>(
            (*this).bit_field,
        ) != Self::OUTLINE_MARKER as u32
    }

    pub const OUTLINE_MARKER: i32 = BitField::<u32, 24, 4, u32>::MAX as i32;

    pub const MAX_INLINE_CAPACITY: i32 = (BitField::<u32, 28, 4, u32>::MAX - 1) as i32;

    #[inline]
    pub unsafe fn inputs_location(this: *const Self) -> usize { (this as usize).wrapping_add(size_of::<Self>()) }
}

impl OutOfLineInputs {
    /// Inputs are allocated right behind the OutOfLineInputs instance.
    #[inline]
    pub unsafe fn inputs(this: *mut Self) -> *mut *mut Node {
        (this as usize).wrapping_add(size_of::<Self>()) as *mut *mut Node
    }
}

/// Base class for node wrappers.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeWrapper {
    pub node: *mut Node,
}

impl NodeWrapper {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node } }

    #[inline]
    pub unsafe fn to_node_ptr(self) -> *mut Node { self.node }

    #[inline]
    pub unsafe fn arrow(self) -> *mut Node { self.node }

    #[inline]
    pub unsafe fn node(self) -> *mut Node { self.node }

    #[inline]
    pub unsafe fn set_node(this: *mut Self, node: *mut Node) {
        rt::dcheck!(!node.is_null());
        (*this).node = node;
    }
}

// Wrapper classes for special node/edge types (effect, control, frame states).

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Effect {
    pub base: NodeWrapper,
}

impl Effect {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self {
        // TODO(jgruber): Remove the End special case.
        Self { base: NodeWrapper::new(node) }
    }

    /// Support the common `Node* x = effect = ...` pattern.
    #[inline]
    pub unsafe fn assign(this: *mut Self, value: *mut Node) -> *mut Node {
        rt::dcheck!(Operator::effect_output_count(Node::op(value)) > 0);
        NodeWrapper::set_node(this as *mut NodeWrapper, value);
        value
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Control {
    pub base: NodeWrapper,
}

impl Control {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self {
        // TODO(jgruber): Remove the End special case.
        Self { base: NodeWrapper::new(node) }
    }

    /// Support the common `Node* x = control = ...` pattern.
    #[inline]
    pub unsafe fn assign(this: *mut Self, value: *mut Node) -> *mut Node {
        rt::dcheck!(Operator::control_output_count(Node::op(value)) > 0);
        NodeWrapper::set_node(this as *mut NodeWrapper, value);
        value
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InputEdges {
    pub input_root: *mut *mut Node,
    pub use_root: *mut NodeUse,
    pub count: i32,
}

impl InputEdges {
    #[inline]
    pub unsafe fn new(input_root: *mut *mut Node, use_root: *mut NodeUse, count: i32) -> Self {
        Self { input_root, use_root, count }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeInputs {
    pub input_root: *const *mut Node,
    pub count: i32,
}

impl NodeInputs {
    #[inline]
    pub unsafe fn empty(self) -> bool { self.count == 0 }

    #[inline]
    pub unsafe fn count(self) -> i32 { self.count }

    #[inline]
    pub unsafe fn new(input_root: *const *mut Node, count: i32) -> Self { Self { input_root, count } }
}

/// An encapsulation for information associated with a single use of a node as an
/// input from another node, allowing access to both the defining node and
/// the node having the input.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Edge {
    pub use_: *mut NodeUse,
    pub input_ptr: *mut *mut Node,
}

impl Edge {
    #[inline]
    pub unsafe fn from(self) -> *mut Node { NodeUse::from(self.use_) }

    #[inline]
    pub unsafe fn to(self) -> *mut Node { *self.input_ptr }

    #[inline]
    pub unsafe fn index(self) -> i32 {
        let index = NodeUse::input_index(self.use_);
        rt::dcheck!(index < Node::input_count(NodeUse::from(self.use_)));
        index
    }

    #[inline]
    pub unsafe fn update_to(this: *mut Self, new_to: *mut Node) {
        let old_to = *(*this).input_ptr;
        if old_to != new_to {
            if !old_to.is_null() {
                Node::remove_use(old_to, (*this).use_);
            }
            *(*this).input_ptr = new_to;
            if !new_to.is_null() {
                Node::append_use(new_to, (*this).use_);
            }
        }
    }

    #[inline]
    // DCHECK_NOT_NULL(use);
    // DCHECK_NOT_NULL(input_ptr);
    // DCHECK_EQ(input_ptr, use->input_ptr());
    pub unsafe fn new(use_: *mut NodeUse, input_ptr: *mut *mut Node) -> Self { Self { use_, input_ptr } }
}

impl Node {
    #[inline]
    pub unsafe fn is_dead(this: *const Self) -> bool {
        let inputs = Self::inputs(this);
        inputs.count() > 0 && inputs.index(0).is_null()
    }

    #[inline]
    pub unsafe fn input_edges(this: *mut Self) -> InputEdges {
        let inline_count = BitField::<u32, 24, 4, u32>::decode::<
            { BitField::<u32, 24, 4, u32>::MASK_U32 },
            { BIT_FIELD_SHIFT_24 },
        >((*this).bit_field) as i32;
        if inline_count != Self::OUTLINE_MARKER {
            InputEdges::new(Self::inline_inputs(this), (this as *mut NodeUse).sub(1), inline_count)
        } else {
            InputEdges::new(
                OutOfLineInputs::inputs(Self::outline_inputs(this)),
                (Self::outline_inputs(this) as *mut NodeUse).sub(1),
                (*Self::outline_inputs(this)).count,
            )
        }
    }

    #[inline]
    pub unsafe fn inputs(this: *const Self) -> NodeInputs {
        let inline_count = BitField::<u32, 24, 4, u32>::decode::<
            { BitField::<u32, 24, 4, u32>::MASK_U32 },
            { BIT_FIELD_SHIFT_24 },
        >((*this).bit_field) as i32;
        if inline_count != Self::OUTLINE_MARKER {
            NodeInputs::new(Self::inline_inputs(this), inline_count)
        } else {
            NodeInputs::new(OutOfLineInputs::inputs(Self::outline_inputs(this)), (*Self::outline_inputs(this)).count)
        }
    }
}

/// A forward iterator to visit the edges for the input dependencies of a node.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct InputEdgesIterator {
    pub use_: *mut NodeUse,
    pub input_ptr: *mut *mut Node,
}

impl InputEdgesIterator {
    #[inline]
    pub unsafe fn deref(self) -> Edge { Edge::new(self.use_, self.input_ptr) }

    #[inline]
    pub unsafe fn eq(self, other: Self) -> bool { self.input_ptr == other.input_ptr }

    #[inline]
    pub unsafe fn ne(self, other: Self) -> bool { !self.eq(other) }

    #[inline]
    pub unsafe fn inc(this: *mut Self) -> *mut Self {
        (*this).input_ptr = (*this).input_ptr.add(1);
        (*this).use_ = (*this).use_.sub(1);
        this
    }

    #[inline]
    pub unsafe fn new(use_: *mut NodeUse, input_ptr: *mut *mut Node) -> Self { Self { use_, input_ptr } }
}

impl InputEdges {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> InputEdgesIterator {
        InputEdgesIterator::new((*this).use_root, (*this).input_root)
    }

    #[inline]
    pub unsafe fn end(this: *const Self) -> InputEdgesIterator {
        InputEdgesIterator::new(
            (*this).use_root.offset(((*this).count as isize).wrapping_neg()),
            (*this).input_root.offset((*this).count as isize),
        )
    }
}

/// A forward iterator to visit the inputs of a node.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct InputsConstIterator {
    pub input_ptr: *const *mut Node,
}

impl InputsConstIterator {
    #[inline]
    pub unsafe fn deref(self) -> *mut Node { *self.input_ptr }

    #[inline]
    pub unsafe fn eq(self, other: Self) -> bool { self.input_ptr == other.input_ptr }

    #[inline]
    pub unsafe fn ne(self, other: Self) -> bool { !self.eq(other) }

    #[inline]
    pub unsafe fn inc(this: *mut Self) -> *mut Self {
        (*this).input_ptr = (*this).input_ptr.add(1);
        this
    }

    #[inline]
    pub unsafe fn new(input_ptr: *const *mut Node) -> Self { Self { input_ptr } }
}

rt::forward!(InputsConstIterator as Deref: deref(this: Self) -> *mut Node = Self::deref);
rt::forward!(InputsConstIterator as Eq<InputsConstIterator>: eq(this: Self, other: Self) -> bool = Self::eq);
rt::forward!(InputsConstIterator as Ne: ne(this: Self, other: Self) -> bool = Self::ne);
rt::forward!(InputsConstIterator as Inc_2: inc(this: *mut Self) -> *mut Self = Self::inc);

impl NodeInputs {
    #[inline]
    pub unsafe fn begin(self) -> InputsConstIterator { InputsConstIterator::new(self.input_root) }
}

rt::forward!(NodeInputs as Begin<InputsConstIterator>: begin(this: Self) -> InputsConstIterator = Self::begin);

impl NodeInputs {
    #[inline]
    pub unsafe fn end(self) -> InputsConstIterator {
        InputsConstIterator::new(self.input_root.offset(self.count as isize))
    }
}

rt::forward!(NodeInputs as End<InputsConstIterator>: end(this: Self) -> InputsConstIterator = Self::end);

impl NodeInputs {
    #[inline]
    pub unsafe fn index(self, index: i32) -> *mut Node { *self.input_root.offset(index as isize) }
}

/// A forward iterator to visit the uses edges of a node.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UseEdgesIterator {
    pub current: *mut NodeUse,
    pub next: *mut NodeUse,
}

impl UseEdgesIterator {
    #[inline]
    pub unsafe fn deref(self) -> Edge { Edge::new(self.current, NodeUse::input_ptr(self.current)) }

    #[inline]
    pub unsafe fn eq(self, other: Self) -> bool { self.current == other.current }

    #[inline]
    pub unsafe fn ne(self, other: Self) -> bool { !self.eq(other) }

    #[inline]
    pub unsafe fn inc(this: *mut Self) -> *mut Self {
        rt::dcheck!(!(*this).current.is_null());
        (*this).current = (*this).next;
        (*this).next = if !(*this).current.is_null() { (*(*this).current).next } else { ptr::null_mut() };
        this
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { current: ptr::null_mut(), next: ptr::null_mut() } }

    #[inline]
    pub unsafe fn with_node(node: *mut Node) -> Self {
        let mut this = Self { current: (*node).first_use, next: ptr::null_mut() };
        this.next = if !this.current.is_null() { (*this.current).next } else { ptr::null_mut() };
        this
    }
}

impl UseEdges {
    #[inline]
    pub unsafe fn begin(self) -> UseEdgesIterator { UseEdgesIterator::with_node(self.node) }

    #[inline]
    pub unsafe fn end(self) -> UseEdgesIterator { UseEdgesIterator::new() }
}

/// A forward iterator to visit the uses of a node.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UsesConstIterator {
    pub current: *mut NodeUse,
}

impl UsesConstIterator {
    #[inline]
    pub unsafe fn deref(self) -> *mut Node { NodeUse::from(self.current) }

    #[inline]
    pub unsafe fn eq(self, other: Self) -> bool { other.current == self.current }

    #[inline]
    pub unsafe fn ne(self, other: Self) -> bool { other.current != self.current }

    #[inline]
    pub unsafe fn inc(this: *mut Self) -> *mut Self {
        rt::dcheck!(!(*this).current.is_null());
        // Checking no use gets mutated while iterating through them, a potential
        // very tricky cause of bug.
        (*this).current = (*(*this).current).next;
        this
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { current: ptr::null_mut() } }

    #[inline]
    pub unsafe fn with_node(node: *mut Node) -> Self { Self { current: (*node).first_use } }
}

rt::forward!(UsesConstIterator as Deref: deref(this: Self) -> *mut Node = Self::deref);
rt::forward!(UsesConstIterator as Eq<UsesConstIterator>: eq(this: Self, other: Self) -> bool = Self::eq);
rt::forward!(UsesConstIterator as Ne: ne(this: Self, other: Self) -> bool = Self::ne);
rt::forward!(UsesConstIterator as Inc_2: inc(this: *mut Self) -> *mut Self = Self::inc);

impl NodeUses {
    #[inline]
    pub unsafe fn begin(self) -> UsesConstIterator { UsesConstIterator::with_node(self.node) }
}

rt::forward!(NodeUses as Begin<UsesConstIterator>: begin(this: Self) -> UsesConstIterator = Self::begin);

impl NodeUses {
    #[inline]
    pub unsafe fn end(self) -> UsesConstIterator { UsesConstIterator::new() }
}

rt::forward!(NodeUses as End<UsesConstIterator>: end(this: Self) -> UsesConstIterator = Self::end);

impl OutOfLineInputs {
    pub unsafe fn make(zone: *mut Zone, capacity: i32) -> *mut Self {
        let size: usize = size_of::<Self>()
            .wrapping_add((capacity as usize).wrapping_mul(size_of::<*mut Node>() + size_of::<NodeUse>()));
        let raw_buffer = Zone::allocate(zone, size) as usize as isize;
        let outline =
            (raw_buffer as usize).wrapping_add((capacity as usize).wrapping_mul(size_of::<NodeUse>())) as *mut Self;
        (*outline).capacity = capacity;
        (*outline).count = 0;
        outline
    }

    pub unsafe fn extract_from(
        this: *mut Self,
        mut old_use_ptr: *mut NodeUse,
        mut old_input_ptr: *mut *mut Node,
        count: i32,
    ) {
        rt::dcheck!(count >= 0);
        // Extract the inputs from the old use and input pointers and copy them
        // to this out-of-line-storage.
        let mut new_use_ptr = (this as *mut NodeUse).sub(1);
        let mut new_input_ptr = Self::inputs(this);
        check_implies!(
            count > 0,
            BitField::<u32, 1, 31, u32>::is_valid::<{ BitField::<u32, 1, 31, u32>::MAX }>((count - 1) as u32),
            c"count > 0 implies Use::InputIndexField::is_valid(count - 1)"
        );
        for current in 0..count {
            (*new_use_ptr).bit_field =
                BitField::<u32, 1, 31, u32>::encode::<{ BitField::<u32, 1, 31, u32>::MAX }, { BIT_FIELD_SHIFT_1 }>(
                    current as u32,
                ) | <BitField<bool, 0, 1>>::encode::<{ BIT_FIELD_SHIFT_0 }>(false);
            rt::dcheck!(old_input_ptr == NodeUse::input_ptr(old_use_ptr));
            rt::dcheck!(new_input_ptr == NodeUse::input_ptr(new_use_ptr));
            let old_to = *old_input_ptr;
            if !old_to.is_null() {
                *old_input_ptr = ptr::null_mut();
                Node::remove_use(old_to, old_use_ptr);
                *new_input_ptr = old_to;
                Node::append_use(old_to, new_use_ptr);
            } else {
                *new_input_ptr = ptr::null_mut();
            }
            old_input_ptr = old_input_ptr.add(1);
            new_input_ptr = new_input_ptr.add(1);
            old_use_ptr = old_use_ptr.sub(1);
            new_use_ptr = new_use_ptr.sub(1);
        }
        (*this).count = count;
    }
}

impl Node {
    #[inline]
    pub unsafe fn new_impl(
        zone: *mut Zone,
        id: u32,
        op: *const Operator,
        input_count: i32,
        mut inputs: *const *mut Self,
        has_extensible_inputs: bool,
    ) -> *mut Self {
        // DCHECK_GE(input_count, 0);
        // Verify that none of the inputs are {nullptr}.
        for i in 0..input_count {
            if (*inputs.offset(i as isize)).is_null() {
                v8_fatal(
                    c"Node::New() Error: #%d:%s[%d] is nullptr".as_ptr(),
                    rt::va!(id as i32, Operator::mnemonic(op), i),
                );
            }
        }
        let input_ptr: *mut *mut Self;
        let use_ptr: *mut NodeUse;
        let node: *mut Self;
        let is_inline: bool;
        if input_count > Self::MAX_INLINE_CAPACITY {
            // Allocate out-of-line inputs.
            let mut capacity: i32 =
                if has_extensible_inputs { input_count.wrapping_add(Self::MAX_INLINE_CAPACITY) } else { input_count };
            let outline = OutOfLineInputs::make(zone, capacity);
            // Allocate node, with space for OutOfLineInputs pointer.
            let node_buffer = Zone::allocate(zone, size_of::<Self>() + size_of::<*mut OutOfLineInputs>());
            let p = node_buffer as *mut Self;
            Self::construct(p, id, op, Self::OUTLINE_MARKER, 0);
            node = p;
            Self::set_outline_inputs(node, outline);
            (*outline).node = node;
            (*outline).count = input_count;
            input_ptr = OutOfLineInputs::inputs(outline);
            use_ptr = outline as *mut NodeUse;
            is_inline = false;
        } else {
            // Allocate node with inline inputs. Capacity must be at least 1 so that
            // an OutOfLineInputs pointer can be stored when inputs are added later.
            let mut capacity = input_count.max(1);
            if has_extensible_inputs {
                let max = Self::MAX_INLINE_CAPACITY;
                capacity = input_count.wrapping_add(3).min(max);
            }
            let size: usize = size_of::<Self>()
                .wrapping_add((capacity as usize).wrapping_mul(size_of::<*mut Self>() + size_of::<NodeUse>()));
            let raw_buffer = Zone::allocate(zone, size) as usize as isize;
            let node_buffer = (raw_buffer as usize).wrapping_add((capacity as usize).wrapping_mul(size_of::<NodeUse>()))
                as *mut rt::c_void;
            let p = node_buffer as *mut Self;
            Self::construct(p, id, op, input_count, capacity);
            node = p;
            input_ptr = Self::inline_inputs(node);
            use_ptr = node as *mut NodeUse;
            is_inline = true;
        }
        // Initialize the input pointers and the uses.
        check_implies!(
            input_count > 0,
            BitField::<u32, 1, 31, u32>::is_valid::<{ BitField::<u32, 1, 31, u32>::MAX }>(
                input_count.wrapping_sub(1) as u32
            ),
            c"input_count > 0 implies Use::InputIndexField::is_valid(input_count - 1)"
        );
        for current in 0..input_count {
            let to = *inputs;
            inputs = inputs.add(1);
            *input_ptr.offset(current as isize) = to;
            let use_ = use_ptr.sub(1).offset((current as isize).wrapping_neg());
            (*use_).bit_field =
                BitField::<u32, 1, 31, u32>::encode::<{ BitField::<u32, 1, 31, u32>::MAX }, { BIT_FIELD_SHIFT_1 }>(
                    current as u32,
                ) | <BitField<bool, 0, 1>>::encode::<{ BIT_FIELD_SHIFT_0 }>(is_inline);
            Self::append_use(to, use_);
        }
        node
    }

    pub unsafe fn make(
        zone: *mut Zone,
        id: u32,
        op: *const Operator,
        input_count: i32,
        inputs: *const *mut Self,
        has_extensible_inputs: bool,
    ) -> *mut Self {
        Self::new_impl(zone, id, op, input_count, inputs, has_extensible_inputs)
    }

    pub unsafe fn clone(zone: *mut Zone, id: u32, node: *const Self) -> *mut Self {
        let input_count = Self::input_count(node);
        let inputs = if Self::has_inline_inputs(node) {
            Self::inline_inputs(node)
        } else {
            OutOfLineInputs::inputs(Self::outline_inputs(node))
        } as *const *mut Self;
        let clone = Self::new_impl(zone, id, Self::op(node), input_count, inputs, false);
        Self::set_type(clone, Self::type_(node));
        clone
    }

    pub unsafe fn kill(this: *mut Self) {
        rt::dcheck!(!Self::op(this).is_null());
        Self::null_all_inputs(this);
        rt::dcheck!(NodeUses::empty(&Self::uses(this)));
    }

    pub unsafe fn append_input(this: *mut Self, zone: *mut Zone, new_to: *mut Self) {
        rt::dcheck!(!zone.is_null());
        rt::dcheck!(!new_to.is_null());
        let inline_count = BitField::<u32, 24, 4, u32>::decode::<
            { BitField::<u32, 24, 4, u32>::MASK_U32 },
            { BIT_FIELD_SHIFT_24 },
        >((*this).bit_field) as i32;
        let inline_capacity = BitField::<u32, 28, 4, u32>::decode::<
            { BitField::<u32, 28, 4, u32>::MASK_U32 },
            { BIT_FIELD_SHIFT_28 },
        >((*this).bit_field) as i32;
        if inline_count < inline_capacity {
            // Append inline input.
            (*this).bit_field = BitField::<u32, 24, 4, u32>::update_u32::<
                { BitField::<u32, 24, 4, u32>::MASK_U32 },
                { BitField::<u32, 24, 4, u32>::MAX },
                { BIT_FIELD_SHIFT_24 },
            >((*this).bit_field, (inline_count + 1) as u32);
            *Self::get_input_ptr(this, inline_count) = new_to;
            let use_ = Self::get_use_ptr(this, inline_count);
            const { assert!(BitField::<u32, 28, 4, u32>::MAX <= BitField::<u32, 1, 31, u32>::MAX) };
            (*use_).bit_field =
                BitField::<u32, 1, 31, u32>::encode::<{ BitField::<u32, 1, 31, u32>::MAX }, { BIT_FIELD_SHIFT_1 }>(
                    inline_count as u32,
                ) | <BitField<bool, 0, 1>>::encode::<{ BIT_FIELD_SHIFT_0 }>(true);
            Self::append_use(new_to, use_);
        } else {
            // Append out-of-line input.
            let input_count = Self::input_count(this);
            let mut outline: *mut OutOfLineInputs;
            if inline_count != Self::OUTLINE_MARKER {
                // switch to out of line inputs.
                outline = OutOfLineInputs::make(zone, input_count.wrapping_mul(2).wrapping_add(3));
                (*outline).node = this;
                OutOfLineInputs::extract_from(
                    outline,
                    Self::get_use_ptr(this, 0),
                    Self::get_input_ptr(this, 0),
                    input_count,
                );
                (*this).bit_field = BitField::<u32, 24, 4, u32>::update_u32::<
                    { BitField::<u32, 24, 4, u32>::MASK_U32 },
                    { BitField::<u32, 24, 4, u32>::MAX },
                    { BIT_FIELD_SHIFT_24 },
                >((*this).bit_field, Self::OUTLINE_MARKER as u32);
                Self::set_outline_inputs(this, outline);
            } else {
                // use current out of line inputs.
                outline = Self::outline_inputs(this);
                if input_count >= (*outline).capacity {
                    // out of space in out-of-line inputs.
                    outline = OutOfLineInputs::make(zone, input_count.wrapping_mul(2).wrapping_add(3));
                    (*outline).node = this;
                    OutOfLineInputs::extract_from(
                        outline,
                        Self::get_use_ptr(this, 0),
                        Self::get_input_ptr(this, 0),
                        input_count,
                    );
                    Self::set_outline_inputs(this, outline);
                }
            }
            (*outline).count = (*outline).count.wrapping_add(1);
            *Self::get_input_ptr(this, input_count) = new_to;
            let use_ = Self::get_use_ptr(this, input_count);
            check!(
                BitField::<u32, 1, 31, u32>::is_valid::<{ BitField::<u32, 1, 31, u32>::MAX }>(input_count as u32),
                c"Use::InputIndexField::is_valid(input_count)"
            );
            (*use_).bit_field =
                BitField::<u32, 1, 31, u32>::encode::<{ BitField::<u32, 1, 31, u32>::MAX }, { BIT_FIELD_SHIFT_1 }>(
                    input_count as u32,
                ) | <BitField<bool, 0, 1>>::encode::<{ BIT_FIELD_SHIFT_0 }>(false);
            Self::append_use(new_to, use_);
        }
    }

    pub unsafe fn insert_input(this: *mut Self, zone: *mut Zone, index: i32, new_to: *mut Self) {
        rt::dcheck!(!zone.is_null());
        rt::dcheck!(0 <= index);
        rt::dcheck!(index < Self::input_count(this));
        Self::append_input(this, zone, Self::input_at(this, Self::input_count(this).wrapping_sub(1)));
        let mut i = Self::input_count(this).wrapping_sub(1);
        while i > index {
            Self::replace_input(this, i, Self::input_at(this, i - 1));
            i -= 1;
        }
        Self::replace_input(this, index, new_to);
    }

    pub unsafe fn insert_inputs(this: *mut Self, zone: *mut Zone, index: i32, count: i32) {
        rt::dcheck!(!zone.is_null());
        rt::dcheck!(0 <= index);
        rt::dcheck!(0 < count);
        rt::dcheck!(index < Self::input_count(this));
        for _ in 0..count {
            Self::append_input(this, zone, Self::input_at(this, Self::input_count(this).wrapping_sub(count).max(0)));
        }
        let mut i = Self::input_count(this).wrapping_sub(count).wrapping_sub(1);
        while i >= index.max(count) {
            Self::replace_input(this, i, Self::input_at(this, i.wrapping_sub(count)));
            i = i.wrapping_sub(1);
        }
        for i in 0..count {
            Self::replace_input(this, index.wrapping_add(i), ptr::null_mut());
        }
    }

    /// Returns the removed input.
    pub unsafe fn remove_input(this: *mut Self, mut index: i32) -> *mut Self {
        rt::dcheck!(0 <= index);
        rt::dcheck!(index < Self::input_count(this));
        let result = Self::input_at(this, index);
        while index < Self::input_count(this).wrapping_sub(1) {
            Self::replace_input(this, index, Self::input_at(this, index + 1));
            index += 1;
        }
        Self::trim_input_count(this, Self::input_count(this).wrapping_sub(1));
        result
    }

    pub unsafe fn clear_inputs(this: *mut Self, start: i32, mut count: i32) {
        let mut input_ptr = Self::get_input_ptr(this, start);
        let mut use_ptr = Self::get_use_ptr(this, start);
        while {
            let v = count;
            count = v.wrapping_sub(1);
            v
        } > 0
        {
            rt::dcheck!(input_ptr == NodeUse::input_ptr(use_ptr));
            let input = *input_ptr;
            *input_ptr = ptr::null_mut();
            if !input.is_null() {
                Self::remove_use(input, use_ptr);
            }
            input_ptr = input_ptr.add(1);
            use_ptr = use_ptr.sub(1);
        }
    }

    pub unsafe fn null_all_inputs(this: *mut Self) { Self::clear_inputs(this, 0, Self::input_count(this)); }

    pub unsafe fn trim_input_count(this: *mut Self, new_input_count: i32) {
        let current_count = Self::input_count(this);
        rt::dcheck!(new_input_count <= current_count);
        if new_input_count == current_count {
            // Nothing to do.
            return;
        }
        Self::clear_inputs(this, new_input_count, current_count.wrapping_sub(new_input_count));
        if Self::has_inline_inputs(this) {
            (*this).bit_field = BitField::<u32, 24, 4, u32>::update_u32::<
                { BitField::<u32, 24, 4, u32>::MASK_U32 },
                { BitField::<u32, 24, 4, u32>::MAX },
                { BIT_FIELD_SHIFT_24 },
            >((*this).bit_field, new_input_count as u32);
        } else {
            (*Self::outline_inputs(this)).count = new_input_count;
        }
    }

    /// Can trim, extend by appending new inputs, or do nothing.
    pub unsafe fn ensure_input_count(this: *mut Self, zone: *mut Zone, new_input_count: i32) {
        let mut current_count = Self::input_count(this);
        rt::dcheck!(current_count != 0);
        if current_count > new_input_count {
            Self::trim_input_count(this, new_input_count);
        } else if current_count < new_input_count {
            let dummy = Self::input_at(this, current_count.wrapping_sub(1));
            loop {
                Self::append_input(this, zone, dummy);
                current_count = current_count.wrapping_add(1);
                if current_count >= new_input_count {
                    break;
                }
            }
        }
    }

    pub unsafe fn use_count(this: *const Self) -> i32 {
        let mut use_count: i32 = 0;
        let mut use_ = (*this).first_use as *const NodeUse;
        while !use_.is_null() {
            use_count = use_count.wrapping_add(1);
            use_ = (*use_).next;
        }
        use_count
    }

    pub unsafe fn branch_use_count(this: *const Self) -> i32 {
        let mut use_count: i32 = 0;
        let mut use_ = (*this).first_use;
        while !use_.is_null() {
            if matches!(Self::opcode(NodeUse::from(use_)), IrOpcodeValue::Branch) {
                use_count = use_count.wrapping_add(1);
            }
            use_ = (*use_).next;
        }
        use_count
    }

    pub unsafe fn replace_uses(this: *mut Self, that: *mut Self) {
        rt::dcheck!((*this).first_use.is_null() || (*(*this).first_use).prev.is_null());
        rt::dcheck!((*that).first_use.is_null() || (*(*that).first_use).prev.is_null());
        // Update the pointers to {this} to point to {that}.
        let mut last_use: *mut NodeUse = ptr::null_mut();
        let mut use_ = (*this).first_use;
        while !use_.is_null() {
            *NodeUse::input_ptr(use_) = that;
            last_use = use_;
            use_ = (*use_).next;
        }
        if !last_use.is_null() {
            // Concat the use list of {this} and {that}.
            (*last_use).next = (*that).first_use;
            if !(*that).first_use.is_null() {
                (*(*that).first_use).prev = last_use;
            }
            (*that).first_use = (*this).first_use;
        }
        (*this).first_use = ptr::null_mut();
    }

    /// Returns true if {owner} is the only user of {this} node.
    pub unsafe fn owned_by(this: *const Self, owner: *const Self) -> bool {
        let mut use_ = (*this).first_use;
        while !use_.is_null() {
            if NodeUse::from(use_) as *const Self != owner {
                return false;
            }
            use_ = (*use_).next;
        }
        !(*this).first_use.is_null()
    }

    /// Returns true if {owner1} and {owner2} are the only users of {this} node.
    pub unsafe fn owned_by_with_owner2(this: *const Self, owner1: *const Self, owner2: *const Self) -> bool {
        let mut mask: u32 = 0;
        let mut use_ = (*this).first_use;
        while !use_.is_null() {
            let from = NodeUse::from(use_);
            if from as *const Self == owner1 {
                mask |= 1;
            } else if from as *const Self == owner2 {
                mask |= 2;
            } else {
                return false;
            }
            use_ = (*use_).next;
        }
        mask == 3
    }

    pub unsafe fn print_with_depth(this: *const Self, depth: i32) {
        rt::object!(os = StdoutStream::construct());
        Self::print_with_os(this, os as *mut ostream, depth);
    }
}

pub unsafe fn print_node(node: *const Node, os: *mut ostream, depth: i32, indentation: i32) {
    for _ in 0..indentation {
        print_str(os, c"  ".as_ptr());
    }
    if !node.is_null() {
        ostream::shl(print_node_ostream(os, node), Some(endl));
    } else {
        ostream::shl(print_str(os, c"(NULL)".as_ptr()), Some(endl));
        return;
    }
    if depth <= 0 {
        return;
    }
    let range = Node::inputs(node);
    let mut begin = range.begin();
    let end = range.end();
    while begin.ne(end) {
        let input = begin.deref();
        print_node(input, os, depth - 1, indentation.wrapping_add(1));
        InputsConstIterator::inc(&raw mut begin);
    }
}

impl Node {
    pub unsafe fn print_with_os(this: *const Self, os: *mut ostream, depth: i32) { print_node(this, os, depth, 0); }
}

pub unsafe fn print_node_ostream(os: *mut ostream, n: *const Node) -> *mut ostream {
    print_operator(print_str(ostream::shl_u32(os, Node::id(n)), c": ".as_ptr()), Node::op(n));
    if Node::input_count(n) > 0 {
        print_str(os, c"(".as_ptr());
        let mut i: i32 = 0;
        while i < Node::input_count(n) {
            if i != 0 {
                print_str(os, c", ".as_ptr());
            }
            if !Node::input_at(n, i).is_null() {
                ostream::shl_u32(os, Node::id(Node::input_at(n, i)));
            } else {
                print_str(os, c"null".as_ptr());
            }
            i += 1;
        }
        print_str(os, c")".as_ptr());
    }
    os
}

rt::forward!(*mut ostream as OpShl<*const Node>: op_shl(os: Self, n: *const Node) -> Self = print_node_ostream);

impl Node {
    // ============================================================================
    // == Memory layout ===========================================================
    // ============================================================================
    // Saving space for big graphs is important. We use a memory layout trick to
    // be able to map {Node} objects to {Use} objects and vice-versa in a
    // space-efficient manner.
    //
    // {Use} links are laid out in memory directly before a {Node}, followed by
    // direct pointers to input {Nodes}.
    //
    // inline case:
    // |Use #N  |Use #N-1|...|Use #1  |Use #0  |Node xxxx |I#0|I#1|...|I#N-1|I#N|
    //          ^                              ^                  ^
    //          + Use                          + Node             + Input
    //
    // Since every {Use} instance records its {input_index}, pointer arithmetic
    // can compute the {Node}.
    //
    // out-of-line case:
    //     |Node xxxx |
    //     ^       + outline ------------------+
    //     +----------------------------------------+
    //                                         |    |
    //                                         v    | node
    // |Use #N  |Use #N-1|...|Use #1  |Use #0  |OOL xxxxx |I#0|I#1|...|I#N-1|I#N|
    //          ^                                                 ^
    //          + Use                                             + Input
    //
    // Out-of-line storage of input lists is needed if appending an input to
    // a node exceeds the maximum inline capacity.

    pub unsafe fn construct(this: *mut Self, id: u32, op: *const Operator, inline_count: i32, inline_capacity: i32) {
        (*this).op = op;
        (*this).type_ = Type::new();
        (*this).mark = 0;
        (*this).bit_field =
            BitField::<u32, 0, 24, u32>::encode::<{ BitField::<u32, 0, 24, u32>::MAX }, { BIT_FIELD_SHIFT_0 }>(id)
                | BitField::<u32, 24, 4, u32>::encode::<{ BitField::<u32, 24, 4, u32>::MAX }, { BIT_FIELD_SHIFT_24 }>(
                    inline_count as u32,
                )
                | BitField::<u32, 28, 4, u32>::encode::<{ BitField::<u32, 28, 4, u32>::MAX }, { BIT_FIELD_SHIFT_28 }>(
                    inline_capacity as u32,
                );
        (*this).first_use = ptr::null_mut();
        // Check that the id didn't overflow.
        const { assert!(BitField::<u32, 0, 24, u32>::MAX < u32::MAX) };
        check!(
            BitField::<u32, 0, 24, u32>::is_valid::<{ BitField::<u32, 0, 24, u32>::MAX }>(id),
            c"IdField::is_valid(id)"
        );
        // Inputs must either be out of line or within the inline capacity.
        rt::dcheck!(inline_count == Self::OUTLINE_MARKER || inline_count <= inline_capacity);
        rt::dcheck!(inline_capacity <= Self::MAX_INLINE_CAPACITY);
    }

    pub unsafe fn append_use(this: *mut Self, use_: *mut NodeUse) {
        rt::dcheck!((*this).first_use.is_null() || (*(*this).first_use).prev.is_null());
        rt::dcheck!(this == *NodeUse::input_ptr(use_));
        (*use_).next = (*this).first_use;
        (*use_).prev = ptr::null_mut();
        if !(*this).first_use.is_null() {
            (*(*this).first_use).prev = use_;
        }
        (*this).first_use = use_;
    }

    pub unsafe fn remove_use(this: *mut Self, use_: *mut NodeUse) {
        rt::dcheck!((*this).first_use.is_null() || (*(*this).first_use).prev.is_null());
        if !(*use_).prev.is_null() {
            rt::dcheck!((*this).first_use != use_);
            (*(*use_).prev).next = (*use_).next;
        } else {
            rt::dcheck!((*this).first_use == use_);
            (*this).first_use = (*use_).next;
        }
        if !(*use_).next.is_null() {
            (*(*use_).next).prev = (*use_).prev;
        }
    }
}

impl InputEdgesIterator {
    pub unsafe fn post_inc(this: *mut Self, n: i32) -> Self {
        let result = *this;
        Self::inc(this);
        result
    }
}

impl InputsConstIterator {
    pub unsafe fn post_inc(this: *mut Self, n: i32) -> Self {
        let result = *this;
        Self::inc(this);
        result
    }
}

impl UseEdgesIterator {
    pub unsafe fn post_inc(this: *mut Self, n: i32) -> Self {
        let result = *this;
        Self::inc(this);
        result
    }
}

impl UseEdges {
    pub unsafe fn empty(this: *const Self) -> bool { (*this).begin().eq((*this).end()) }
}

impl UsesConstIterator {
    pub unsafe fn post_inc(this: *mut Self, n: i32) -> Self {
        let result = *this;
        Self::inc(this);
        result
    }
}

impl NodeUses {
    pub unsafe fn empty(this: *const Self) -> bool { (*this).begin().eq((*this).end()) }
}

pub unsafe fn _v8_internal_node_print(object: *mut rt::c_void) { Node::print(object as *const Node); }
