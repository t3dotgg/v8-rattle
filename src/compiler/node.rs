// Copyright 2013 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/node.cc, src/compiler/node.h

use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::lib::__ostream::basic_ostream::endl_i8_char_traits_i8;
use crate::src::base::bit_field::{
    BitField_bool_0_1, BitField_u32_0_24, BitField_u32_1_31, BitField_u32_24_4, BitField_u32_28_4, base_kMask_e2ccc,
    base_kShift_185f4, base_kShift_41d33, base_kShift_c1c55, base_kShift_caed2,
};
use crate::src::base::logging::V8_Fatal;
use crate::src::compiler::opcodes::{IrOpcode, IrOpcode_Value};
use crate::src::compiler::operator::Operator;
use crate::src::compiler::turbofan_types::Type;
use crate::src::utils::ostreams::StdoutStream;
use crate::src::zone::zone::Zone;

impl Node_OutOfLineInputs {
    pub unsafe fn New(zone: *mut Zone, capacity: i32) -> *mut Self {
        let size: usize = size_of::<Self>()
            .wrapping_add((capacity as usize).wrapping_mul(size_of::<*mut Node>() + size_of::<Node_Use>()));
        let raw_buffer = Zone::Allocate(zone, size) as usize as isize;
        let outline =
            (raw_buffer as usize).wrapping_add((capacity as usize).wrapping_mul(size_of::<Node_Use>())) as *mut Self;
        (*outline).capacity_ = capacity;
        (*outline).count_ = 0;
        outline
    }

    pub unsafe fn ExtractFrom(
        this: *mut Self,
        mut old_use_ptr: *mut Node_Use,
        mut old_input_ptr: *mut *mut Node,
        count: i32,
    ) {
        // Extract the inputs from the old use and input pointers and copy them
        // to this out-of-line-storage.
        let mut new_use_ptr = (this as *mut Node_Use).sub(1);
        let mut new_input_ptr = Self::inputs(this);
        rt::check!(
            count <= 0
                || BitField_u32_1_31::base_is_valid_u32_68029::<{ BitField_u32_1_31::base_kMax_e798b }>(
                    count.wrapping_sub(1) as u32
                ),
            V8_Fatal,
            c"count > 0 implies Use::InputIndexField::is_valid(count - 1)"
        );
        for current in 0..count {
            (*new_use_ptr).bit_field_ = BitField_u32_1_31::base_encode_u32_83011::<
                { BitField_u32_1_31::base_kMax_e798b },
                { base_kShift_41d33 },
            >(current as u32)
                | BitField_bool_0_1::base_encode_bool_2f93b::<{ base_kShift_185f4 }>(false);
            let old_to = *old_input_ptr;
            if !old_to.is_null() {
                *old_input_ptr = std::ptr::null_mut::<Node>();
                Node::RemoveUse(old_to, old_use_ptr);
                *new_input_ptr = old_to;
                Node::AppendUse(old_to, new_use_ptr);
            } else {
                *new_input_ptr = std::ptr::null_mut::<Node>();
            }
            old_input_ptr = old_input_ptr.add(1);
            new_input_ptr = new_input_ptr.add(1);
            old_use_ptr = old_use_ptr.sub(1);
            new_use_ptr = new_use_ptr.sub(1);
        }
        (*this).count_ = count;
    }
}

