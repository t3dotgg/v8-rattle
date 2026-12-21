// Copyright 2013 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/node.cc, src/compiler/node.h

use crate::lib::ostream::{ostream, print_str};
use crate::src::base::bit_field::{
    BIT_FIELD_MASK_1, BIT_FIELD_SHIFT_0, BIT_FIELD_SHIFT_1, BIT_FIELD_SHIFT_24, BIT_FIELD_SHIFT_28, BitField,
};
use crate::src::base::logging::{check, check_implies, v8_fatal};
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::operator::{OpShl, Operator, print_operator};
use crate::src::compiler::turbofan_types::Type;
use crate::src::copies::lib::ostream::endl_plain;
use crate::src::utils::ostreams::StdoutStream;
use crate::src::zone::zone::Zone;
use rt::{Place as _, Ptr, Text as _};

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
    pub op: Ptr<Operator>,
    pub type_: Type,
    pub mark: u32,
    pub bit_field: u32,
    pub first_use: Ptr<NodeUse>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UseEdges {
    pub node: Ptr<Node>,
}

impl UseEdges {
    #[inline]
    pub unsafe fn new(node: Ptr<Node>) -> Self { Self { node } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeUses {
    pub node: Ptr<Node>,
}

impl NodeUses {
    #[inline]
    pub unsafe fn new(node: Ptr<Node>) -> Self { Self { node } }
}

/// Out of line storage for inputs when the number of inputs overflowed the
/// capacity of the inline-allocated space.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OutOfLineInputs {
    pub node: Ptr<Node>,
    pub count: i32,
    pub capacity: i32,
}

/// A link in the use chain for a node. Every input {i} to a node {n} has an
/// associated {Use} which is linked into the use chain of the {i} node.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeUse {
    pub next: Ptr<NodeUse>,
    pub prev: Ptr<NodeUse>,
    pub bit_field: u32,
}

impl NodeUse {
    #[inline]
    pub unsafe fn input_index(&self) -> i32 {
        BitField::<u32, 1, 31, u32>::decode::<{ BIT_FIELD_MASK_1 }, { BIT_FIELD_SHIFT_1 }>(self.bit_field) as i32
    }

    #[inline]
    pub unsafe fn is_inline_use(&self) -> bool {
        <BitField<bool, 0, 1>>::decode::<{ <BitField<bool, 0, 1>>::MASK_BOOL }>(self.bit_field)
    }

    #[inline]
    pub unsafe fn input_ptr(&self) -> Ptr<Ptr<Node>> {
        let index = self.input_index();
        let start = self.p().add(1).offset(index as isize);
        let inputs: Ptr<Ptr<Node>> = if self.is_inline_use() {
            start.cast::<Node>().inline_inputs()
        } else {
            start.cast::<OutOfLineInputs>().inputs()
        };
        inputs.offset(index as isize)
    }

    #[inline]
    pub unsafe fn from(&self) -> Ptr<Node> {
        let start = self.p().add(1).offset(self.input_index() as isize);
        if self.is_inline_use() { start.cast() } else { start.cast::<OutOfLineInputs>().node }
    }
}

impl Node {
    #[inline]
    pub unsafe fn op(&self) -> Ptr<Operator> { self.op }

    #[inline]
    // DCHECK_GE(IrOpcode::LAST, op->opcode());
    pub unsafe fn opcode(&self) -> IrOpcodeValue { IrOpcodeValue::from_raw(self.op.opcode() as u32) }

    #[inline]
    pub unsafe fn id(&self) -> u32 {
        BitField::<u32, 0, 24, u32>::decode::<{ BitField::<u32, 0, 24, u32>::MASK_U32 }, { BIT_FIELD_SHIFT_0 }>(
            self.bit_field,
        )
    }

    #[inline]
    pub unsafe fn input_count(&self) -> i32 {
        (if self.has_inline_inputs() {
            BitField::<u32, 24, 4, u32>::decode::<{ BitField::<u32, 24, 4, u32>::MASK_U32 }, { BIT_FIELD_SHIFT_24 }>(
                self.bit_field,
            )
        } else {
            self.outline_inputs().count as u32
        }) as i32
    }

    #[inline]
    // DCHECK_LE(0, index);
    // DCHECK_LT(index, InputCount());
    pub unsafe fn input_at(&self, index: i32) -> Ptr<Self> { *self.get_input_ptr_const(index) }

    #[inline]
    pub unsafe fn replace_input(&self, index: i32, new_to: Ptr<Self>) {
        rt::dcheck!(0 <= index);
        rt::dcheck!(index < self.input_count());
        let input_ptr = self.get_input_ptr(index);
        let old_to = *input_ptr;
        if old_to != new_to {
            let use_ = self.get_use_ptr(index);
            if !old_to.is_null() {
                old_to.remove_use(use_);
            }
            *input_ptr.m() = new_to;
            if !new_to.is_null() {
                new_to.append_use(use_);
            }
        }
    }

    #[inline]
    pub unsafe fn use_edges(&self) -> UseEdges { UseEdges::new(self.p()) }

