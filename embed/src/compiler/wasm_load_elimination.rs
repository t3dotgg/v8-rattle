// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/wasm-load-elimination.cc, src/compiler/wasm-load-elimination.h
// What libv8.so has in another form than src/compiler/wasm_load_elimination.rs, or alone.

use super::*;
use crate::lib::tuple::TupleNode;

impl WasmLoadElimination {
    /// Returns the replacement value and effect for a load given an initial value
    /// node, after optional {type_guard}ing and i8/i16 adaptation to i32. Returns
    /// {dead(), dead()} if the types prove the load is unreachable, or
    /// {nullptr, nullptr} if replacement must be skipped.
    pub unsafe fn truncate_and_extend_or_type(
        this: *mut Self,
        value: *mut Node,
        effect: *mut Node,
        control: *mut Node,
        field_type: ValueType,
        is_signed: bool,
    ) -> TupleNode {
        if matches!(Node::opcode(value), IrOpcodeValue::Dead) || matches!(Node::opcode(value), IrOpcodeValue::DeadValue)
        {
            return TupleNode::new_0(Self::dead(this), Self::dead(this));
        }
        // The value might be untyped or have a non-Wasm type (e.g. Type::None() from
        // DeadCodeElimination, or a JS node in case of Wasm inlined into JS). Without
        // a concrete Wasm type we cannot verify representation compatibility.
        if !NodeProperties::is_typed(value) {
            return TupleNode::new_0_mutrtcvoid(&mut ptr::null_mut::<rt::c_void>(), &mut ptr::null_mut::<rt::c_void>());
        }
        let value_type = NodeProperties::get_type(value);
        if !value_type.is_wasm() {
            return TupleNode::new_0_mutrtcvoid(&mut ptr::null_mut::<rt::c_void>(), &mut ptr::null_mut::<rt::c_void>());
        }
        let node_type = Type::as_wasm(&raw const value_type);
        if node_type.type_.base.is_top() {
            return TupleNode::new_0_mutrtcvoid(&mut ptr::null_mut::<rt::c_void>(), &mut ptr::null_mut::<rt::c_void>());
        }
        let unpacked_field_type = field_type.unpacked();
        if node_type.type_.base.is_uninhabited()
            || types_unrelated_value_type(node_type.type_, unpacked_field_type, node_type.module)
        {
            // Uninhabited or unrelated types can occur as a result of unreachable code.
            // Example: Storing a value x of type A in a struct, then casting the struct
            // to a different struct type to then load type B from the same offset
            // results in trying to replace the load with value x.
            return TupleNode::new_0(Self::dead(this), Self::dead(this));
        }
        if WASM_I8.eq(field_type) || WASM_I16.eq(field_type) {
            let ret_: *mut Node = if is_signed {
                let shift: i32 = 32 - 8 * field_type.base.value_kind_size() as i32;
                TFGraph::new_node_with_2_nodes(
                    Self::graph(this),
                    MachineOperatorBuilder::word32_sar(Self::machine(this)),
                    TFGraph::new_node_with_2_nodes(
                        Self::graph(this),
                        MachineOperatorBuilder::word32_shl(Self::machine(this)),
                        value,
                        MachineGraph::int32_constant(Self::jsgraph(this) as *mut MachineGraph, shift),
                    ),
                    MachineGraph::int32_constant(Self::jsgraph(this) as *mut MachineGraph, shift),
                )
            } else {
                let mask: i32 =
                    1i32.wrapping_shl((8 * field_type.base.value_kind_size() as i32) as u32).wrapping_sub(1);
                TFGraph::new_node_with_2_nodes(
                    Self::graph(this),
                    MachineOperatorBuilder::word32_and(Self::machine(this)),
                    value,
                    MachineGraph::int32_constant(Self::jsgraph(this) as *mut MachineGraph, mask),
                )
            };
            NodeProperties::set_type(ret_, value_type);
            return TupleNode::new_0(ret_, effect);
        }
        if !is_subtype_of_value_type(node_type.type_, field_type, node_type.module) {
            let type_ =
                Type::wasm(TypeInModule::with_type(field_type, node_type.module), TFGraph::zone(Self::graph(this)));
            let ret_ = TFGraph::new_node_with_3_nodes(
                Self::graph(this),
                CommonOperatorBuilder::type_guard(Self::common(this), type_),
                value,
                effect,
                control,
            );
            NodeProperties::set_type(ret_, type_);
            return TupleNode::new_0(ret_, ret_);
        }
        TupleNode::new_0(value, effect)
    }
}