impl Node {
    #[inline]
    pub unsafe fn NewImpl_Node_ptr(
        zone: *mut Zone,
        id: u32,
        op: *const Operator,
        input_count: i32,
        mut inputs: *const *mut Self,
        has_extensible_inputs: bool,
    ) -> *mut Self {
        // Verify that none of the inputs are {nullptr}.
        for i in 0..input_count {
            if (*inputs.offset(i as isize)).is_null() {
                V8_Fatal(
                    c"Node::New() Error: #%d:%s[%d] is nullptr".as_ptr(),
                    rt::va!(id as i32, Operator::mnemonic(op), i),
                );
            }
        }
        let input_ptr: *mut *mut Self;
        let use_ptr: *mut Node_Use;
        let node: *mut Self;
        let is_inline: bool;
        if input_count > Self::kMaxInlineCapacity {
            // Allocate out-of-line inputs.
            let mut capacity: i32 =
                if has_extensible_inputs { input_count.wrapping_add(Self::kMaxInlineCapacity) } else { input_count };
            let outline = Node_OutOfLineInputs::New(zone, capacity);
            // Allocate node, with space for OutOfLineInputs pointer.
            let node_buffer = Zone::Allocate(zone, size_of::<Self>() + size_of::<*mut Node_OutOfLineInputs>());
            let p_1 = node_buffer as *mut Self;
            Self::ctor(p_1, id, op, Self::kOutlineMarker, 0);
            node = p_1;
            Self::set_outline_inputs(node, outline);
            (*outline).node_ = node;
            (*outline).count_ = input_count;
            input_ptr = Node_OutOfLineInputs::inputs(outline);
            use_ptr = outline as *mut Node_Use;
            is_inline = false;
        } else {
            // Allocate node with inline inputs. Capacity must be at least 1 so that
            // an OutOfLineInputs pointer can be stored when inputs are added later.
            let mut capacity = input_count.max(1);
            if has_extensible_inputs {
                let max = Self::kMaxInlineCapacity;
                capacity = input_count.wrapping_add(3).min(max);
            }
            let size: usize = size_of::<Self>()
                .wrapping_add((capacity as usize).wrapping_mul(size_of::<*mut Self>() + size_of::<Node_Use>()));
            let raw_buffer = Zone::Allocate(zone, size) as usize as isize;
            let node_buffer = (raw_buffer as usize)
                .wrapping_add((capacity as usize).wrapping_mul(size_of::<Node_Use>()))
                as *mut rt::c_void;
            let p_2 = node_buffer as *mut Self;
            Self::ctor(p_2, id, op, input_count, capacity);
            node = p_2;
            input_ptr = Self::inline_inputs(node);
            use_ptr = node as *mut Node_Use;
            is_inline = true;
        }
        // Initialize the input pointers and the uses.
        rt::check!(
            input_count <= 0
                || BitField_u32_1_31::base_is_valid_u32_68029::<{ BitField_u32_1_31::base_kMax_e798b }>(
                    input_count.wrapping_sub(1) as u32
                ),
            V8_Fatal,
            c"input_count > 0 implies Use::InputIndexField::is_valid(input_count - 1)"
        );
        for current in 0..input_count {
            let to = *inputs;
            inputs = inputs.add(1);
            *input_ptr.offset(current as isize) = to;
            let use_ = use_ptr.sub(1).offset((current as isize).wrapping_neg());
            (*use_).bit_field_ = BitField_u32_1_31::base_encode_u32_83011::<
                { BitField_u32_1_31::base_kMax_e798b },
                { base_kShift_41d33 },
            >(current as u32)
                | BitField_bool_0_1::base_encode_bool_2f93b::<{ base_kShift_185f4 }>(is_inline);
            Self::AppendUse(to, use_);
        }
        node
    }

    pub unsafe fn New(
        zone: *mut Zone,
        id: u32,
        op: *const Operator,
        input_count: i32,
        inputs: *const *mut Self,
        has_extensible_inputs: bool,
    ) -> *mut Self {
        Self::NewImpl_Node_ptr(zone, id, op, input_count, inputs, has_extensible_inputs)
    }

    pub unsafe fn Clone_(zone: *mut Zone, id: u32, node: *const Self) -> *mut Self {
        let input_count = Self::InputCount(node);
        let inputs = if Self::has_inline_inputs(node) {
            Self::inline_inputs(node)
        } else {
            Node_OutOfLineInputs::inputs(Self::outline_inputs(node))
        } as *const *mut Self;
        let clone = Self::NewImpl_Node_ptr(zone, id, Self::op(node), input_count, inputs, false);
        Self::set_type(clone, Self::type_(node));
        clone
    }

    pub unsafe fn Kill(this: *mut Self) { Self::NullAllInputs(this); }

    pub unsafe fn AppendInput(this: *mut Self, zone: *mut Zone, new_to: *mut Self) {
        let inline_count = BitField_u32_24_4::base_decode_u32_f0a0f::<
            { BitField_u32_24_4::base_kMask_6f0fe },
            { base_kShift_caed2 },
        >((*this).bit_field_) as i32;
        let inline_capacity = BitField_u32_28_4::base_decode_u32_f0a0f::<
            { BitField_u32_28_4::base_kMask_904db },
            { base_kShift_c1c55 },
        >((*this).bit_field_) as i32;
        if inline_count < inline_capacity {
            // Append inline input.
            (*this).bit_field_ = BitField_u32_24_4::update_u32_u32::<
                { BitField_u32_24_4::base_kMask_6f0fe },
                { BitField_u32_24_4::base_kMax_68d52 },
                { base_kShift_caed2 },
            >((*this).bit_field_, inline_count.wrapping_add(1) as u32);
            *Self::GetInputPtr(this, inline_count) = new_to;
            let use_ = Self::GetUsePtr(this, inline_count);
            const { assert!(BitField_u32_28_4::base_kMax_1fbde <= BitField_u32_1_31::base_kMax_e798b) };
            (*use_).bit_field_ = BitField_u32_1_31::base_encode_u32_83011::<
                { BitField_u32_1_31::base_kMax_e798b },
                { base_kShift_41d33 },
            >(inline_count as u32)
                | BitField_bool_0_1::base_encode_bool_2f93b::<{ base_kShift_185f4 }>(true);
            Self::AppendUse(new_to, use_);
        } else {
            // Append out-of-line input.
            let input_count = Self::InputCount(this);
            let mut outline: *mut Node_OutOfLineInputs;
            if inline_count != Self::kOutlineMarker {
                // switch to out of line inputs.
                outline = Node_OutOfLineInputs::New(zone, input_count.wrapping_mul(2).wrapping_add(3));
                (*outline).node_ = this;
                Node_OutOfLineInputs::ExtractFrom(
                    outline,
                    Self::GetUsePtr(this, 0),
                    Self::GetInputPtr(this, 0),
                    input_count,
                );
                (*this).bit_field_ = BitField_u32_24_4::update_u32_u32::<
                    { BitField_u32_24_4::base_kMask_6f0fe },
                    { BitField_u32_24_4::base_kMax_68d52 },
                    { base_kShift_caed2 },
                >((*this).bit_field_, Self::kOutlineMarker as u32);
                Self::set_outline_inputs(this, outline);
            } else {
                // use current out of line inputs.
                outline = Self::outline_inputs(this);
                if input_count >= (*outline).capacity_ {
                    // out of space in out-of-line inputs.
                    outline = Node_OutOfLineInputs::New(zone, input_count.wrapping_mul(2).wrapping_add(3));
                    (*outline).node_ = this;
                    Node_OutOfLineInputs::ExtractFrom(
                        outline,
                        Self::GetUsePtr(this, 0),
                        Self::GetInputPtr(this, 0),
                        input_count,
                    );
                    Self::set_outline_inputs(this, outline);
                }
            }
            (*outline).count_ = (*outline).count_.wrapping_add(1);
            *Self::GetInputPtr(this, input_count) = new_to;
            let use_ = Self::GetUsePtr(this, input_count);
            rt::check!(
                BitField_u32_1_31::base_is_valid_u32_68029::<{ BitField_u32_1_31::base_kMax_e798b }>(
                    input_count as u32
                ),
                V8_Fatal,
                c"Use::InputIndexField::is_valid(input_count)"
            );
            (*use_).bit_field_ = BitField_u32_1_31::base_encode_u32_83011::<
                { BitField_u32_1_31::base_kMax_e798b },
                { base_kShift_41d33 },
            >(input_count as u32)
                | BitField_bool_0_1::base_encode_bool_2f93b::<{ base_kShift_185f4 }>(false);
            Self::AppendUse(new_to, use_);
        }
    }

