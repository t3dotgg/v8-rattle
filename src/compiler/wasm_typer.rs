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
use crate::src::compiler::operator::{OpEqualTo, OpHash, Operator, op_parameter};
use crate::src::compiler::simplified_operator::WasmFieldInfo;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turbofan_types::Type;
use crate::src::compiler::wasm_compiler_definitions::WasmTypeCheckConfig;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::utils::utils::printf;
use crate::src::wasm::struct_types::StructType;
use crate::src::wasm::value_type::{
    Nullability, ValueTypeBase, WASM_BOTTOM, WASM_EXTERN_REF, WASM_NULL_REF, WASM_SHARED_NULL_REF, WASM_STRING_REF,
};
use crate::src::wasm::wasm_module::WasmModule;
use crate::src::wasm::wasm_subtyping::{
    TypeInModule, equivalent_types_with_module2, intersection, is_subtype_of_value_type_with_super_module,
    to_null_sentinel, union_,
};
use crate::src::zone::zone::Zone;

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
    pub graph_zone: *mut Zone,
}

impl WasmTyper {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { AdvancedReducer::destroy(this as *mut AdvancedReducer); }

    #[inline]
    pub unsafe fn reducer_name(this: *const Self) -> *const i8 { c"WasmTyper".as_ptr() }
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
        destroy: WasmTyper::destroy,
        delete: |p0| unsafe {
            WasmTyper::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        reducer_name: WasmTyper::reducer_name,
        finalize: |p0| unsafe { Reducer::finalize(p0 as *mut Reducer) },
        reduce: WasmTyper::reduce,
    },
},));

impl WasmTyper {
    pub unsafe fn construct(
        this: *mut Self,
        editor: *mut AdvancedReducerEditor,
        mcgraph: *mut MachineGraph,
        function_index: u32,
    ) {
        *(this as *mut AdvancedReducer) = AdvancedReducer::new(editor);
        (*this).base.base.vptr = rt::table!(WASM_TYPER_VTABLE);
        (*this).function_index = function_index;
        (*this).graph_zone = TFGraph::zone(MachineGraph::graph(mcgraph));
    }
}

pub unsafe fn all_inputs_typed(node: *mut Node) -> bool {
    for i in 0..Operator::value_input_count(Node::op(node)) {
        if !NodeProperties::is_typed(NodeProperties::get_value_input(node, i)) {
            return false;
        }
    }
    true
}

