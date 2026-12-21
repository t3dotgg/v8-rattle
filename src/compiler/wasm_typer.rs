// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/wasm-typer.cc, src/compiler/wasm-typer.h

use std::ptr;
use crate::lib::string::string;
use crate::src::base::logging::v8_fatal;
use crate::src::compiler::common_operator::type_guard_type_of;
use crate::src::compiler::graph_reducer::{AdvancedReducer, AdvancedReducerEditor, Reducer, Reduction};
use crate::src::compiler::machine_graph::MachineGraph;
use crate::src::compiler::node::Node;
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::operator::{OpEqualTo, OpHash, op_parameter};
use crate::src::compiler::simplified_operator::WasmFieldInfo;
use crate::src::compiler::turbofan_types::Type;
use crate::src::compiler::wasm_compiler_definitions::WasmTypeCheckConfig;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::utils::utils::printf;
use crate::src::wasm::value_type::{
    Nullability, WASM_BOTTOM, WASM_EXTERN_REF, WASM_NULL_REF, WASM_SHARED_NULL_REF, WASM_STRING_REF,
};
use crate::src::wasm::wasm_subtyping::{
    TypeInModule, equivalent_types_with_module2, intersection, is_subtype_of_value_type_with_super_module,
    to_null_sentinel, union_,
};
use crate::src::zone::zone::Zone;
use rt::{Place as _, Ptr, Text as _};

/// Recomputes wasm-gc types along the graph to assign the narrowest possible
/// type to each node.
/// Specifically, struct field accesses, array element accesses, phis, type
/// casts, and type guards are retyped.
/// Types in loops are computed to a fixed point.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmTyper {
    pub base: AdvancedReducer,
    pub function_index: u32,
    pub graph_zone: Ptr<Zone>,
}

rt::derives!(WasmTyper, base: AdvancedReducer);

impl WasmTyper {
    #[inline]
    pub unsafe fn destroy(&self) { AdvancedReducer::destroy(self); }

    #[inline]
    pub unsafe fn reducer_name(&self) -> Ptr<i8> { c"WasmTyper".p() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmTyperVtable {
    pub destroy: unsafe fn(*mut WasmTyper),
    pub delete: unsafe fn(*mut WasmTyper),
    pub reducer_name: unsafe fn(*const WasmTyper) -> *const i8,
    pub finalize: unsafe fn(*mut WasmTyper),
    pub reduce: unsafe fn(*mut WasmTyper, *mut Node) -> Reduction,
}

pub static WASM_TYPER_VTABLE: rt::Const<(rt::VTable<WasmTyperVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WasmTyperVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        reducer_name: |p0| unsafe { (*p0).reducer_name().raw() as *const i8 },
        finalize: |p0| unsafe { Ptr::new(p0 as *mut Reducer).finalize() },
        reduce: |p0, p1| unsafe { (*p0).reduce(Ptr::new(p1)) },
    },
},));

impl WasmTyper {
    pub unsafe fn construct(
        &self,
        editor: Ptr<AdvancedReducerEditor>,
        mcgraph: Ptr<MachineGraph>,
        function_index: u32,
    ) {
        *self.p().cast::<AdvancedReducer>().m() = AdvancedReducer::new(editor);
        self.m().vptr = Ptr::new(rt::table!(WASM_TYPER_VTABLE));
        self.m().function_index = function_index;
        self.m().graph_zone = mcgraph.graph().zone();
    }
}

pub unsafe fn all_inputs_typed(node: Ptr<Node>) -> bool {
    for i in 0..node.op().value_input_count() {
        if !NodeProperties::is_typed(NodeProperties::get_value_input(node, i)) {
            return false;
        }
    }
    true
}