    pub unsafe fn InsertInput(this: *mut Self, zone: *mut Zone, index: i32, new_to: *mut Self) {
        Self::AppendInput(this, zone, Self::InputAt(this, Self::InputCount(this).wrapping_sub(1)));
        let mut i = Self::InputCount(this).wrapping_sub(1);
        while i > index {
            Self::ReplaceInput(this, i, Self::InputAt(this, i.wrapping_sub(1)));
            i = i.wrapping_sub(1);
        }
        Self::ReplaceInput(this, index, new_to);
    }

    pub unsafe fn InsertInputs(this: *mut Self, zone: *mut Zone, index: i32, count: i32) {
        for _ in 0..count {
            Self::AppendInput(this, zone, Self::InputAt(this, Self::InputCount(this).wrapping_sub(count).max(0)));
        }
        let mut i = Self::InputCount(this).wrapping_sub(count).wrapping_sub(1);
        while i >= index.max(count) {
            Self::ReplaceInput(this, i, Self::InputAt(this, i.wrapping_sub(count)));
            i = i.wrapping_sub(1);
        }
        for i in 0..count {
            Self::ReplaceInput(this, index.wrapping_add(i), std::ptr::null_mut::<Self>());
        }
    }

    /// Returns the removed input.
    pub unsafe fn RemoveInput(this: *mut Self, mut index: i32) -> *mut Self {
        let result = Self::InputAt(this, index);
        while index < Self::InputCount(this).wrapping_sub(1) {
            Self::ReplaceInput(this, index, Self::InputAt(this, index.wrapping_add(1)));
            index = index.wrapping_add(1);
        }
        Self::TrimInputCount(this, Self::InputCount(this).wrapping_sub(1));
        result
    }

    pub unsafe fn ClearInputs(this: *mut Self, start: i32, mut count: i32) {
        let mut input_ptr = Self::GetInputPtr(this, start);
        let mut use_ptr = Self::GetUsePtr(this, start);
        while {
            let v_1 = count;
            count = v_1.wrapping_sub(1);
            v_1
        } > 0
        {
            let input = *input_ptr;
            *input_ptr = std::ptr::null_mut::<Self>();
            if !input.is_null() {
                Self::RemoveUse(input, use_ptr);
            }
            input_ptr = input_ptr.add(1);
            use_ptr = use_ptr.sub(1);
        }
    }

    pub unsafe fn NullAllInputs(this: *mut Self) { Self::ClearInputs(this, 0, Self::InputCount(this)); }

    pub unsafe fn TrimInputCount(this: *mut Self, new_input_count: i32) {
        let current_count = Self::InputCount(this);
        if new_input_count == current_count {
            // Nothing to do.
            return;
        }
        Self::ClearInputs(this, new_input_count, current_count.wrapping_sub(new_input_count));
        if Self::has_inline_inputs(this) {
            (*this).bit_field_ = BitField_u32_24_4::update_u32_u32::<
                { BitField_u32_24_4::base_kMask_6f0fe },
                { BitField_u32_24_4::base_kMax_68d52 },
                { base_kShift_caed2 },
            >((*this).bit_field_, new_input_count as u32);
        } else {
            (*Self::outline_inputs(this)).count_ = new_input_count;
        }
    }