impl WasmTyper {
    pub unsafe fn reduce(this: *mut Self, node: *mut Node) -> Reduction {
        let mut computed_type = TypeInModule::new();
        match Node::opcode(node) {
            IrOpcodeValue::TypeGuard => {
                if !all_inputs_typed(node) {
                    return Reducer::no_change();
                }
                let guarded_type = type_guard_type_of(Node::op(node));
                if !guarded_type.is_wasm() {
                    return Reducer::no_change();
                }
                let input_type = NodeProperties::get_type(NodeProperties::get_value_input(node, 0));
                if !input_type.is_wasm() {
                    return Reducer::no_change();
                }
                let guarded_wasm_type = Type::as_wasm(&raw const guarded_type);
                let input_wasm_type = Type::as_wasm(&raw const input_type);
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
                let object_type = Type::as_wasm(&NodeProperties::get_type(NodeProperties::get_value_input(node, 0)));
                let to_type =
                    (*op_parameter::<WasmTypeCheckConfig, OpEqualTo<WasmTypeCheckConfig>, OpHash<WasmTypeCheckConfig>>(
                        Node::op(node),
                    ))
                    .to;
                computed_type = intersection(object_type.type_, to_type, object_type.module);
            }
            IrOpcodeValue::AssertNotNull => {
                if !all_inputs_typed(node) {
                    return Reducer::no_change();
                }
                let object_type = Type::as_wasm(&NodeProperties::get_type(NodeProperties::get_value_input(node, 0)));
                computed_type = TypeInModule::with_type(object_type.type_.as_non_null(), object_type.module);
            }
            IrOpcodeValue::Phi => 'switch: {
                if !all_inputs_typed(node) {
                    let is_loop_phi =
                        matches!(Node::opcode(NodeProperties::get_control_input(node, 0)), IrOpcodeValue::Loop);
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
                    computed_type = Type::as_wasm(&NodeProperties::get_type(non_recursive_input));
                    if V8_FLAGS.trace_wasm_typer.to_value() {
                        {
                            rt::temp!(t, string);
                            printf(
                                c"function: %d, loop phi node: %d, type: %s\n".as_ptr(),
                                rt::va!(
                                    (*this).function_index,
                                    Node::id(node),
                                    string::c_str_i8({
                                        ValueTypeBase::name(t.p(), &raw const computed_type.type_.base);
                                        t.live()
                                    })
                                ),
                            );
                        }
                    }
                    break 'switch;
                }
                let first_input_type = NodeProperties::get_type(NodeProperties::get_value_input(node, 0));
                if !first_input_type.is_wasm() {
                    return Reducer::no_change();
                }
                computed_type = Type::as_wasm(&raw const first_input_type);
                let mut i: i32 = 1;
                while i < Operator::value_input_count(Node::op(node)) {
                    let input = NodeProperties::get_value_input(node, i);
                    let input_type = NodeProperties::get_type(input);
                    if !input_type.is_wasm() {
                        return Reducer::no_change();
                    }
                    let wasm_type = Type::as_wasm(&raw const input_type);
                    if computed_type.type_.base.is_bottom() {
                        // We have not found a non-bottom branch yet.
                        computed_type = wasm_type;
                    } else if !wasm_type.type_.base.is_bottom() {
                        // We do not want union of types from unreachable branches.
                        rt::dcheck!(computed_type.module == wasm_type.module);
                        computed_type = union_(computed_type.type_, wasm_type.type_, wasm_type.module);
                    }
                    i += 1;
                }
                if V8_FLAGS.trace_wasm_typer.to_value() {
                    {
                        let mut t = rt::room!(Type);
                        let mut t_5 = rt::room!(TypeInModule);
                        rt::temp!(t_2, string);
                        let mut t_6 = rt::room!(Type);
                        let mut t_7 = rt::room!(TypeInModule);
                        rt::temp!(t_3, string);
                        rt::temp!(t_4, string);
                        printf(
                            c"function: %d, phi node: %d, input#: %d, input0:%d:%s, input1:%d:%s, type: %s\n".as_ptr(),
                            rt::va!(
                                (*this).function_index,
                                Node::id(node),
                                Operator::value_input_count(Node::op(node)),
                                Node::id(Node::input_at(node, 0)),
                                string::c_str_i8({
                                    ValueTypeBase::name(t_2.p(), {
                                        t = NodeProperties::get_type(Node::input_at(node, 0));
                                        t_5 = Type::as_wasm(&raw const t);
                                        &raw const t_5.type_.base
                                    });
                                    t_2.live()
                                }),
                                Node::id(Node::input_at(node, 1)),
                                if Operator::value_input_count(Node::op(node)) > 1 {
                                    ValueTypeBase::name(t_3.p(), {
                                        t_6 = NodeProperties::get_type(Node::input_at(node, 1));
                                        t_7 = Type::as_wasm(&raw const t_6);
                                        &raw const t_7.type_.base
                                    });
                                    string::c_str_i8(t_3.live())
                                } else {
                                    c"<control>".as_ptr()
                                },
                                string::c_str_i8({
                                    ValueTypeBase::name(t_4.p(), &raw const computed_type.type_.base);
                                    t_4.live()
                                })
                            ),
                        );
                    }
                }
            }
            IrOpcodeValue::WasmArrayGet => 'switch: {
                let object = NodeProperties::get_value_input(node, 0);
                // This can happen either because the object has not been typed yet, or
                // because it is an internal VM object (e.g. the instance).
                if !NodeProperties::is_typed(object) {
                    return Reducer::no_change();
                }
                let object_type = Type::as_wasm(&NodeProperties::get_type(object));
                // {is_uninhabited} can happen in unreachable branches.
                if object_type.type_.base.is_uninhabited()
                    || WASM_NULL_REF.base.eq(object_type.type_)
                    || WASM_SHARED_NULL_REF.base.eq(object_type.type_)
                {
                    computed_type = TypeInModule::with_type(WASM_BOTTOM.base.to_value_type(), object_type.module);
                    break 'switch;
                }
                let ref_index = object_type.type_.ref_index();
                rt::dcheck!(WasmModule::has_array(object_type.module, ref_index));
                let type_from_object = *(*WasmModule::type_(object_type.module, ref_index)).array_type();
                computed_type =
                    TypeInModule::with_type((*type_from_object).element_type().unpacked(), object_type.module);
            }
            IrOpcodeValue::WasmStructGet => 'switch: {
                let object = NodeProperties::get_value_input(node, 0);
                // This can happen because the object has not been typed yet.
                if !NodeProperties::is_typed(object) {
                    return Reducer::no_change();
                }
                let object_type = Type::as_wasm(&NodeProperties::get_type(object));
                // {is_uninhabited} can happen in unreachable branches.
                if object_type.type_.base.is_uninhabited()
                    || WASM_NULL_REF.base.eq(object_type.type_)
                    || WASM_SHARED_NULL_REF.base.eq(object_type.type_)
                {
                    computed_type = TypeInModule::with_type(WASM_BOTTOM.base.to_value_type(), object_type.module);
                    break 'switch;
                }
                let info =
                    *op_parameter::<WasmFieldInfo, OpEqualTo<WasmFieldInfo>, OpHash<WasmFieldInfo>>(Node::op(node));
                let ref_index = object_type.type_.ref_index();
                rt::dcheck!(WasmModule::has_struct(object_type.module, ref_index));
                let struct_type_from_object = *(*WasmModule::type_(object_type.module, ref_index)).struct_type();
                computed_type = TypeInModule::with_type(
                    StructType::field(struct_type_from_object, info.field_index as u32).unpacked(),
                    object_type.module,
                );
            }
            IrOpcodeValue::Null => {
                let from_node = Type::as_wasm(&NodeProperties::get_type(node));
                computed_type = TypeInModule::with_type(to_null_sentinel(from_node), from_node.module);
            }
            _ => return Reducer::no_change(),
        }
        if NodeProperties::is_typed(node) && NodeProperties::get_type(node).is_wasm() {
            let current_type = Type::as_wasm(&NodeProperties::get_type(node));
            // Imported strings can have more precise types.
            if !(current_type.type_.base.is_bottom()
                || computed_type.type_.base.is_bottom()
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
                || (WASM_EXTERN_REF.base.eq(current_type.type_.as_nullable(Nullability::Nullable))
                    && WASM_STRING_REF.base.eq(computed_type.type_.as_nullable(Nullability::Nullable))))
            {
                {
                    rt::temp!(t, string);
                    rt::temp!(t_2, string);
                    v8_fatal(
                        c"Error - Incompatible types. function: %d, node: %d:%s, input0:%d, current %s, computed %s\n"
                            .as_ptr(),
                        rt::va!(
                            (*this).function_index,
                            Node::id(node),
                            Operator::mnemonic(Node::op(node)),
                            Node::id(Node::input_at(node, 0)),
                            string::c_str_i8({
                                ValueTypeBase::name(t.p(), &raw const current_type.type_.base);
                                t.live()
                            }),
                            string::c_str_i8({
                                ValueTypeBase::name(t_2.p(), &raw const computed_type.type_.base);
                                t_2.live()
                            })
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
            {
                let mut t = rt::room!(Type);
                let mut t_2 = rt::room!(TypeInModule);
                rt::temp!(t_3, string);
                rt::temp!(t_4, string);
                printf(
                    c"function: %d, node: %d:%s, from: %s, to: %s\n".as_ptr(),
                    rt::va!(
                        (*this).function_index,
                        Node::id(node),
                        Operator::mnemonic(Node::op(node)),
                        if NodeProperties::is_typed(node) && NodeProperties::get_type(node).is_wasm() {
                            ValueTypeBase::name(t_3.p(), {
                                t = NodeProperties::get_type(node);
                                t_2 = Type::as_wasm(&raw const t);
                                &raw const t_2.type_.base
                            });
                            string::c_str_i8(t_3.live())
                        } else {
                            c"<untyped>".as_ptr()
                        },
                        string::c_str_i8({
                            ValueTypeBase::name(t_4.p(), &raw const computed_type.type_.base);
                            t_4.live()
                        })
                    ),
                );
            }
        }
        NodeProperties::set_type(node, Type::wasm(computed_type, (*this).graph_zone));
        Reducer::changed(node)
    }
}
