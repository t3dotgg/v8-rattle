// Copyright 2022 the V8 project authors. All rights reserved.
// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-graph-labeller.cc, src/maglev/maglev-graph-labeller.h

use crate::include::v8_maybe::{Destroy, New};
use crate::lib::ostream::{ostream, print_str};
use crate::src::codegen::source_position::SourcePosition;
use crate::src::compiler::backend::instruction::print_instruction_operand;
use crate::src::compiler::operator::PrintOpcode;
use crate::src::maglev::maglev_compilation_unit::MaglevCompilationUnit;
use crate::src::maglev::maglev_ir::{ConstInput, NodeBase, VirtualObject, opcode_to_string};
use crate::src::utils::utils::BytecodeOffset;
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{FlatHashMapNodeInfo, FlatHashMapPolicy};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::map_slot_type;
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::HashEqHash;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_map::raw_hash_map;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    RawHashSetIteratorNodeBaseNodeBase, eq_2, raw_hash_set_2,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevGraphLabeller {
    pub nodes: FlatHashMapNodeInfo,
    pub next_node_label: i32,
}

impl MaglevGraphLabeller {
    #[inline]
    pub unsafe fn new() -> Self { Self { nodes: FlatHashMapNodeInfo::new(), next_node_label: 1 } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FlatHashMapNodeInfo::destroy::<48>(&raw mut (*this).nodes); }
}

rt::forward!(MaglevGraphLabeller as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevGraphLabellerProvenance {
    pub unit: *const MaglevCompilationUnit,
    pub bytecode_offset: BytecodeOffset,
    pub position: SourcePosition,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevGraphLabellerNodeInfo {
    pub label: i32,
    pub provenance: MaglevGraphLabellerProvenance,
    pub line_number: i32,
}

impl MaglevGraphLabellerProvenance {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            unit: std::ptr::null::<MaglevCompilationUnit>(),
            bytecode_offset: BytecodeOffset::none(),
            position: SourcePosition::unknown(),
        }
    }
}

impl MaglevGraphLabellerNodeInfo {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { label: -1, provenance: MaglevGraphLabellerProvenance::new(), line_number: -1 }
    }
}