    /// Can trim, extend by appending new inputs, or do nothing.
    pub unsafe fn EnsureInputCount(this: *mut Self, zone: *mut Zone, new_input_count: i32) {
        let mut current_count = Self::InputCount(this);
        if current_count > new_input_count {
            Self::TrimInputCount(this, new_input_count);
        } else if current_count < new_input_count {
            let dummy = Self::InputAt(this, current_count.wrapping_sub(1));
            loop {
                Self::AppendInput(this, zone, dummy);
                current_count = current_count.wrapping_add(1);
                if current_count >= new_input_count {
                    break;
                }
            }
        }
    }

    pub unsafe fn UseCount(this: *const Self) -> i32 {
        let mut use_count: i32 = 0;
        let mut use_ = (*this).first_use_ as *const Node_Use;
        while !use_.is_null() {
            use_count = use_count.wrapping_add(1);
            use_ = (*use_).next;
        }
        use_count
    }

    pub unsafe fn BranchUseCount(this: *const Self) -> i32 {
        let mut use_count: i32 = 0;
        let mut use_ = (*this).first_use_;
        while !use_.is_null() {
            if Self::opcode(Node_Use::from(use_)) == IrOpcode::kBranch {
                use_count = use_count.wrapping_add(1);
            }
            use_ = (*use_).next;
        }
        use_count
    }

    pub unsafe fn ReplaceUses(this: *mut Self, that: *mut Self) {
        // Update the pointers to {this} to point to {that}.
        let mut last_use: *mut Node_Use = std::ptr::null_mut::<Node_Use>();
        let mut use_ = (*this).first_use_;
        while !use_.is_null() {
            *Node_Use::input_ptr(use_) = that;
            last_use = use_;
            use_ = (*use_).next;
        }
        if !last_use.is_null() {
            // Concat the use list of {this} and {that}.
            (*last_use).next = (*that).first_use_;
            if !(*that).first_use_.is_null() {
                (*(*that).first_use_).prev = last_use;
            }
            (*that).first_use_ = (*this).first_use_;
        }
        (*this).first_use_ = std::ptr::null_mut::<Node_Use>();
    }

    /// Returns true if {owner} is the only user of {this} node.
    pub unsafe fn OwnedBy(this: *const Self, owner: *const Self) -> bool {
        let mut use_ = (*this).first_use_;
        while !use_.is_null() {
            if Node_Use::from(use_) as *const Self != owner {
                return false;
            }
            use_ = (*use_).next;
        }
        !(*this).first_use_.is_null()
    }