    #[inline]
    pub unsafe fn uses(&self) -> NodeUses { NodeUses::new(self.p()) }

    #[inline]
    pub unsafe fn print(&self) { self.print_with_depth(1); }

    #[inline]
    pub unsafe fn inline_inputs(&self) -> Ptr<Ptr<Self>> { Ptr::new(self.inputs_location() as *mut Ptr<Self>) }

    #[inline]
    pub unsafe fn outline_inputs(&self) -> Ptr<OutOfLineInputs> {
        *Ptr::new(self.inputs_location() as *mut Ptr<OutOfLineInputs>)
    }

    #[inline]
    pub unsafe fn set_outline_inputs(&self, outline: Ptr<OutOfLineInputs>) {
        *Ptr::new(self.inputs_location() as *mut Ptr<OutOfLineInputs>).m() = outline;
    }

    #[inline]
    pub unsafe fn get_input_ptr_const(&self, input_index: i32) -> Ptr<Ptr<Self>> {
        if self.has_inline_inputs() {
            self.inline_inputs().offset(input_index as isize)
        } else {
            self.outline_inputs().inputs().offset(input_index as isize)
        }
    }

    #[inline]
    pub unsafe fn get_input_ptr(&self, input_index: i32) -> Ptr<Ptr<Self>> {
        if self.has_inline_inputs() {
            self.inline_inputs().offset(input_index as isize)
        } else {
            self.outline_inputs().inputs().offset(input_index as isize)
        }
    }

    #[inline]
    pub unsafe fn get_use_ptr(&self, input_index: i32) -> Ptr<NodeUse> {
        let ptr: Ptr<NodeUse> = if self.has_inline_inputs() { self.p().cast() } else { self.outline_inputs().cast() };
        ptr.offset((-1 - input_index) as isize)
    }

    /// Only NodeProperties should manipulate the op.
    #[inline]
    pub unsafe fn set_op(&self, op: Ptr<Operator>) { self.m().op = op; }

    /// Only NodeProperties should manipulate the type.
    #[inline]
    pub unsafe fn type_(&self) -> Type { self.type_ }

    #[inline]
    pub unsafe fn set_type(&self, type_: Type) { self.m().type_ = type_; }

    /// Only NodeMarkers should manipulate the marks on nodes.
    #[inline]
    pub unsafe fn mark(&self) -> u32 { self.mark }

    #[inline]
    pub unsafe fn set_mark(&self, mark: u32) { self.m().mark = mark; }

    #[inline]
    pub unsafe fn has_inline_inputs(&self) -> bool {
        BitField::<u32, 24, 4, u32>::decode::<{ BitField::<u32, 24, 4, u32>::MASK_U32 }, { BIT_FIELD_SHIFT_24 }>(
            self.bit_field,
        ) != Self::OUTLINE_MARKER as u32
    }

    pub const OUTLINE_MARKER: i32 = BitField::<u32, 24, 4, u32>::MAX as i32;

    pub const MAX_INLINE_CAPACITY: i32 = (BitField::<u32, 28, 4, u32>::MAX - 1) as i32;

    #[inline]
    pub unsafe fn inputs_location(&self) -> usize { (self.p().raw() as usize).wrapping_add(size_of::<Self>()) }
}

impl OutOfLineInputs {
    /// Inputs are allocated right behind the OutOfLineInputs instance.
    #[inline]
    pub unsafe fn inputs(&self) -> Ptr<Ptr<Node>> {
        Ptr::new((self.p().raw() as usize).wrapping_add(size_of::<Self>()) as *mut Ptr<Node>)
    }
}

/// Base class for node wrappers.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeWrapper {
    pub node: Ptr<Node>,
}

impl NodeWrapper {
    #[inline]
    pub unsafe fn new(node: Ptr<Node>) -> Self { Self { node } }

    #[inline]
    pub unsafe fn to_node_ptr(self) -> Ptr<Node> { self.node }

    #[inline]
    pub unsafe fn arrow(self) -> Ptr<Node> { self.node }

    #[inline]
    pub unsafe fn node(self) -> Ptr<Node> { self.node }

    #[inline]
    pub unsafe fn set_node(&self, node: Ptr<Node>) {
        rt::dcheck!(!node.is_null());
        self.m().node = node;
    }
}

rt::leads!(NodeWrapper => Node, |this| this.arrow());

// Wrapper classes for special node/edge types (effect, control, frame states).

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Effect {
    pub base: NodeWrapper,
}

rt::derives!(Effect, base: NodeWrapper);

impl Effect {
    #[inline]
    pub unsafe fn new(node: Ptr<Node>) -> Self {
        // TODO(jgruber): Remove the End special case.
        Self { base: NodeWrapper::new(node) }
    }

