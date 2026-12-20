// Copyright 2022 the V8 project authors. All rights reserved.
// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-graph-labeller.cc, src/maglev/maglev-graph-labeller.h

use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::src::codegen::source_position::SourcePosition;
use crate::src::compiler::backend::instruction::op_shl_InstructionOperand_ref;
use crate::src::maglev::maglev_compilation_unit::MaglevCompilationUnit;
use crate::src::maglev::maglev_ir::{ConstInput, NodeBase, OpcodeToString, VirtualObject};
use crate::src::utils::utils::BytecodeOffset;
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{FlatHashMapPolicy, flat_hash_map_0540};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::map_slot_type;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_map::raw_hash_map_75d1;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    container_internal_op_eq_iterator_ref_iterator_ref_4462b, raw_hash_set_8a71, raw_hash_set_8a71_iterator,
};

rt::thread_local! { pub static thread_graph_labeller: *mut MaglevGraphLabeller; }

impl MaglevGraphLabellerScope {
    pub unsafe fn ctor(this: *mut Self, graph_labeller: *mut MaglevGraphLabeller) {
        *thread_graph_labeller.p() = graph_labeller;
    }

    pub unsafe fn dtor(this: *mut Self) { *thread_graph_labeller.p() = std::ptr::null_mut::<MaglevGraphLabeller>(); }
}

pub unsafe fn GetCurrentGraphLabeller() -> *mut MaglevGraphLabeller { *thread_graph_labeller.p() }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevGraphLabeller {
    pub nodes_: flat_hash_map_0540,
    pub next_node_label_: i32,
}