    /// Returns true if {owner1} and {owner2} are the only users of {this} node.
    pub unsafe fn OwnedBy_Node_ptr(this: *const Self, owner1: *const Self, owner2: *const Self) -> bool {
        let mut mask: u32 = 0;
        let mut use_ = (*this).first_use_;
        while !use_.is_null() {
            let from = Node_Use::from(use_);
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

    pub unsafe fn Print_i32(this: *const Self, depth: i32) {
        rt::local!(os, StdoutStream);
        StdoutStream::ctor(os);
        let _os = rt::guard(os);
        Self::Print_ostream_ref(this, os as *mut ostream, depth);
    }
}

pub unsafe fn PrintNode(node: *const Node, os: *mut ostream, depth: i32, indentation: i32) {
    for _ in 0..indentation {
        op_shl_char_traits_i8_i8_ptr(os, c"  ".as_ptr());
    }
    if !node.is_null() {
        ostream::__Cr_op_shl_fn_54236(op_shl(os, node), Some(endl_i8_char_traits_i8));
    } else {
        ostream::__Cr_op_shl_fn_54236(
            op_shl_char_traits_i8_i8_ptr(os, c"(NULL)".as_ptr()),
            Some(endl_i8_char_traits_i8),
        );
        return;
    }
    if depth <= 0 {
        return;
    }
    let range_1 = Node::inputs(node);
    let mut begin_1 = range_1.begin();
    let end_1 = range_1.end();
    while begin_1.op_ne(end_1) {
        let input = begin_1.op_deref();
        PrintNode(input, os, depth.wrapping_sub(1), indentation.wrapping_add(1));
        Node_Inputs_const_iterator::op_inc(&raw mut begin_1);
    }
}

impl Node {
    pub unsafe fn Print_ostream_ref(this: *const Self, os: *mut ostream, depth: i32) { PrintNode(this, os, depth, 0); }
}

pub unsafe fn op_shl(os: *mut ostream, n: *const Node) -> *mut ostream {
    crate::src::compiler::operator::op_shl(
        op_shl_char_traits_i8_i8_ptr(ostream::op_shl_u32(os, Node::id(n)), c": ".as_ptr()),
        Node::op(n),
    );
    if Node::InputCount(n) > 0 {
        op_shl_char_traits_i8_i8_ptr(os, c"(".as_ptr());
        let mut i: i32 = 0;
        while i < Node::InputCount(n) {
            if i != 0 {
                op_shl_char_traits_i8_i8_ptr(os, c", ".as_ptr());
            }
            if !Node::InputAt(n, i).is_null() {
                ostream::op_shl_u32(os, Node::id(Node::InputAt(n, i)));
            } else {
                op_shl_char_traits_i8_i8_ptr(os, c"null".as_ptr());
            }
            i = i.wrapping_add(1);
        }
        op_shl_char_traits_i8_i8_ptr(os, c")".as_ptr());
    }
    os
}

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

    pub unsafe fn ctor(this: *mut Self, id: u32, op: *const Operator, inline_count: i32, inline_capacity: i32) {
        (*this).op_ = op;
        (*this).type_ = Type::new();
        (*this).mark_ = 0;
        (*this).bit_field_ = BitField_u32_0_24::base_encode_u32_83011::<
            { BitField_u32_0_24::base_kMax_5faab },
            { base_kShift_185f4 },
        >(id)
            | BitField_u32_24_4::base_encode_u32_83011::<{ BitField_u32_24_4::base_kMax_68d52 }, { base_kShift_caed2 }>(
                inline_count as u32,
            )
            | BitField_u32_28_4::base_encode_u32_83011::<{ BitField_u32_28_4::base_kMax_1fbde }, { base_kShift_c1c55 }>(
                inline_capacity as u32,
            );
        (*this).first_use_ = std::ptr::null_mut::<Node_Use>();
        // Check that the id didn't overflow.
        const { assert!(BitField_u32_0_24::base_kMax_5faab < u32::MAX) };
        rt::check!(
            BitField_u32_0_24::base_is_valid_u32_68029::<{ BitField_u32_0_24::base_kMax_5faab }>(id),
            V8_Fatal,
            c"IdField::is_valid(id)"
        );
        // Inputs must either be out of line or within the inline capacity.
    }

    pub unsafe fn AppendUse(this: *mut Self, use_: *mut Node_Use) {
        (*use_).next = (*this).first_use_;
        (*use_).prev = std::ptr::null_mut::<Node_Use>();
        if !(*this).first_use_.is_null() {
            (*(*this).first_use_).prev = use_;
        }
        (*this).first_use_ = use_;
    }

    pub unsafe fn RemoveUse(this: *mut Self, use_: *mut Node_Use) {
        if !(*use_).prev.is_null() {
            (*(*use_).prev).next = (*use_).next;
        } else {
            (*this).first_use_ = (*use_).next;
        }
        if !(*use_).next.is_null() {
            (*(*use_).next).prev = (*use_).prev;
        }
    }
}

impl Node_InputEdges_iterator {
    pub unsafe fn op_post_inc(this: *mut Self, n: i32) -> Self {
        let result = *this;
        Self::op_inc(this);
        result
    }
}

impl Node_Inputs_const_iterator {
    pub unsafe fn op_post_inc(this: *mut Self, n: i32) -> Self {
        let result = *this;
        Self::op_inc(this);
        result
    }
}

impl Node_UseEdges_iterator {
    pub unsafe fn op_post_inc(this: *mut Self, n: i32) -> Self {
        let result = *this;
        Self::op_inc(this);
        result
    }
}

impl Node_UseEdges {
    pub unsafe fn empty(this: *const Self) -> bool { (*this).begin().op_eq((*this).end()) }
}

impl Node_Uses_const_iterator {
    pub unsafe fn op_post_inc(this: *mut Self, n: i32) -> Self {
        let result = *this;
        Self::op_inc(this);
        result
    }
}

impl Node_Uses {
    pub unsafe fn empty(this: *const Self) -> bool { (*this).begin().op_eq((*this).end()) }
}

pub unsafe fn _v8_internal_Node_Print(object: *mut rt::c_void) { Node::Print(object as *const Node); }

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
    pub op_: *const Operator,
    pub type_: Type,
    pub mark_: u32,
    pub bit_field_: u32,
    pub first_use_: *mut Node_Use,
}

impl Node {
    #[inline]
    pub unsafe fn op(this: *const Self) -> *const Operator { (*this).op_ }

    #[inline]
    pub unsafe fn opcode(this: *const Self) -> IrOpcode_Value { Operator::opcode((*this).op_) as IrOpcode_Value }

    #[inline]
    pub unsafe fn id(this: *const Self) -> u32 {
        BitField_u32_0_24::base_decode_u32_f0a0f::<{ BitField_u32_0_24::base_kMask_5144a }, { base_kShift_185f4 }>(
            (*this).bit_field_,
        )
    }

    #[inline]
    pub unsafe fn InputCount(this: *const Self) -> i32 {
        (if Self::has_inline_inputs(this) {
            BitField_u32_24_4::base_decode_u32_f0a0f::<{ BitField_u32_24_4::base_kMask_6f0fe }, { base_kShift_caed2 }>(
                (*this).bit_field_,
            )
        } else {
            (*Self::outline_inputs(this)).count_ as u32
        }) as i32
    }

    #[inline]
    pub unsafe fn InputAt(this: *const Self, index: i32) -> *mut Self { *Self::GetInputPtrConst(this, index) }

