// Copyright 2022 the V8 project authors. All rights reserved.
// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-graph-labeller.cc, src/maglev/maglev-graph-labeller.h

use crate::include::v8_maybe::New;
use crate::lib::ostream::{ostream, print_str};
use crate::src::codegen::source_position::SourcePosition;
use crate::src::compiler::backend::instruction::print_instruction_operand;
use crate::src::compiler::operator::OpShl;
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
use rt::{Place as _, Ptr, Text as _};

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
    pub unsafe fn destroy(&self) { self.nodes.destroy::<48>(); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevGraphLabellerProvenance {
    pub unit: Ptr<MaglevCompilationUnit>,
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
        Self { unit: Ptr::null(), bytecode_offset: BytecodeOffset::none(), position: SourcePosition::unknown() }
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
        &self,
        mut node: Ptr<NodeBase>,
        unit: Ptr<MaglevCompilationUnit>,
        bytecode_offset: BytecodeOffset,
        position: SourcePosition,
    ) {
        if raw_hash_set_2::<FlatHashMapPolicy<Ptr<NodeBase>, MaglevGraphLabellerNodeInfo>>::emplace_move(
            &self.nodes,
            node.p(),
            Ptr::to(&mut MaglevGraphLabellerNodeInfo {
                label: self.next_node_label,
                provenance: MaglevGraphLabellerProvenance { unit, bytecode_offset, position },
                line_number: -1,
            }),
        )
        .second
        {
            self.m().next_node_label = self.next_node_label.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn register_node_with_provenance(
        &self,
        node: Ptr<NodeBase>,
        provenance: Ptr<MaglevGraphLabellerProvenance>,
    ) {
        self.register_node_with_unit(node, provenance.unit, provenance.bytecode_offset, provenance.position);
    }

    #[inline]
    pub unsafe fn register_node(&self, node: Ptr<NodeBase>) {
        self.register_node_with_unit(node, Ptr::null(), BytecodeOffset::none(), SourcePosition::unknown());
    }

    #[inline]
    pub unsafe fn node_id(&self, node: Ptr<NodeBase>) -> i32 {
        raw_hash_map::<raw_hash_set_2<FlatHashMapPolicy<Ptr<NodeBase>, MaglevGraphLabellerNodeInfo>>>::index_flat_hash_map_policy::<Ptr<NodeBase>, MaglevGraphLabellerNodeInfo, Ptr<NodeBase>, RawHashSetIteratorNodeBaseNodeBase>(&self.nodes, node.p()).label
    }

    #[inline]
    pub unsafe fn get_node_provenance(&self, node: Ptr<NodeBase>) -> Ptr<MaglevGraphLabellerProvenance> {
        raw_hash_map::<raw_hash_set_2<FlatHashMapPolicy<Ptr<NodeBase>, MaglevGraphLabellerNodeInfo>>>::index_flat_hash_map_policy::<Ptr<NodeBase>, MaglevGraphLabellerNodeInfo, Ptr<NodeBase>, RawHashSetIteratorNodeBaseNodeBase>(&self.nodes, node.p()).provenance.p()
    }

    #[inline]
    pub unsafe fn set_node_line_number(&self, node: Ptr<NodeBase>, line_number: i32) {
        raw_hash_map::<raw_hash_set_2<FlatHashMapPolicy<Ptr<NodeBase>, MaglevGraphLabellerNodeInfo>>>::index_flat_hash_map_policy::<Ptr<NodeBase>, MaglevGraphLabellerNodeInfo, Ptr<NodeBase>, RawHashSetIteratorNodeBaseNodeBase>(&self.nodes, node.p()).m().line_number = line_number;
    }

    #[inline]
    pub unsafe fn max_node_id(&self) -> i32 { self.next_node_label.wrapping_sub(1) }

    #[inline]
    pub unsafe fn print_node_label(&self, os: Ptr<ostream>, mut node: Ptr<NodeBase>, has_regalloc_data: bool) {
        if !node.is_null() && node.is::<{ NodeBase::OPCODE_OF_VIRTUAL_OBJECT as u16 }>() {
            // VirtualObjects are unregisted nodes, since they are not attached to
            // the graph, but its inlined allocation is.
            let vo = (*node).cast::<VirtualObject>();
            print_str(print_str(os, c"VO{".p()).shl_u32(vo.id()), c"}:".p());
            node = vo.allocation().base.base.base.base.base.base.p();
        }
        let node_id_it = raw_hash_set_2::<FlatHashMapPolicy<Ptr<NodeBase>, MaglevGraphLabellerNodeInfo>>::find_mut::<
            Ptr<NodeBase>,
            map_slot_type<Ptr<NodeBase>, MaglevGraphLabellerNodeInfo>,
            HashEqHash<Ptr<NodeBase>>,
        >(&self.nodes, node.p());
        if eq_2(
            node_id_it.p(),
            Ptr::to(&mut raw_hash_set_2::<FlatHashMapPolicy<Ptr<NodeBase>, MaglevGraphLabellerNodeInfo>>::end_mut::<
                map_slot_type<Ptr<NodeBase>, MaglevGraphLabellerNodeInfo>,
            >(&self.nodes)),
        ) {
            print_str(print_str(os, c"<unregistered node ".p()).shl_void(node.cast()), c">".p());
            return;
        }
        if has_regalloc_data {
            print_str(print_str(os, c"v".p()).shl_u32(node.id()), c"/".p());
        }
        print_str(os, c"n".p()).shl_i32(node_id_it.arrow().second.label);
        if node.is::<{ NodeBase::OPCODE_OF_IDENTITY as u16 }>() {
            print_str(os, c":ID[".p());
            self.print_node_label(os, node.input(0).node().base.base.p(), has_regalloc_data);
            print_str(os, c"]".p());
        }
    }

    #[inline]
    pub unsafe fn print_input(&self, os: Ptr<ostream>, input: ConstInput, has_regalloc_data: bool) {
        self.print_node_label(os, input.node().base.base.p(), has_regalloc_data);
        if has_regalloc_data {
            print_instruction_operand(print_str(os, c":".p()), input.operand());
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
    unsafe fn destroy(this: *mut MaglevGraphLabellerScope) { MaglevGraphLabellerScope::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrintNode {
    pub node: Ptr<NodeBase>,
    pub has_regalloc_data: bool,
    /// This is used when tracing graph building, since targets might not exist
    /// yet.
    pub skip_targets: bool,
}

impl PrintNode {
    #[inline]
    pub unsafe fn new(node: Ptr<NodeBase>, has_regalloc_data: bool, skip_targets: bool) -> Self {
        Self { node, has_regalloc_data, skip_targets }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrintNodeLabel {
    pub node: Ptr<NodeBase>,
}

impl PrintNodeLabel {
    #[inline]
    pub unsafe fn new(node: Ptr<NodeBase>) -> Self { Self { node } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrintNodeBrief {
    pub node: Ptr<NodeBase>,
}

impl PrintNodeBrief {
    #[inline]
    pub unsafe fn new(node: Ptr<NodeBase>) -> Self { Self { node } }

    #[inline]
    pub unsafe fn print(&self, os: Ptr<ostream>) {
        PrintNodeLabel::new(self.node).print(os);
        print_str(print_str(print_str(os, c" (".p()), opcode_to_string(self.node.opcode())), c")".p());
    }
}

#[inline]
pub unsafe fn print_print_node(os: Ptr<ostream>, printer: Ptr<PrintNode>) -> Ptr<ostream> {
    printer.print(os);
    os
}

rt::forward!(Ptr<ostream> as OpShl<Ptr<PrintNode>>: op_shl(os: Self, printer: Ptr<PrintNode>) -> Self = print_print_node);

#[inline]
pub unsafe fn print_print_node_label(os: Ptr<ostream>, printer: Ptr<PrintNodeLabel>) -> Ptr<ostream> {
    printer.print(os);
    os
}

rt::forward!(Ptr<ostream> as OpShl<Ptr<PrintNodeLabel>>: op_shl(os: Self, printer: Ptr<PrintNodeLabel>) -> Self = print_print_node_label);

#[inline]
pub unsafe fn print_print_node_brief(os: Ptr<ostream>, printer: Ptr<PrintNodeBrief>) -> Ptr<ostream> {
    printer.print(os);
    os
}

rt::forward!(Ptr<ostream> as OpShl<Ptr<PrintNodeBrief>>: op_shl(os: Self, printer: Ptr<PrintNodeBrief>) -> Self = print_print_node_brief);

rt::thread_local! { pub static THREAD_GRAPH_LABELLER: Ptr<MaglevGraphLabeller>; }

impl MaglevGraphLabellerScope {
    pub unsafe fn construct(&self, graph_labeller: Ptr<MaglevGraphLabeller>) {
        rt::dcheck!((*THREAD_GRAPH_LABELLER.p()).is_null());
        rt::dcheck!(!graph_labeller.is_null());
        *THREAD_GRAPH_LABELLER.p().m() = graph_labeller;
    }

    pub unsafe fn destroy(&self) { *THREAD_GRAPH_LABELLER.p().m() = Ptr::null(); }
}

// DCHECK_NOT_NULL(thread_graph_labeller);
pub unsafe fn get_current_graph_labeller() -> Ptr<MaglevGraphLabeller> { *THREAD_GRAPH_LABELLER.p() }