impl MaglevGraphLabeller {
    #[inline]
    pub unsafe fn new() -> Self { Self { nodes_: flat_hash_map_0540::absl_new_62f29(), next_node_label_: 1 } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { flat_hash_map_0540::absl_dtor_79490(&raw mut (*this).nodes_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevGraphLabeller_Provenance {
    pub unit: *const MaglevCompilationUnit,
    pub bytecode_offset: BytecodeOffset,
    pub position: SourcePosition,
}

impl MaglevGraphLabeller_Provenance {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            unit: std::ptr::null::<MaglevCompilationUnit>(),
            bytecode_offset: BytecodeOffset::None_(),
            position: SourcePosition::Unknown(),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevGraphLabeller_NodeInfo {
    pub label: i32,
    pub provenance: MaglevGraphLabeller_Provenance,
    pub line_number: i32,
}

impl MaglevGraphLabeller_NodeInfo {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { label: -1, provenance: MaglevGraphLabeller_Provenance::new(), line_number: -1 }
    }
}

impl MaglevGraphLabeller {
    #[inline]
    pub unsafe fn RegisterNode_MaglevCompilationUnit_ptr(
        this: *mut Self,
        mut node: *const NodeBase,
        unit: *const MaglevCompilationUnit,
        bytecode_offset: BytecodeOffset,
        position: SourcePosition,
    ) {
        if raw_hash_set_8a71::emplace_NodeBase_ptr_ref_NodeInfo_0(
            &raw mut (*this).nodes_.base.base,
            &raw mut node,
            &mut MaglevGraphLabeller_NodeInfo {
                label: (*this).next_node_label_,
                provenance: MaglevGraphLabeller_Provenance { unit, bytecode_offset, position },
                line_number: -1,
            },
        )
        .second
        {
            (*this).next_node_label_ = (*this).next_node_label_.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn RegisterNode_Provenance_ptr(
        this: *mut Self,
        node: *const NodeBase,
        provenance: *const MaglevGraphLabeller_Provenance,
    ) {
        Self::RegisterNode_MaglevCompilationUnit_ptr(
            this,
            node,
            (*provenance).unit,
            (*provenance).bytecode_offset,
            (*provenance).position,
        );
    }

    #[inline]
    pub unsafe fn RegisterNode(this: *mut Self, node: *const NodeBase) {
        Self::RegisterNode_MaglevCompilationUnit_ptr(
            this,
            node,
            std::ptr::null::<MaglevCompilationUnit>(),
            BytecodeOffset::None_(),
            SourcePosition::Unknown(),
        );
    }

    #[inline]
    pub unsafe fn NodeId(this: *mut Self, node: *const NodeBase) -> i32 {
        (*raw_hash_map_75d1::op_index_c341(&raw mut (*this).nodes_.base, &raw const node)).label
    }

    #[inline]
    pub unsafe fn GetNodeProvenance(this: *mut Self, node: *const NodeBase) -> *const MaglevGraphLabeller_Provenance {
        &raw const (*raw_hash_map_75d1::op_index_c341(&raw mut (*this).nodes_.base, &raw const node)).provenance
    }

    #[inline]
    pub unsafe fn SetNodeLineNumber(this: *mut Self, node: *const NodeBase, line_number: i32) {
        (*raw_hash_map_75d1::op_index_c341(&raw mut (*this).nodes_.base, &raw const node)).line_number = line_number;
    }

    #[inline]
    pub unsafe fn max_node_id(this: *const Self) -> i32 { (*this).next_node_label_.wrapping_sub(1) }

    #[inline]
    pub unsafe fn PrintNodeLabel(
        this: *mut Self,
        os: *mut ostream,
        mut node: *const NodeBase,
        has_regalloc_data: bool,
    ) {
        if !node.is_null() && NodeBase::Is::<{ NodeBase::opcode_of_VirtualObject }>(node) {
            // VirtualObjects are unregisted nodes, since they are not attached to
            // the graph, but its inlined allocation is.
            let vo = NodeBase::Cast_const::<VirtualObject>(node);
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_u32(op_shl_char_traits_i8_i8_ptr(os, c"VO{".as_ptr()), VirtualObject::id(vo)),
                c"}:".as_ptr(),
            );
            node = &raw const (*VirtualObject::allocation(vo)).base.base.base.base.base.base;
        }
        let node_id_it =
            raw_hash_set_8a71::container_internal_find_T_3509_5b999(&raw mut (*this).nodes_.base.base, &raw const node);
        if container_internal_op_eq_iterator_ref_iterator_ref_4462b::<
            FlatHashMapPolicy<*const NodeBase, MaglevGraphLabeller_NodeInfo>,
            map_slot_type<*const NodeBase, MaglevGraphLabeller_NodeInfo>,
        >(
            &raw const node_id_it,
            &raw_hash_set_8a71::end::<map_slot_type<*const NodeBase, MaglevGraphLabeller_NodeInfo>>(
                &raw mut (*this).nodes_.base.base,
            ),
        ) {
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_void_ptr(
                    op_shl_char_traits_i8_i8_ptr(os, c"<unregistered node ".as_ptr()),
                    node as *const rt::c_void,
                ),
                c">".as_ptr(),
            );
            return;
        }
        if has_regalloc_data {
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_u32(op_shl_char_traits_i8_i8_ptr(os, c"v".as_ptr()), NodeBase::id(node)),
                c"/".as_ptr(),
            );
        }
        ostream::op_shl_i32(
            op_shl_char_traits_i8_i8_ptr(os, c"n".as_ptr()),
            (*raw_hash_set_8a71_iterator::op_arrow(&raw const node_id_it)).second.label,
        );
        if NodeBase::Is::<{ NodeBase::opcode_of_Identity }>(node) {
            op_shl_char_traits_i8_i8_ptr(os, c":ID[".as_ptr());
            Self::PrintNodeLabel(
                this,
                os,
                &raw const (*NodeBase::input_const(node, 0).node()).base.base,
                has_regalloc_data,
            );
            op_shl_char_traits_i8_i8_ptr(os, c"]".as_ptr());
        }
    }

    #[inline]
    pub unsafe fn PrintInput(this: *mut Self, os: *mut ostream, input: ConstInput, has_regalloc_data: bool) {
        Self::PrintNodeLabel(this, os, &raw const (*input.node()).base.base, has_regalloc_data);
        if has_regalloc_data {
            op_shl_InstructionOperand_ref(op_shl_char_traits_i8_i8_ptr(os, c":".as_ptr()), input.operand());
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevGraphLabellerScope {
    pub _empty: u8,
}

impl rt::Destroy for MaglevGraphLabellerScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut MaglevGraphLabellerScope) { MaglevGraphLabellerScope::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrintNode {
    pub node_: *const NodeBase,
    pub has_regalloc_data_: bool,
    /// This is used when tracing graph building, since targets might not exist
    /// yet.
    pub skip_targets_: bool,
}

impl PrintNode {
    #[inline]
    pub unsafe fn new(node: *const NodeBase, has_regalloc_data: bool, skip_targets: bool) -> Self {
        Self { node_: node, has_regalloc_data_: has_regalloc_data, skip_targets_: skip_targets }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrintNodeLabel {
    pub node_: *const NodeBase,
}

impl PrintNodeLabel {
    #[inline]
    pub unsafe fn new(node: *const NodeBase) -> Self { Self { node_: node } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrintNodeBrief {
    pub node_: *const NodeBase,
}

impl PrintNodeBrief {
    #[inline]
    pub unsafe fn new(node: *const NodeBase) -> Self { Self { node_: node } }

    #[inline]
    pub unsafe fn Print(this: *const Self, os: *mut ostream) {
        PrintNodeLabel::Print(&PrintNodeLabel::new((*this).node_), os);
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(os, c" (".as_ptr()),
                OpcodeToString(NodeBase::opcode((*this).node_)),
            ),
            c")".as_ptr(),
        );
    }
}

#[inline]
pub unsafe fn op_shl(os: *mut ostream, printer: *const PrintNode) -> *mut ostream {
    PrintNode::Print(printer, os);
    os
}

#[inline]
pub unsafe fn op_shl_PrintNodeLabel_ref(os: *mut ostream, printer: *const PrintNodeLabel) -> *mut ostream {
    PrintNodeLabel::Print(printer, os);
    os
}

#[inline]
pub unsafe fn op_shl_PrintNodeBrief_ref(os: *mut ostream, printer: *const PrintNodeBrief) -> *mut ostream {
    PrintNodeBrief::Print(printer, os);
    os
}