    #[inline]
    pub unsafe fn ReplaceInput(this: *mut Self, index: i32, new_to: *mut Self) {
        let input_ptr = Self::GetInputPtr(this, index);
        let old_to = *input_ptr;
        if old_to != new_to {
            let use_ = Self::GetUsePtr(this, index);
            if !old_to.is_null() {
                Self::RemoveUse(old_to, use_);
            }
            *input_ptr = new_to;
            if !new_to.is_null() {
                Self::AppendUse(new_to, use_);
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Node_UseEdges {
    pub node_: *mut Node,
}

impl Node_UseEdges {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl Node {
    #[inline]
    pub unsafe fn use_edges(this: *mut Self) -> Node_UseEdges { Node_UseEdges::new(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Node_Uses {
    pub node_: *mut Node,
}

impl Node_Uses {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }
}

impl Node {
    #[inline]
    pub unsafe fn uses(this: *mut Self) -> Node_Uses { Node_Uses::new(this) }

    #[inline]
    pub unsafe fn Print(this: *const Self) { Self::Print_i32(this, 1); }
}

/// Out of line storage for inputs when the number of inputs overflowed the
/// capacity of the inline-allocated space.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Node_OutOfLineInputs {
    pub node_: *mut Node,
    pub count_: i32,
    pub capacity_: i32,
}

/// A link in the use chain for a node. Every input {i} to a node {n} has an
/// associated {Use} which is linked into the use chain of the {i} node.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Node_Use {
    pub next: *mut Node_Use,
    pub prev: *mut Node_Use,
    pub bit_field_: u32,
}

impl Node_Use {
    #[inline]
    pub unsafe fn input_index(this: *const Self) -> i32 {
        BitField_u32_1_31::base_decode_u32_f0a0f::<{ base_kMask_e2ccc }, { base_kShift_41d33 }>((*this).bit_field_)
            as i32
    }

    #[inline]
    pub unsafe fn is_inline_use(this: *const Self) -> bool {
        BitField_bool_0_1::base_decode_u32_37bc9::<{ BitField_bool_0_1::base_kMask_7f9bd }>((*this).bit_field_)
    }

    #[inline]
    pub unsafe fn input_ptr(this: *mut Self) -> *mut *mut Node {
        let index = Self::input_index(this);
        let start = this.add(1).offset(index as isize);
        let inputs: *mut *mut Node = if Self::is_inline_use(this) {
            Node::inline_inputs(start as *const Node)
        } else {
            Node_OutOfLineInputs::inputs(start as *mut Node_OutOfLineInputs)
        };
        inputs.offset(index as isize)
    }

    #[inline]
    pub unsafe fn from(this: *mut Self) -> *mut Node {
        let start = this.add(1).offset(Self::input_index(this) as isize);
        if Self::is_inline_use(this) { start as *mut Node } else { (*(start as *mut Node_OutOfLineInputs)).node_ }
    }
}

impl Node {
    #[inline]
    pub unsafe fn inline_inputs(this: *const Self) -> *mut *mut Self { Self::inputs_location(this) as *mut *mut Self }

    #[inline]
    pub unsafe fn outline_inputs(this: *const Self) -> *mut Node_OutOfLineInputs {
        *(Self::inputs_location(this) as *mut *mut Node_OutOfLineInputs)
    }

    #[inline]
    pub unsafe fn set_outline_inputs(this: *mut Self, outline: *mut Node_OutOfLineInputs) {
        *(Self::inputs_location(this) as *mut *mut Node_OutOfLineInputs) = outline;
    }

    #[inline]
    pub unsafe fn GetInputPtrConst(this: *const Self, input_index: i32) -> *const *mut Self {
        if Self::has_inline_inputs(this) {
            Self::inline_inputs(this).offset(input_index as isize)
        } else {
            Node_OutOfLineInputs::inputs(Self::outline_inputs(this)).offset(input_index as isize)
        }
    }

    #[inline]
    pub unsafe fn GetInputPtr(this: *mut Self, input_index: i32) -> *mut *mut Self {
        if Self::has_inline_inputs(this) {
            Self::inline_inputs(this).offset(input_index as isize)
        } else {
            Node_OutOfLineInputs::inputs(Self::outline_inputs(this)).offset(input_index as isize)
        }
    }

    #[inline]
    pub unsafe fn GetUsePtr(this: *mut Self, input_index: i32) -> *mut Node_Use {
        let ptr: *mut Node_Use = if Self::has_inline_inputs(this) {
            this as *mut Node_Use
        } else {
            Self::outline_inputs(this) as *mut Node_Use
        };
        ptr.offset((-1i32).wrapping_sub(input_index) as isize)
    }

    /// Only NodeProperties should manipulate the op.
    #[inline]
    pub unsafe fn set_op(this: *mut Self, op: *const Operator) { (*this).op_ = op; }

    /// Only NodeProperties should manipulate the type.
    #[inline]
    pub unsafe fn type_(this: *const Self) -> Type { (*this).type_ }

    #[inline]
    pub unsafe fn set_type(this: *mut Self, type_: Type) { (*this).type_ = type_; }

    /// Only NodeMarkers should manipulate the marks on nodes.
    #[inline]
    pub unsafe fn mark(this: *const Self) -> u32 { (*this).mark_ }

    #[inline]
    pub unsafe fn set_mark(this: *mut Self, mark: u32) { (*this).mark_ = mark; }

    #[inline]
    pub unsafe fn has_inline_inputs(this: *const Self) -> bool {
        BitField_u32_24_4::base_decode_u32_f0a0f::<{ BitField_u32_24_4::base_kMask_6f0fe }, { base_kShift_caed2 }>(
            (*this).bit_field_,
        ) != Self::kOutlineMarker as u32
    }

    pub const kOutlineMarker: i32 = BitField_u32_24_4::base_kMax_68d52 as i32;

    pub const kMaxInlineCapacity: i32 = (BitField_u32_28_4::base_kMax_1fbde - 1) as i32;

    #[inline]
    pub unsafe fn inputs_location(this: *const Self) -> usize { (this as usize).wrapping_add(size_of::<Self>()) }
}

impl Node_OutOfLineInputs {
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
    pub node_: *mut Node,
}

impl NodeWrapper {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { node_: node } }

    #[inline]
    pub unsafe fn to_Node_ptr(self) -> *mut Node { self.node_ }

    #[inline]
    pub unsafe fn op_arrow(self) -> *mut Node { self.node_ }

    #[inline]
    pub unsafe fn node(self) -> *mut Node { self.node_ }

    #[inline]
    pub unsafe fn set_node(this: *mut Self, node: *mut Node) { (*this).node_ = node; }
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
    pub unsafe fn op_assign(this: *mut Self, value: *mut Node) -> *mut Node {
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
    pub unsafe fn op_assign(this: *mut Self, value: *mut Node) -> *mut Node {
        NodeWrapper::set_node(this as *mut NodeWrapper, value);
        value
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Node_InputEdges {
    pub input_root_: *mut *mut Node,
    pub use_root_: *mut Node_Use,
    pub count_: i32,
}

impl Node_InputEdges {
    #[inline]
    pub unsafe fn new(input_root: *mut *mut Node, use_root: *mut Node_Use, count: i32) -> Self {
        Self { input_root_: input_root, use_root_: use_root, count_: count }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Node_Inputs {
    pub input_root_: *const *mut Node,
    pub count_: i32,
}

impl Node_Inputs {
    #[inline]
    pub unsafe fn empty(self) -> bool { self.count_ == 0 }

    #[inline]
    pub unsafe fn count(self) -> i32 { self.count_ }

    #[inline]
    pub unsafe fn new(input_root: *const *mut Node, count: i32) -> Self {
        Self { input_root_: input_root, count_: count }
    }
}

/// An encapsulation for information associated with a single use of a node as an
/// input from another node, allowing access to both the defining node and
/// the node having the input.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Edge {
    pub use_: *mut Node_Use,
    pub input_ptr_: *mut *mut Node,
}

impl Edge {
    #[inline]
    pub unsafe fn from(self) -> *mut Node { Node_Use::from(self.use_) }

    #[inline]
    pub unsafe fn to(self) -> *mut Node { *self.input_ptr_ }

    #[inline]
    pub unsafe fn index(self) -> i32 {
        let index = Node_Use::input_index(self.use_);
        index
    }

    #[inline]
    pub unsafe fn UpdateTo(this: *mut Self, new_to: *mut Node) {
        let old_to = *(*this).input_ptr_;
        if old_to != new_to {
            if !old_to.is_null() {
                Node::RemoveUse(old_to, (*this).use_);
            }
            *(*this).input_ptr_ = new_to;
            if !new_to.is_null() {
                Node::AppendUse(new_to, (*this).use_);
            }
        }
    }

    #[inline]
    pub unsafe fn new(use_: *mut Node_Use, input_ptr: *mut *mut Node) -> Self { Self { use_, input_ptr_: input_ptr } }
}

impl Node {
    #[inline]
    pub unsafe fn IsDead(this: *const Self) -> bool {
        let inputs = Self::inputs(this);
        inputs.count() > 0 && inputs.op_index(0).is_null()
    }

    #[inline]
    pub unsafe fn input_edges(this: *mut Self) -> Node_InputEdges {
        let inline_count = BitField_u32_24_4::base_decode_u32_f0a0f::<
            { BitField_u32_24_4::base_kMask_6f0fe },
            { base_kShift_caed2 },
        >((*this).bit_field_) as i32;
        if inline_count != Self::kOutlineMarker {
            Node_InputEdges::new(Self::inline_inputs(this), (this as *mut Node_Use).sub(1), inline_count)
        } else {
            Node_InputEdges::new(
                Node_OutOfLineInputs::inputs(Self::outline_inputs(this)),
                (Self::outline_inputs(this) as *mut Node_Use).sub(1),
                (*Self::outline_inputs(this)).count_,
            )
        }
    }

    #[inline]
    pub unsafe fn inputs(this: *const Self) -> Node_Inputs {
        let inline_count = BitField_u32_24_4::base_decode_u32_f0a0f::<
            { BitField_u32_24_4::base_kMask_6f0fe },
            { base_kShift_caed2 },
        >((*this).bit_field_) as i32;
        if inline_count != Self::kOutlineMarker {
            Node_Inputs::new(Self::inline_inputs(this), inline_count)
        } else {
            Node_Inputs::new(
                Node_OutOfLineInputs::inputs(Self::outline_inputs(this)),
                (*Self::outline_inputs(this)).count_,
            )
        }
    }
}

/// A forward iterator to visit the edges for the input dependencies of a node.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Node_InputEdges_iterator {
    pub use_: *mut Node_Use,
    pub input_ptr_: *mut *mut Node,
}

impl Node_InputEdges_iterator {
    #[inline]
    pub unsafe fn op_deref(self) -> Edge { Edge::new(self.use_, self.input_ptr_) }

    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool { self.input_ptr_ == other.input_ptr_ }

    #[inline]
    pub unsafe fn op_ne(self, other: Self) -> bool { !self.op_eq(other) }

    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).input_ptr_ = (*this).input_ptr_.add(1);
        (*this).use_ = (*this).use_.sub(1);
        this
    }

    #[inline]
    pub unsafe fn new(use_: *mut Node_Use, input_ptr: *mut *mut Node) -> Self { Self { use_, input_ptr_: input_ptr } }
}

impl Node_InputEdges {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> Node_InputEdges_iterator {
        Node_InputEdges_iterator::new((*this).use_root_, (*this).input_root_)
    }

    #[inline]
    pub unsafe fn end(this: *const Self) -> Node_InputEdges_iterator {
        Node_InputEdges_iterator::new(
            (*this).use_root_.offset(((*this).count_ as isize).wrapping_neg()),
            (*this).input_root_.offset((*this).count_ as isize),
        )
    }
}

/// A forward iterator to visit the inputs of a node.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Node_Inputs_const_iterator {
    pub input_ptr_: *const *mut Node,
}

impl Node_Inputs_const_iterator {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut Node { *self.input_ptr_ }

    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool { self.input_ptr_ == other.input_ptr_ }

    #[inline]
    pub unsafe fn op_ne(self, other: Self) -> bool { !self.op_eq(other) }

    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).input_ptr_ = (*this).input_ptr_.add(1);
        this
    }

    #[inline]
    pub unsafe fn new(input_ptr: *const *mut Node) -> Self { Self { input_ptr_: input_ptr } }
}

impl Node_Inputs {
    #[inline]
    pub unsafe fn begin(self) -> Node_Inputs_const_iterator { Node_Inputs_const_iterator::new(self.input_root_) }

    #[inline]
    pub unsafe fn end(self) -> Node_Inputs_const_iterator {
        Node_Inputs_const_iterator::new(self.input_root_.offset(self.count_ as isize))
    }

    #[inline]
    pub unsafe fn op_index(self, index: i32) -> *mut Node { *self.input_root_.offset(index as isize) }
}

/// A forward iterator to visit the uses edges of a node.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Node_UseEdges_iterator {
    pub current_: *mut Node_Use,
    pub next_: *mut Node_Use,
}

impl Node_UseEdges_iterator {
    #[inline]
    pub unsafe fn op_deref(self) -> Edge { Edge::new(self.current_, Node_Use::input_ptr(self.current_)) }

    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool { self.current_ == other.current_ }