impl WasmTyper {
    pub unsafe fn reduce(&self, node: Ptr<Node>) -> Reduction {
        let mut computed_type = TypeInModule::new();
        match node.opcode() {
            IrOpcodeValue::TypeGuard => {
                if !all_inputs_typed(node) {
                    return Reducer::no_change();
                }
                let guarded_type = type_guard_type_of(node.op());
                if !guarded_type.is_wasm() {
                    return Reducer::no_change();
                }
                let input_type = NodeProperties::get_type(NodeProperties::get_value_input(node, 0));
                if !input_type.is_wasm() {
                    return Reducer::no_change();
                }
                let guarded_wasm_type = guarded_type.as_wasm();
                let input_wasm_type = input_type.as_wasm();
                // Note: The intersection type might be bottom. In this case, we are in a
                // dead branch: Type this node as bottom and wait for the
                // WasmGCOperatorReducer to remove it.
                rt::dcheck!(guarded_wasm_type.module == input_wasm_type.module);
                computed_type = intersection(guarded_wasm_type.type_, input_wasm_type.type_, input_wasm_type.module);
            }
            IrOpcodeValue::WasmTypeCast | IrOpcodeValue::WasmTypeCastAbstract => {
                if !all_inputs_typed(node) {
                    return Reducer::no_change();
                }
                let object_type = NodeProperties::get_type(NodeProperties::get_value_input(node, 0)).as_wasm();
                let to_type =
                    op_parameter::<WasmTypeCheckConfig, OpEqualTo<WasmTypeCheckConfig>, OpHash<WasmTypeCheckConfig>>(
                        node.op(),
                    )
                    .to;
                computed_type = intersection(object_type.type_, to_type, object_type.module);
            }
            IrOpcodeValue::AssertNotNull => {
                if !all_inputs_typed(node) {
                    return Reducer::no_change();
                }
                let object_type = NodeProperties::get_type(NodeProperties::get_value_input(node, 0)).as_wasm();
                computed_type = TypeInModule::with_type(object_type.type_.as_non_null(), object_type.module);
            }
            IrOpcodeValue::Phi => 'switch: {
                if !all_inputs_typed(node) {
                    let is_loop_phi =
                        matches!(NodeProperties::get_control_input(node, 0).opcode(), IrOpcodeValue::Loop);
                    // For a merge phi, we need all inputs to be typed.
                    if !is_loop_phi {
                        return Reducer::no_change();
                    }
                    // For a loop phi, we can forward the non-recursive-input type. We can
                    // recompute the type when the rest of the inputs' types are computed.
                    let non_recursive_input = NodeProperties::get_value_input(node, 0);
                    if !NodeProperties::is_typed(non_recursive_input)
                        || !NodeProperties::get_type(non_recursive_input).is_wasm()
                    {
                        return Reducer::no_change();
                    }
                    computed_type = NodeProperties::get_type(non_recursive_input).as_wasm();
                    if V8_FLAGS.trace_wasm_typer.to_value() {
                        let function_index = self.function_index;
                        let a = node.id();
                        rt::temp!(t, string);
                        computed_type.type_.name(t.p());
                        printf(
                            c"function: %d, loop phi node: %d, type: %s\n".p(),
                            rt::va!(function_index, a, t.live().c_str()),
                        );
                    }
                    break 'switch;
                }
                let first_input_type = NodeProperties::get_type(NodeProperties::get_value_input(node, 0));
                if !first_input_type.is_wasm() {
                    return Reducer::no_change();
                }
                computed_type = first_input_type.as_wasm();
                let mut i: i32 = 1;
                while i < node.op().value_input_count() {
                    let input = NodeProperties::get_value_input(node, i);
                    let input_type = NodeProperties::get_type(input);
                    if !input_type.is_wasm() {
                        return Reducer::no_change();
                    }
                    let wasm_type = input_type.as_wasm();
                    if computed_type.type_.is_bottom() {
                        // We have not found a non-bottom branch yet.
                        computed_type = wasm_type;
                    } else if !wasm_type.type_.is_bottom() {
                        // We do not want union of types from unreachable branches.
                        rt::dcheck!(computed_type.module == wasm_type.module);
                        computed_type = union_(computed_type.type_, wasm_type.type_, wasm_type.module);
                    }
                    i += 1;
                }
                if V8_FLAGS.trace_wasm_typer.to_value() {
                    rt::temp!(t, string);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, string);
                    printf(
                        c"function: %d, phi node: %d, input#: %d, input0:%d:%s, input1:%d:%s, type: %s\n".p(),
                        rt::va!(
                            self.function_index,
                            node.id(),
                            node.op().value_input_count(),
                            node.input_at(0).id(),
                            ({
                                NodeProperties::get_type(node.input_at(0)).as_wasm().type_.name(t.p());
                                t.live()
                            })
                            .c_str(),
                            node.input_at(1).id(),
                            if node.op().value_input_count() > 1 {
                                NodeProperties::get_type(node.input_at(1)).as_wasm().type_.name(t_2.p());
                                t_2.live().c_str()
                            } else {
                                c"<control>".p()
                            },
                            ({
                                computed_type.type_.name(t_3.p());
                                t_3.live()
                            })
                            .c_str()
                        ),
                    );
                }
            }
            IrOpcodeValue::WasmArrayGet => 'switch: {
                let object = NodeProperties::get_value_input(node, 0);
                // This can happen either because the object has not been typed yet, or
                // because it is an internal VM object (e.g. the instance).
                if !NodeProperties::is_typed(object) {
                    return Reducer::no_change();
                }
                let object_type = NodeProperties::get_type(object).as_wasm();
                // {is_uninhabited} can happen in unreachable branches.
                if object_type.type_.is_uninhabited()
                    || WASM_NULL_REF.eq(object_type.type_)
                    || WASM_SHARED_NULL_REF.eq(object_type.type_)
                {
                    computed_type = TypeInModule::with_type(WASM_BOTTOM.to_value_type(), object_type.module);
                    break 'switch;
                }
                let ref_index = object_type.type_.ref_index();
                rt::dcheck!(object_type.module.has_array(ref_index));
                let type_from_object = *object_type.module.type_(ref_index).array_type();
                computed_type = TypeInModule::with_type(type_from_object.element_type().unpacked(), object_type.module);
            }
            IrOpcodeValue::WasmStructGet => 'switch: {
                let object = NodeProperties::get_value_input(node, 0);
                // This can happen because the object has not been typed yet.
                if !NodeProperties::is_typed(object) {
                    return Reducer::no_change();
                }
                let object_type = NodeProperties::get_type(object).as_wasm();
                // {is_uninhabited} can happen in unreachable branches.
                if object_type.type_.is_uninhabited()
                    || WASM_NULL_REF.eq(object_type.type_)
                    || WASM_SHARED_NULL_REF.eq(object_type.type_)
                {
                    computed_type = TypeInModule::with_type(WASM_BOTTOM.to_value_type(), object_type.module);
                    break 'switch;
                }
                let info = *op_parameter::<WasmFieldInfo, OpEqualTo<WasmFieldInfo>, OpHash<WasmFieldInfo>>(node.op());
                let ref_index = object_type.type_.ref_index();
                rt::dcheck!(object_type.module.has_struct(ref_index));
                let struct_type_from_object = *object_type.module.type_(ref_index).struct_type();
                computed_type = TypeInModule::with_type(
                    struct_type_from_object.field(info.field_index as u32).unpacked(),
                    object_type.module,
                );
            }
            IrOpcodeValue::Null => {
                let from_node = NodeProperties::get_type(node).as_wasm();
                computed_type = TypeInModule::with_type(to_null_sentinel(from_node), from_node.module);
            }
            _ => return Reducer::no_change(),
        }
        if NodeProperties::is_typed(node) && NodeProperties::get_type(node).is_wasm() {
            let current_type = NodeProperties::get_type(node).as_wasm();
            // Imported strings can have more precise types.
            if !(current_type.type_.is_bottom()
                || computed_type.type_.is_bottom()
                || is_subtype_of_value_type_with_super_module(
                    current_type.type_,
                    computed_type.type_,
                    current_type.module,
                    computed_type.module,
                )
                || is_subtype_of_value_type_with_super_module(
                    computed_type.type_,
                    current_type.type_,
                    computed_type.module,
                    current_type.module,
                )
                || (WASM_EXTERN_REF.eq(current_type.type_.as_nullable(Nullability::Nullable))
                    && WASM_STRING_REF.eq(computed_type.type_.as_nullable(Nullability::Nullable))))
            {
                {
                    rt::temp!(t, string);
                    rt::temp!(t_2, string);
                    v8_fatal(
                        c"Error - Incompatible types. function: %d, node: %d:%s, input0:%d, current %s, computed %s\n"
                            .p(),
                        rt::va!(
                            self.function_index,
                            node.id(),
                            node.op().mnemonic(),
                            node.input_at(0).id(),
                            ({
                                current_type.type_.name(t.p());
                                t.live()
                            })
                            .c_str(),
                            ({
                                computed_type.type_.name(t_2.p());
                                t_2.live()
                            })
                            .c_str()
                        ),
                    )
                }
            }
            if equivalent_types_with_module2(
                current_type.type_,
                computed_type.type_,
                current_type.module,
                computed_type.module,
            ) {
                return Reducer::no_change();
            }
        }
        if V8_FLAGS.trace_wasm_typer.to_value() {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            printf(
                c"function: %d, node: %d:%s, from: %s, to: %s\n".p(),
                rt::va!(
                    self.function_index,
                    node.id(),
                    node.op().mnemonic(),
                    if NodeProperties::is_typed(node) && NodeProperties::get_type(node).is_wasm() {
                        NodeProperties::get_type(node).as_wasm().type_.name(t.p());
                        t.live().c_str()
                    } else {
                        c"<untyped>".p()
                    },
                    ({
                        computed_type.type_.name(t_2.p());
                        t_2.live()
                    })
                    .c_str()
                ),
            );
        }
        NodeProperties::set_type(node, Type::wasm(computed_type, self.graph_zone));
        Reducer::changed(node)
    }
}