impl MaglevGraphLabeller {
    #[inline]
    pub unsafe fn register_node_with_unit(
        this: *mut Self,
        mut node: *const NodeBase,
        unit: *const MaglevCompilationUnit,
        bytecode_offset: BytecodeOffset,
        position: SourcePosition,
    ) {
        if raw_hash_set_2::<FlatHashMapPolicy<*const NodeBase, MaglevGraphLabellerNodeInfo>>::emplace::<
            *mut *const NodeBase,
            MaglevGraphLabellerNodeInfo,
            *mut *const NodeBase,
            MaglevGraphLabellerNodeInfo,
            (),
        >(
            &raw mut (*this).nodes.base.base,
            &raw mut node,
            &mut MaglevGraphLabellerNodeInfo {
                label: (*this).next_node_label,
                provenance: MaglevGraphLabellerProvenance { unit, bytecode_offset, position },
                line_number: -1,
            },
        )
        .second
        {
            (*this).next_node_label = (*this).next_node_label.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn register_node_with_provenance(
        this: *mut Self,
        node: *const NodeBase,
        provenance: *const MaglevGraphLabellerProvenance,
    ) {
        Self::register_node_with_unit(
            this,
            node,
            (*provenance).unit,
            (*provenance).bytecode_offset,
            (*provenance).position,
        );
    }

    #[inline]
    pub unsafe fn register_node(this: *mut Self, node: *const NodeBase) {
        Self::register_node_with_unit(
            this,
            node,
            std::ptr::null::<MaglevCompilationUnit>(),
            BytecodeOffset::none(),
            SourcePosition::unknown(),
        );
    }

    #[inline]
    pub unsafe fn node_id(this: *mut Self, node: *const NodeBase) -> i32 {
        (*raw_hash_map::<raw_hash_set_2<FlatHashMapPolicy<*const NodeBase, MaglevGraphLabellerNodeInfo>>>::index_flat_hash_map_policy::<*const NodeBase, MaglevGraphLabellerNodeInfo, RawHashSetIteratorNodeBaseNodeBase, ()>(&raw mut (*this).nodes.base, &raw const node)).label
    }

    #[inline]
    pub unsafe fn get_node_provenance(this: *mut Self, node: *const NodeBase) -> *const MaglevGraphLabellerProvenance {
        &raw const (*raw_hash_map::<raw_hash_set_2<FlatHashMapPolicy<*const NodeBase, MaglevGraphLabellerNodeInfo>>>::index_flat_hash_map_policy::<*const NodeBase, MaglevGraphLabellerNodeInfo, RawHashSetIteratorNodeBaseNodeBase, ()>(&raw mut (*this).nodes.base, &raw const node)).provenance
    }

    #[inline]
    pub unsafe fn set_node_line_number(this: *mut Self, node: *const NodeBase, line_number: i32) {
        (*raw_hash_map::<raw_hash_set_2<FlatHashMapPolicy<*const NodeBase, MaglevGraphLabellerNodeInfo>>>::index_flat_hash_map_policy::<*const NodeBase, MaglevGraphLabellerNodeInfo, RawHashSetIteratorNodeBaseNodeBase, ()>(&raw mut (*this).nodes.base, &raw const node)).line_number = line_number;
    }

    #[inline]
    pub unsafe fn max_node_id(this: *const Self) -> i32 { (*this).next_node_label.wrapping_sub(1) }

    #[inline]
    pub unsafe fn print_node_label(
        this: *mut Self,
        os: *mut ostream,
        mut node: *const NodeBase,
        has_regalloc_data: bool,
    ) {
        if !node.is_null() && NodeBase::is::<{ NodeBase::OPCODE_OF_VIRTUAL_OBJECT as u16 }>(node) {
            // VirtualObjects are unregisted nodes, since they are not attached to
            // the graph, but its inlined allocation is.
            let vo = NodeBase::cast::<VirtualObject>(node);
            print_str(ostream::shl_u32(print_str(os, c"VO{".as_ptr()), VirtualObject::id(vo)), c"}:".as_ptr());
            node = &raw const (*VirtualObject::allocation(vo)).base.base.base.base.base.base;
        }
        let node_id_it = raw_hash_set_2::<FlatHashMapPolicy<*const NodeBase, MaglevGraphLabellerNodeInfo>>::find_mut::<
            *const NodeBase,
            map_slot_type<*const NodeBase, MaglevGraphLabellerNodeInfo>,
            (),
            (),
            HashEqHash<*const NodeBase>,
        >(&raw mut (*this).nodes.base.base, &raw const node);
        if eq_2::<
            FlatHashMapPolicy<*const NodeBase, MaglevGraphLabellerNodeInfo>,
            map_slot_type<*const NodeBase, MaglevGraphLabellerNodeInfo>,
        >(
            &raw const node_id_it,
            &raw_hash_set_2::<FlatHashMapPolicy<*const NodeBase, MaglevGraphLabellerNodeInfo>>::end_mut::<
                map_slot_type<*const NodeBase, MaglevGraphLabellerNodeInfo>,
            >(&raw mut (*this).nodes.base.base),
        ) {
            print_str(
                ostream::shl_void(print_str(os, c"<unregistered node ".as_ptr()), node as *const rt::c_void),
                c">".as_ptr(),
            );
            return;
        }
        if has_regalloc_data {
            print_str(ostream::shl_u32(print_str(os, c"v".as_ptr()), NodeBase::id(node)), c"/".as_ptr());
        }
        ostream::shl_i32(
            print_str(os, c"n".as_ptr()),
            (*RawHashSetIteratorNodeBaseNodeBase::arrow(&raw const node_id_it)).second.label,
        );
        if NodeBase::is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>(node) {
            print_str(os, c":ID[".as_ptr());
            Self::print_node_label(
                this,
                os,
                &raw const (*NodeBase::input(node, 0).node()).base.base,
                has_regalloc_data,
            );
            print_str(os, c"]".as_ptr());
        }
    }

    #[inline]
    pub unsafe fn print_input(this: *mut Self, os: *mut ostream, input: ConstInput, has_regalloc_data: bool) {
        Self::print_node_label(this, os, &raw const (*input.node()).base.base, has_regalloc_data);
        if has_regalloc_data {
            print_instruction_operand(print_str(os, c":".as_ptr()), input.operand());
        }
    }
}

rt::forward!(MaglevGraphLabellerNodeInfo as New: new() -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevGraphLabellerScope {
    pub _empty: u8,
}

impl rt::Destroy for MaglevGraphLabellerScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut MaglevGraphLabellerScope) { MaglevGraphLabellerScope::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrintNode {
    pub node: *const NodeBase,
    pub has_regalloc_data: bool,
    /// This is used when tracing graph building, since targets might not exist
    /// yet.
    pub skip_targets: bool,
}

impl PrintNode {
    #[inline]
    pub unsafe fn new(node: *const NodeBase, has_regalloc_data: bool, skip_targets: bool) -> Self {
        Self { node, has_regalloc_data, skip_targets }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrintNodeLabel {
    pub node: *const NodeBase,
}

impl PrintNodeLabel {
    #[inline]
    pub unsafe fn new(node: *const NodeBase) -> Self { Self { node } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrintNodeBrief {
    pub node: *const NodeBase,
}

impl PrintNodeBrief {
    #[inline]
    pub unsafe fn new(node: *const NodeBase) -> Self { Self { node } }

    #[inline]
    pub unsafe fn print(this: *const Self, os: *mut ostream) {
        PrintNodeLabel::print(&PrintNodeLabel::new((*this).node), os);
        print_str(
            print_str(print_str(os, c" (".as_ptr()), opcode_to_string(NodeBase::opcode((*this).node))),
            c")".as_ptr(),
        );
    }
}

#[inline]
pub unsafe fn print_print_node(os: *mut ostream, printer: *const PrintNode) -> *mut ostream {
    PrintNode::print(printer, os);
    os
}

rt::forward!(*mut ostream as PrintOpcode<*const PrintNode>: print_opcode(os: Self, printer: *const PrintNode) -> Self = print_print_node);

#[inline]
pub unsafe fn print_print_node_label(os: *mut ostream, printer: *const PrintNodeLabel) -> *mut ostream {
    PrintNodeLabel::print(printer, os);
    os
}

rt::forward!(*mut ostream as PrintOpcode<*const PrintNodeLabel>: print_opcode(os: Self, printer: *const PrintNodeLabel) -> Self = print_print_node_label);

#[inline]
pub unsafe fn print_print_node_brief(os: *mut ostream, printer: *const PrintNodeBrief) -> *mut ostream {
    PrintNodeBrief::print(printer, os);
    os
}

rt::forward!(*mut ostream as PrintOpcode<*const PrintNodeBrief>: print_opcode(os: Self, printer: *const PrintNodeBrief) -> Self = print_print_node_brief);

rt::thread_local! { pub static THREAD_GRAPH_LABELLER: *mut MaglevGraphLabeller; }

impl MaglevGraphLabellerScope {
    pub unsafe fn construct(this: *mut Self, graph_labeller: *mut MaglevGraphLabeller) {
        *THREAD_GRAPH_LABELLER.p() = graph_labeller;
    }

    pub unsafe fn destroy(this: *mut Self) { *THREAD_GRAPH_LABELLER.p() = std::ptr::null_mut::<MaglevGraphLabeller>(); }
}

rt::forward!(MaglevGraphLabellerScope as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

pub unsafe fn get_current_graph_labeller() -> *mut MaglevGraphLabeller { *THREAD_GRAPH_LABELLER.p() }