    /// Support the common `Node* x = effect = ...` pattern.
    #[inline]
    pub unsafe fn assign(&self, value: Ptr<Node>) -> Ptr<Node> {
        rt::dcheck!(value.op().effect_output_count() > 0);
        self.set_node(value);
        value
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Control {
    pub base: NodeWrapper,
}

rt::derives!(Control, base: NodeWrapper);

impl Control {
    #[inline]
    pub unsafe fn new(node: Ptr<Node>) -> Self {
        // TODO(jgruber): Remove the End special case.
        Self { base: NodeWrapper::new(node) }
    }

    /// Support the common `Node* x = control = ...` pattern.
    #[inline]
    pub unsafe fn assign(&self, value: Ptr<Node>) -> Ptr<Node> {
        rt::dcheck!(value.op().control_output_count() > 0);
        self.set_node(value);
        value
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InputEdges {
    pub input_root: Ptr<Ptr<Node>>,
    pub use_root: Ptr<NodeUse>,
    pub count: i32,
}

impl InputEdges {
    #[inline]
    pub unsafe fn new(input_root: Ptr<Ptr<Node>>, use_root: Ptr<NodeUse>, count: i32) -> Self {
        Self { input_root, use_root, count }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeInputs {
    pub input_root: Ptr<Ptr<Node>>,
    pub count: i32,
}

impl NodeInputs {
    #[inline]
    pub unsafe fn empty(self) -> bool { self.count == 0 }

    #[inline]
    pub unsafe fn count(self) -> i32 { self.count }

    #[inline]
    pub unsafe fn new(input_root: Ptr<Ptr<Node>>, count: i32) -> Self { Self { input_root, count } }
}

/// An encapsulation for information associated with a single use of a node as an
/// input from another node, allowing access to both the defining node and
/// the node having the input.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Edge {
    pub use_: Ptr<NodeUse>,
    pub input_ptr: Ptr<Ptr<Node>>,
}

impl Edge {
    #[inline]
    pub unsafe fn from(self) -> Ptr<Node> { self.use_.from() }

    #[inline]
    pub unsafe fn to(self) -> Ptr<Node> { *self.input_ptr }

    #[inline]
    pub unsafe fn index(self) -> i32 {
        let index = self.use_.input_index();
        rt::dcheck!(index < self.use_.from().input_count());
        index
    }

    #[inline]
    pub unsafe fn update_to(&self, new_to: Ptr<Node>) {
        let old_to = *self.input_ptr;
        if old_to != new_to {
            if !old_to.is_null() {
                old_to.remove_use(self.use_);
            }
            *self.input_ptr.m() = new_to;
            if !new_to.is_null() {
                new_to.append_use(self.use_);
            }
        }
    }

    #[inline]
    // DCHECK_NOT_NULL(use);
    // DCHECK_NOT_NULL(input_ptr);
    // DCHECK_EQ(input_ptr, use->input_ptr());
    pub unsafe fn new(use_: Ptr<NodeUse>, input_ptr: Ptr<Ptr<Node>>) -> Self { Self { use_, input_ptr } }
}

impl Node {
    #[inline]
    pub unsafe fn is_dead(&self) -> bool {
        let inputs = self.inputs();
        inputs.count() > 0 && inputs.index(0).is_null()
    }

    #[inline]
    pub unsafe fn input_edges(&self) -> InputEdges {
        let inline_count = BitField::<u32, 24, 4, u32>::decode::<
            { BitField::<u32, 24, 4, u32>::MASK_U32 },
            { BIT_FIELD_SHIFT_24 },
        >(self.bit_field) as i32;
        if inline_count != Self::OUTLINE_MARKER {
            InputEdges::new(self.inline_inputs(), self.p().cast::<NodeUse>().sub(1), inline_count)
        } else {
            InputEdges::new(
                self.outline_inputs().inputs(),
                self.outline_inputs().cast::<NodeUse>().sub(1),
                self.outline_inputs().count,
            )
        }
    }

    #[inline]
    pub unsafe fn inputs(&self) -> NodeInputs {
        let inline_count = BitField::<u32, 24, 4, u32>::decode::<
            { BitField::<u32, 24, 4, u32>::MASK_U32 },
            { BIT_FIELD_SHIFT_24 },
        >(self.bit_field) as i32;
        if inline_count != Self::OUTLINE_MARKER {
            NodeInputs::new(self.inline_inputs(), inline_count)
        } else {
            NodeInputs::new(self.outline_inputs().inputs(), self.outline_inputs().count)
        }
    }
}

/// A forward iterator to visit the edges for the input dependencies of a node.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct InputEdgesIterator {
    pub use_: Ptr<NodeUse>,
    pub input_ptr: Ptr<Ptr<Node>>,
}

impl InputEdgesIterator {
    #[inline]
    pub unsafe fn deref(self) -> Edge { Edge::new(self.use_, self.input_ptr) }

    #[inline]
    pub unsafe fn eq(self, other: Self) -> bool { self.input_ptr == other.input_ptr }

    #[inline]
    pub unsafe fn ne(self, other: Self) -> bool { !self.eq(other) }

    #[inline]
    pub unsafe fn inc(&self) -> Ptr<Self> {
        self.m().input_ptr = self.input_ptr.add(1);
        self.m().use_ = self.use_.sub(1);
        self.p()
    }

    #[inline]
    pub unsafe fn new(use_: Ptr<NodeUse>, input_ptr: Ptr<Ptr<Node>>) -> Self { Self { use_, input_ptr } }
}

impl InputEdges {
    #[inline]
    pub unsafe fn begin(&self) -> InputEdgesIterator { InputEdgesIterator::new(self.use_root, self.input_root) }

    #[inline]
    pub unsafe fn end(&self) -> InputEdgesIterator {
        InputEdgesIterator::new(
            self.use_root.offset((self.count as isize).wrapping_neg()),
            self.input_root.offset(self.count as isize),
        )
    }
}

/// A forward iterator to visit the inputs of a node.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct InputsConstIterator {
    pub input_ptr: Ptr<Ptr<Node>>,
}

impl InputsConstIterator {
    #[inline]
    pub unsafe fn deref(self) -> Ptr<Node> { *self.input_ptr }

    #[inline]
    pub unsafe fn eq(self, other: Self) -> bool { self.input_ptr == other.input_ptr }

    #[inline]
    pub unsafe fn ne(self, other: Self) -> bool { !self.eq(other) }

    #[inline]
    pub unsafe fn inc(&self) -> Ptr<Self> {
        self.m().input_ptr = self.input_ptr.add(1);
        self.p()
    }

    #[inline]
    pub unsafe fn new(input_ptr: Ptr<Ptr<Node>>) -> Self { Self { input_ptr } }
}

impl NodeInputs {
    #[inline]
    pub unsafe fn begin(self) -> InputsConstIterator { InputsConstIterator::new(self.input_root) }

    #[inline]
    pub unsafe fn end(self) -> InputsConstIterator {
        InputsConstIterator::new(self.input_root.offset(self.count as isize))
    }

    #[inline]
    pub unsafe fn index(self, index: i32) -> Ptr<Node> { *self.input_root.offset(index as isize) }
}

/// A forward iterator to visit the uses edges of a node.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UseEdgesIterator {
    pub current: Ptr<NodeUse>,
    pub next: Ptr<NodeUse>,
}

impl UseEdgesIterator {
    #[inline]
    pub unsafe fn deref(self) -> Edge { Edge::new(self.current, self.current.input_ptr()) }

    #[inline]
    pub unsafe fn eq(self, other: Self) -> bool { self.current == other.current }

    #[inline]
    pub unsafe fn ne(self, other: Self) -> bool { !self.eq(other) }

    #[inline]
    pub unsafe fn inc(&self) -> Ptr<Self> {
        rt::dcheck!(!self.current.is_null());
        self.m().current = self.next;
        self.m().next = if !self.current.is_null() { self.current.next } else { Ptr::null() };
        self.p()
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { current: Ptr::null(), next: Ptr::null() } }

    #[inline]
    pub unsafe fn with_node(node: Ptr<Node>) -> Self {
        let mut this = Self { current: node.first_use, next: Ptr::null() };
        this.next = if !this.current.is_null() { this.current.next } else { Ptr::null() };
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
    pub current: Ptr<NodeUse>,
}

impl UsesConstIterator {
    #[inline]
    pub unsafe fn deref(self) -> Ptr<Node> { self.current.from() }

    #[inline]
    pub unsafe fn eq(self, other: Self) -> bool { other.current == self.current }

    #[inline]
    pub unsafe fn ne(self, other: Self) -> bool { other.current != self.current }

    #[inline]
    pub unsafe fn inc(&self) -> Ptr<Self> {
        rt::dcheck!(!self.current.is_null());
        // Checking no use gets mutated while iterating through them, a potential
        // very tricky cause of bug.
        self.m().current = self.current.next;
        self.p()
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { current: Ptr::null() } }

    #[inline]
    pub unsafe fn with_node(node: Ptr<Node>) -> Self { Self { current: node.first_use } }
}

impl NodeUses {
    #[inline]
    pub unsafe fn begin(self) -> UsesConstIterator { UsesConstIterator::with_node(self.node) }

    #[inline]
    pub unsafe fn end(self) -> UsesConstIterator { UsesConstIterator::new() }
}

impl OutOfLineInputs {
    pub unsafe fn make(zone: Ptr<Zone>, capacity: i32) -> Ptr<Self> {
        let size: usize = size_of::<Self>()
            .wrapping_add((capacity as usize).wrapping_mul(size_of::<Ptr<Node>>() + size_of::<NodeUse>()));
        let raw_buffer = zone.allocate(size).raw() as usize as isize;
        let outline = Ptr::new(
            (raw_buffer as usize).wrapping_add((capacity as usize).wrapping_mul(size_of::<NodeUse>())) as *mut Self,
        );
        outline.m().capacity = capacity;
        outline.m().count = 0;
        outline
    }

    pub unsafe fn extract_from(&self, mut old_use_ptr: Ptr<NodeUse>, mut old_input_ptr: Ptr<Ptr<Node>>, count: i32) {
        rt::dcheck!(count >= 0);
        // Extract the inputs from the old use and input pointers and copy them
        // to this out-of-line-storage.
        let mut new_use_ptr = self.p().cast::<NodeUse>().sub(1);
        let mut new_input_ptr = self.inputs();
        check_implies!(
            count > 0,
            BitField::<u32, 1, 31, u32>::is_valid::<{ BitField::<u32, 1, 31, u32>::MAX }>((count - 1) as u32),
            c"count > 0 implies Use::InputIndexField::is_valid(count - 1)"
        );
        for current in 0..count {
            new_use_ptr.m().bit_field =
                BitField::<u32, 1, 31, u32>::encode::<{ BitField::<u32, 1, 31, u32>::MAX }, { BIT_FIELD_SHIFT_1 }>(
                    current as u32,
                ) | <BitField<bool, 0, 1>>::encode::<{ BIT_FIELD_SHIFT_0 }>(false);
            rt::dcheck!(old_input_ptr == old_use_ptr.input_ptr());
            rt::dcheck!(new_input_ptr == new_use_ptr.input_ptr());
            let old_to = *old_input_ptr;
            if !old_to.is_null() {
                *old_input_ptr.m() = Ptr::null();
                old_to.remove_use(old_use_ptr);
                *new_input_ptr.m() = old_to;
                old_to.append_use(new_use_ptr);
            } else {
                *new_input_ptr.m() = Ptr::null();
            }
            old_input_ptr = old_input_ptr.add(1);
            new_input_ptr = new_input_ptr.add(1);
            old_use_ptr = old_use_ptr.sub(1);
            new_use_ptr = new_use_ptr.sub(1);
        }
        self.m().count = count;
    }
}

impl Node {
    #[inline]
    pub unsafe fn new_impl(
        zone: Ptr<Zone>,
        id: u32,
        op: Ptr<Operator>,
        input_count: i32,
        mut inputs: Ptr<Ptr<Self>>,
        has_extensible_inputs: bool,
    ) -> Ptr<Self> {
        // DCHECK_GE(input_count, 0);
        // Verify that none of the inputs are {nullptr}.
        for i in 0..input_count {
            if (*inputs.offset(i as isize)).is_null() {
                v8_fatal(c"Node::New() Error: #%d:%s[%d] is nullptr".p(), rt::va!(id as i32, op.mnemonic(), i));
            }
        }
        let input_ptr: Ptr<Ptr<Self>>;
        let use_ptr: Ptr<NodeUse>;
        let node: Ptr<Self>;
        let is_inline: bool;
        if input_count > Self::MAX_INLINE_CAPACITY {
            // Allocate out-of-line inputs.
            let mut capacity: i32 =
                if has_extensible_inputs { input_count.wrapping_add(Self::MAX_INLINE_CAPACITY) } else { input_count };
            let outline = OutOfLineInputs::make(zone, capacity);
            // Allocate node, with space for OutOfLineInputs pointer.
            let node_buffer = zone.allocate(size_of::<Self>() + size_of::<Ptr<OutOfLineInputs>>());
            let p = node_buffer.cast::<Self>();
            p.construct(id, op, Self::OUTLINE_MARKER, 0);
            node = p;
            node.set_outline_inputs(outline);
            outline.m().node = node;
            outline.m().count = input_count;
            input_ptr = outline.inputs();
            use_ptr = outline.cast();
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
                .wrapping_add((capacity as usize).wrapping_mul(size_of::<Ptr<Self>>() + size_of::<NodeUse>()));
            let raw_buffer = zone.allocate(size).raw() as usize as isize;
            let node_buffer =
                Ptr::new((raw_buffer as usize).wrapping_add((capacity as usize).wrapping_mul(size_of::<NodeUse>()))
                    as *mut rt::c_void);
            let p = node_buffer.cast::<Self>();
            p.construct(id, op, input_count, capacity);
            node = p;
            input_ptr = node.inline_inputs();
            use_ptr = node.cast();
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
            *input_ptr.offset(current as isize).m() = to;
            let use_ = use_ptr.sub(1).offset((current as isize).wrapping_neg());
            use_.m().bit_field =
                BitField::<u32, 1, 31, u32>::encode::<{ BitField::<u32, 1, 31, u32>::MAX }, { BIT_FIELD_SHIFT_1 }>(
                    current as u32,
                ) | <BitField<bool, 0, 1>>::encode::<{ BIT_FIELD_SHIFT_0 }>(is_inline);
            to.append_use(use_);
        }
        node
    }

    pub unsafe fn make(
        zone: Ptr<Zone>,
        id: u32,
        op: Ptr<Operator>,
        input_count: i32,
        inputs: Ptr<Ptr<Self>>,
        has_extensible_inputs: bool,
    ) -> Ptr<Self> {
        Self::new_impl(zone, id, op, input_count, inputs, has_extensible_inputs)
    }

    pub unsafe fn clone(zone: Ptr<Zone>, id: u32, node: Ptr<Self>) -> Ptr<Self> {
        let input_count = node.input_count();
        let inputs: Ptr<Ptr<Self>> =
            if node.has_inline_inputs() { node.inline_inputs() } else { node.outline_inputs().inputs() };
        let clone = Self::new_impl(zone, id, node.op(), input_count, inputs, false);
        clone.set_type(node.type_());
        clone
    }

    pub unsafe fn kill(&self) {
        rt::dcheck!(!self.op().is_null());
        self.null_all_inputs();
        rt::dcheck!(self.uses().empty());
    }

    pub unsafe fn append_input(&self, zone: Ptr<Zone>, new_to: Ptr<Self>) {
        rt::dcheck!(!zone.is_null());
        rt::dcheck!(!new_to.is_null());
        let inline_count = BitField::<u32, 24, 4, u32>::decode::<
            { BitField::<u32, 24, 4, u32>::MASK_U32 },
            { BIT_FIELD_SHIFT_24 },
        >(self.bit_field) as i32;
        let inline_capacity = BitField::<u32, 28, 4, u32>::decode::<
            { BitField::<u32, 28, 4, u32>::MASK_U32 },
            { BIT_FIELD_SHIFT_28 },
        >(self.bit_field) as i32;
        if inline_count < inline_capacity {
            // Append inline input.
            self.m().bit_field = BitField::<u32, 24, 4, u32>::update::<
                { BitField::<u32, 24, 4, u32>::MASK_U32 },
                { BitField::<u32, 24, 4, u32>::MAX },
                { BIT_FIELD_SHIFT_24 },
            >(self.bit_field, (inline_count + 1) as u32);
            *self.get_input_ptr(inline_count).m() = new_to;
            let use_ = self.get_use_ptr(inline_count);
            const { assert!(BitField::<u32, 28, 4, u32>::MAX <= BitField::<u32, 1, 31, u32>::MAX) };
            use_.m().bit_field =
                BitField::<u32, 1, 31, u32>::encode::<{ BitField::<u32, 1, 31, u32>::MAX }, { BIT_FIELD_SHIFT_1 }>(
                    inline_count as u32,
                ) | <BitField<bool, 0, 1>>::encode::<{ BIT_FIELD_SHIFT_0 }>(true);
            new_to.append_use(use_);
        } else {
            // Append out-of-line input.
            let input_count = self.input_count();
            let mut outline: Ptr<OutOfLineInputs>;
            if inline_count != Self::OUTLINE_MARKER {
                // switch to out of line inputs.
                outline = OutOfLineInputs::make(zone, input_count.wrapping_mul(2).wrapping_add(3));
                outline.m().node = self.p();
                outline.extract_from(self.get_use_ptr(0), self.get_input_ptr(0), input_count);
                self.m().bit_field = BitField::<u32, 24, 4, u32>::update::<
                    { BitField::<u32, 24, 4, u32>::MASK_U32 },
                    { BitField::<u32, 24, 4, u32>::MAX },
                    { BIT_FIELD_SHIFT_24 },
                >(self.bit_field, Self::OUTLINE_MARKER as u32);
                self.set_outline_inputs(outline);
            } else {
                // use current out of line inputs.
                outline = self.outline_inputs();
                if input_count >= outline.capacity {
                    // out of space in out-of-line inputs.
                    outline = OutOfLineInputs::make(zone, input_count.wrapping_mul(2).wrapping_add(3));
                    outline.m().node = self.p();
                    outline.extract_from(self.get_use_ptr(0), self.get_input_ptr(0), input_count);
                    self.set_outline_inputs(outline);
                }
            }
            outline.m().count = outline.count.wrapping_add(1);
            *self.get_input_ptr(input_count).m() = new_to;
            let use_ = self.get_use_ptr(input_count);
            check!(
                BitField::<u32, 1, 31, u32>::is_valid::<{ BitField::<u32, 1, 31, u32>::MAX }>(input_count as u32),
                c"Use::InputIndexField::is_valid(input_count)"
            );
            use_.m().bit_field =
                BitField::<u32, 1, 31, u32>::encode::<{ BitField::<u32, 1, 31, u32>::MAX }, { BIT_FIELD_SHIFT_1 }>(
                    input_count as u32,
                ) | <BitField<bool, 0, 1>>::encode::<{ BIT_FIELD_SHIFT_0 }>(false);
            new_to.append_use(use_);
        }
    }

    pub unsafe fn insert_input(&self, zone: Ptr<Zone>, index: i32, new_to: Ptr<Self>) {
        rt::dcheck!(!zone.is_null());
        rt::dcheck!(0 <= index);
        rt::dcheck!(index < self.input_count());
        self.append_input(zone, self.input_at(self.input_count().wrapping_sub(1)));
        let mut i = self.input_count().wrapping_sub(1);
        while i > index {
            self.replace_input(i, self.input_at(i - 1));
            i -= 1;
        }
        self.replace_input(index, new_to);
    }

    pub unsafe fn insert_inputs(&self, zone: Ptr<Zone>, index: i32, count: i32) {
        rt::dcheck!(!zone.is_null());
        rt::dcheck!(0 <= index);
        rt::dcheck!(0 < count);
        rt::dcheck!(index < self.input_count());
        for _ in 0..count {
            self.append_input(zone, self.input_at(self.input_count().wrapping_sub(count).max(0)));
        }
        let mut i = self.input_count().wrapping_sub(count).wrapping_sub(1);
        while i >= index.max(count) {
            self.replace_input(i, self.input_at(i.wrapping_sub(count)));
            i = i.wrapping_sub(1);
        }
        for i in 0..count {
            self.replace_input(index.wrapping_add(i), Ptr::null());
        }
    }

    /// Returns the removed input.
    pub unsafe fn remove_input(&self, mut index: i32) -> Ptr<Self> {
        rt::dcheck!(0 <= index);
        rt::dcheck!(index < self.input_count());
        let result = self.input_at(index);
        while index < self.input_count().wrapping_sub(1) {
            self.replace_input(index, self.input_at(index + 1));
            index += 1;
        }
        self.trim_input_count(self.input_count().wrapping_sub(1));
        result
    }

    pub unsafe fn clear_inputs(&self, start: i32, mut count: i32) {
        let mut input_ptr = self.get_input_ptr(start);
        let mut use_ptr = self.get_use_ptr(start);
        while {
            let v = count;
            count = v.wrapping_sub(1);
            v
        } > 0
        {
            rt::dcheck!(input_ptr == use_ptr.input_ptr());
            let input = *input_ptr;
            *input_ptr.m() = Ptr::null();
            if !input.is_null() {
                input.remove_use(use_ptr);
            }
            input_ptr = input_ptr.add(1);
            use_ptr = use_ptr.sub(1);
        }
    }

    pub unsafe fn null_all_inputs(&self) { self.clear_inputs(0, self.input_count()); }

    pub unsafe fn trim_input_count(&self, new_input_count: i32) {
        let current_count = self.input_count();
        rt::dcheck!(new_input_count <= current_count);
        if new_input_count == current_count {
            // Nothing to do.
            return;
        }
        self.clear_inputs(new_input_count, current_count.wrapping_sub(new_input_count));
        if self.has_inline_inputs() {
            self.m().bit_field = BitField::<u32, 24, 4, u32>::update::<
                { BitField::<u32, 24, 4, u32>::MASK_U32 },
                { BitField::<u32, 24, 4, u32>::MAX },
                { BIT_FIELD_SHIFT_24 },
            >(self.bit_field, new_input_count as u32);
        } else {
            self.outline_inputs().m().count = new_input_count;
        }
    }

    /// Can trim, extend by appending new inputs, or do nothing.
    pub unsafe fn ensure_input_count(&self, zone: Ptr<Zone>, new_input_count: i32) {
        let mut current_count = self.input_count();
        rt::dcheck!(current_count != 0);
        if current_count > new_input_count {
            self.trim_input_count(new_input_count);
        } else if current_count < new_input_count {
            let dummy = self.input_at(current_count.wrapping_sub(1));
            loop {
                self.append_input(zone, dummy);
                current_count = current_count.wrapping_add(1);
                if current_count >= new_input_count {
                    break;
                }
            }
        }
    }

    pub unsafe fn use_count(&self) -> i32 {
        let mut use_count: i32 = 0;
        let mut use_ = self.first_use;
        while !use_.is_null() {
            use_count = use_count.wrapping_add(1);
            use_ = use_.next;
        }
        use_count
    }

    pub unsafe fn branch_use_count(&self) -> i32 {
        let mut use_count: i32 = 0;
        let mut use_ = self.first_use;
        while !use_.is_null() {
            if matches!(use_.from().opcode(), IrOpcodeValue::Branch) {
                use_count = use_count.wrapping_add(1);
            }
            use_ = use_.next;
        }
        use_count
    }

    pub unsafe fn replace_uses(&self, that: Ptr<Self>) {
        rt::dcheck!(self.first_use.is_null() || self.first_use.prev.is_null());
        rt::dcheck!(that.first_use.is_null() || that.first_use.prev.is_null());
        // Update the pointers to {this} to point to {that}.
        let mut last_use: Ptr<NodeUse> = Ptr::null();
        let mut use_ = self.first_use;
        while !use_.is_null() {
            *use_.input_ptr().m() = that;
            last_use = use_;
            use_ = use_.next;
        }
        if !last_use.is_null() {
            // Concat the use list of {this} and {that}.
            last_use.m().next = that.first_use;
            if !that.first_use.is_null() {
                that.first_use.m().prev = last_use;
            }
            that.m().first_use = self.first_use;
        }
        self.m().first_use = Ptr::null();
    }

    /// Returns true if {owner} is the only user of {this} node.
    pub unsafe fn owned_by(&self, owner: Ptr<Self>) -> bool {
        let mut use_ = self.first_use;
        while !use_.is_null() {
            if use_.from() != owner {
                return false;
            }
            use_ = use_.next;
        }
        !self.first_use.is_null()
    }

    /// Returns true if {owner1} and {owner2} are the only users of {this} node.
    pub unsafe fn owned_by_with_owner2(&self, owner1: Ptr<Self>, owner2: Ptr<Self>) -> bool {
        let mut mask: u32 = 0;
        let mut use_ = self.first_use;
        while !use_.is_null() {
            let from = use_.from();
            if from == owner1 {
                mask |= 1;
            } else if from == owner2 {
                mask |= 2;
            } else {
                return false;
            }
            use_ = use_.next;
        }
        mask == 3
    }

    pub unsafe fn print_with_depth(&self, depth: i32) {
        rt::object!(os = StdoutStream::construct());
        self.print_with_os(os.cast(), depth);
    }
}

pub unsafe fn print_node(node: Ptr<Node>, os: Ptr<ostream>, depth: i32, indentation: i32) {
    for _ in 0..indentation {
        print_str(os, c"  ".p());
    }
    if !node.is_null() {
        print_node_ostream(os, node).shl(Some(endl_plain));
    } else {
        print_str(os, c"(NULL)".p()).shl(Some(endl_plain));
        return;
    }
    if depth <= 0 {
        return;
    }
    let range = node.inputs();
    let begin = range.begin();
    let end = range.end();
    while begin.ne(end) {
        let input = begin.deref();
        print_node(input, os, depth - 1, indentation.wrapping_add(1));
        begin.inc();
    }
}

impl Node {
    pub unsafe fn print_with_os(&self, os: Ptr<ostream>, depth: i32) { print_node(self.p(), os, depth, 0); }
}

pub unsafe fn print_node_ostream(os: Ptr<ostream>, n: Ptr<Node>) -> Ptr<ostream> {
    print_operator(print_str(os.shl_u32(n.id()), c": ".p()), n.op());
    if n.input_count() > 0 {
        print_str(os, c"(".p());
        let mut i: i32 = 0;
        while i < n.input_count() {
            if i != 0 {
                print_str(os, c", ".p());
            }
            if !n.input_at(i).is_null() {
                os.shl_u32(n.input_at(i).id());
            } else {
                print_str(os, c"null".p());
            }
            i += 1;
        }
        print_str(os, c")".p());
    }
    os
}

rt::forward!(Ptr<ostream> as OpShl<Ptr<Node>>: op_shl(os: Self, n: Ptr<Node>) -> Self = print_node_ostream);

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

    pub unsafe fn construct(&self, id: u32, op: Ptr<Operator>, inline_count: i32, inline_capacity: i32) {
        self.m().op = op;
        self.m().type_ = Type::new();
        self.m().mark = 0;
        self.m().bit_field =
            BitField::<u32, 0, 24, u32>::encode::<{ BitField::<u32, 0, 24, u32>::MAX }, { BIT_FIELD_SHIFT_0 }>(id)
                | BitField::<u32, 24, 4, u32>::encode::<{ BitField::<u32, 24, 4, u32>::MAX }, { BIT_FIELD_SHIFT_24 }>(
                    inline_count as u32,
                )
                | BitField::<u32, 28, 4, u32>::encode::<{ BitField::<u32, 28, 4, u32>::MAX }, { BIT_FIELD_SHIFT_28 }>(
                    inline_capacity as u32,
                );
        self.m().first_use = Ptr::null();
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

    pub unsafe fn append_use(&self, use_: Ptr<NodeUse>) {
        rt::dcheck!(self.first_use.is_null() || self.first_use.prev.is_null());
        rt::dcheck!(self.p() == *use_.input_ptr());
        use_.m().next = self.first_use;
        use_.m().prev = Ptr::null();
        if !self.first_use.is_null() {
            self.first_use.m().prev = use_;
        }
        self.m().first_use = use_;
    }

    pub unsafe fn remove_use(&self, use_: Ptr<NodeUse>) {
        rt::dcheck!(self.first_use.is_null() || self.first_use.prev.is_null());
        if !use_.prev.is_null() {
            rt::dcheck!(self.first_use != use_);
            use_.prev.m().next = use_.next;
        } else {
            rt::dcheck!(self.first_use == use_);
            self.m().first_use = use_.next;
        }
        if !use_.next.is_null() {
            use_.next.m().prev = use_.prev;
        }
    }
}

impl InputEdgesIterator {
    pub unsafe fn post_inc(&self, n: i32) -> Self {
        let result = *self;
        self.inc();
        result
    }
}

impl InputsConstIterator {
    pub unsafe fn post_inc(&self, n: i32) -> Self {
        let result = *self;
        self.inc();
        result
    }
}

impl UseEdgesIterator {
    pub unsafe fn post_inc(&self, n: i32) -> Self {
        let result = *self;
        self.inc();
        result
    }
}

impl UseEdges {
    pub unsafe fn empty(&self) -> bool { self.begin().eq(self.end()) }
}

impl UsesConstIterator {
    pub unsafe fn post_inc(&self, n: i32) -> Self {
        let result = *self;
        self.inc();
        result
    }
}

impl NodeUses {
    pub unsafe fn empty(&self) -> bool { self.begin().eq(self.end()) }
}

pub unsafe fn _v8_internal_node_print(object: Ptr<rt::c_void>) { object.cast::<Node>().print(); }