    #[inline]
    pub unsafe fn op_ne(self, other: Self) -> bool { !self.op_eq(other) }

    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).current_ = (*this).next_;
        (*this).next_ =
            if !(*this).current_.is_null() { (*(*this).current_).next } else { std::ptr::null_mut::<Node_Use>() };
        this
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self { current_: std::ptr::null_mut::<Node_Use>(), next_: std::ptr::null_mut::<Node_Use>() }
    }

    #[inline]
    pub unsafe fn new_Node_ptr(node: *mut Node) -> Self {
        let mut this = Self { current_: (*node).first_use_, next_: std::ptr::null_mut::<Node_Use>() };
        this.next_ = if !this.current_.is_null() { (*this.current_).next } else { std::ptr::null_mut::<Node_Use>() };
        this
    }
}

impl Node_UseEdges {
    #[inline]
    pub unsafe fn begin(self) -> Node_UseEdges_iterator { Node_UseEdges_iterator::new_Node_ptr(self.node_) }

    #[inline]
    pub unsafe fn end(self) -> Node_UseEdges_iterator { Node_UseEdges_iterator::new() }
}

/// A forward iterator to visit the uses of a node.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Node_Uses_const_iterator {
    pub current_: *mut Node_Use,
}

impl Node_Uses_const_iterator {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut Node { Node_Use::from(self.current_) }

    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool { other.current_ == self.current_ }

    #[inline]
    pub unsafe fn op_ne(self, other: Self) -> bool { other.current_ != self.current_ }

    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        // Checking no use gets mutated while iterating through them, a potential
        // very tricky cause of bug.
        (*this).current_ = (*(*this).current_).next;
        this
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { current_: std::ptr::null_mut::<Node_Use>() } }

    #[inline]
    pub unsafe fn new_Node_ptr(node: *mut Node) -> Self { Self { current_: (*node).first_use_ } }
}

impl Node_Uses {
    #[inline]
    pub unsafe fn begin(self) -> Node_Uses_const_iterator { Node_Uses_const_iterator::new_Node_ptr(self.node_) }

    #[inline]
    pub unsafe fn end(self) -> Node_Uses_const_iterator { Node_Uses_const_iterator::new() }
}
