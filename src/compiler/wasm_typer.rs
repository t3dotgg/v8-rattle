// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/wasm-typer.cc, src/compiler/wasm-typer.h

use crate::lib::string::basic_string;
use crate::src::base::logging::V8_Fatal;
use crate::src::compiler::common_operator::TypeGuardTypeOf;
use crate::src::compiler::graph_reducer::{AdvancedReducer, AdvancedReducer_Editor, Reducer, Reduction};
use crate::src::compiler::machine_graph::MachineGraph;
use crate::src::compiler::node::Node;
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcode;
use crate::src::compiler::operator::{OpParameter, Operator, compiler_OpEqualTo_686cf, compiler_OpHash_b52b5};
use crate::src::compiler::simplified_operator::WasmFieldInfo;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turbofan_types::Type;
use crate::src::compiler::wasm_compiler_definitions::WasmTypeCheckConfig;
use crate::src::flags::flags::v8_flags;
use crate::src::utils::utils::PrintF;
use crate::src::wasm::struct_types::StructType;
use crate::src::wasm::value_type::{
    ValueTypeBase, kNullable, kWasmBottom, kWasmExternRef, kWasmNullRef, kWasmSharedNullRef, kWasmStringRef,
};
use crate::src::wasm::wasm_module::WasmModule;
use crate::src::wasm::wasm_subtyping::{
    EquivalentTypes_WasmModule_ptr, Intersection, IsSubtypeOf_ValueType_ValueType_WasmModule_ptr_WasmModule_p,
    ToNullSentinel, TypeInModule, Union,
};
use crate::src::zone::zone::Zone;

impl WasmTyper {
    pub unsafe fn ctor(
        this: *mut Self,
        editor: *mut AdvancedReducer_Editor,
        mcgraph: *mut MachineGraph,
        function_index: u32,
    ) {
        *(this as *mut AdvancedReducer) = AdvancedReducer::new(editor);
        (*this).base.base.vptr = &raw const WasmTyper_VTABLE.0.0.slots as *const rt::Table;
        (*this).function_index_ = function_index;
        (*this).graph_zone_ = TFGraph::zone(MachineGraph::graph(mcgraph));
    }
}

pub unsafe fn AllInputsTyped(node: *mut Node) -> bool {
    for i in 0..Operator::ValueInputCount(Node::op(node)) {
        if !NodeProperties::IsTyped(NodeProperties::GetValueInput(node, i)) {
            return false;
        }
    }
    true
}

impl WasmTyper {
    pub unsafe fn Reduce(this: *mut Self, node: *mut Node) -> Reduction {
        let mut computed_type = TypeInModule::new();
        match Node::opcode(node) {
            IrOpcode::kTypeGuard => {
                if !AllInputsTyped(node) {
                    return Reducer::NoChange();
                }
                let guarded_type = TypeGuardTypeOf(Node::op(node));
                if !guarded_type.IsWasm() {
                    return Reducer::NoChange();
                }
                let input_type = NodeProperties::GetType(NodeProperties::GetValueInput(node, 0));
                if !input_type.IsWasm() {
                    return Reducer::NoChange();
                }
                let guarded_wasm_type = Type::AsWasm(&raw const guarded_type);
                let input_wasm_type = Type::AsWasm(&raw const input_type);
                // Note: The intersection type might be bottom. In this case, we are in a
                // dead branch: Type this node as bottom and wait for the
                // WasmGCOperatorReducer to remove it.
                computed_type = Intersection(guarded_wasm_type.type_, input_wasm_type.type_, input_wasm_type.module);
            }
            IrOpcode::kWasmTypeCast | IrOpcode::kWasmTypeCastAbstract => {
                if !AllInputsTyped(node) {
                    return Reducer::NoChange();
                }
                let object_type = Type::AsWasm(&NodeProperties::GetType(NodeProperties::GetValueInput(node, 0)));
                let to_type = (*OpParameter::<
                    WasmTypeCheckConfig,
                    compiler_OpEqualTo_686cf<WasmTypeCheckConfig>,
                    compiler_OpHash_b52b5<WasmTypeCheckConfig>,
                >(Node::op(node)))
                .to;
                computed_type = Intersection(object_type.type_, to_type, object_type.module);
            }
            IrOpcode::kAssertNotNull => {
                if !AllInputsTyped(node) {
                    return Reducer::NoChange();
                }
                let object_type = Type::AsWasm(&NodeProperties::GetType(NodeProperties::GetValueInput(node, 0)));
                computed_type = TypeInModule::new_ValueType(object_type.type_.AsNonNull(), object_type.module);
            }
            IrOpcode::kPhi => 'switch: {
                if !AllInputsTyped(node) {
                    let is_loop_phi = Node::opcode(NodeProperties::GetControlInput(node, 0)) == IrOpcode::kLoop;
                    // For a merge phi, we need all inputs to be typed.
                    if !is_loop_phi {
                        return Reducer::NoChange();
                    }
                    // For a loop phi, we can forward the non-recursive-input type. We can
                    // recompute the type when the rest of the inputs' types are computed.
                    let non_recursive_input = NodeProperties::GetValueInput(node, 0);
                    if !NodeProperties::IsTyped(non_recursive_input)
                        || !NodeProperties::GetType(non_recursive_input).IsWasm()
                    {
                        return Reducer::NoChange();
                    }
                    computed_type = Type::AsWasm(&NodeProperties::GetType(non_recursive_input));
                    if (*v8_flags.p()).trace_wasm_typer.to_bool() {
                        {
                            rt::temp!(t_1, basic_string<i8>);
                            PrintF(
                                c"function: %d, loop phi node: %d, type: %s\n".as_ptr(),
                                rt::va!(
                                    (*this).function_index_,
                                    Node::id(node),
                                    <basic_string<i8>>::__Cr_c_str_const_e0295({
                                        ValueTypeBase::name(t_1.p(), &raw const computed_type.type_.base);
                                        t_1.live()
                                    })
                                ),
                            );
                        }
                    }
                    break 'switch;
                }
                let first_input_type = NodeProperties::GetType(NodeProperties::GetValueInput(node, 0));
                if !first_input_type.IsWasm() {
                    return Reducer::NoChange();
                }
                computed_type = Type::AsWasm(&raw const first_input_type);
                let mut i: i32 = 1;
                while i < Operator::ValueInputCount(Node::op(node)) {
                    let input = NodeProperties::GetValueInput(node, i);
                    let input_type = NodeProperties::GetType(input);
                    if !input_type.IsWasm() {
                        return Reducer::NoChange();
                    }
                    let wasm_type = Type::AsWasm(&raw const input_type);
                    if computed_type.type_.base.is_bottom() {
                        // We have not found a non-bottom branch yet.
                        computed_type = wasm_type;
                    } else if !wasm_type.type_.base.is_bottom() {
                        // We do not want union of types from unreachable branches.
                        computed_type = Union(computed_type.type_, wasm_type.type_, wasm_type.module);
                    }
                    i = i.wrapping_add(1);
                }
                if (*v8_flags.p()).trace_wasm_typer.to_bool() {
                    {
                        let mut t_5 = rt::room!(Type);
                        let mut t_6 = rt::room!(TypeInModule);
                        rt::temp!(t_2, basic_string<i8>);
                        let mut t_7 = rt::room!(Type);
                        let mut t_8 = rt::room!(TypeInModule);
                        rt::temp!(t_3, basic_string<i8>);
                        rt::temp!(t_4, basic_string<i8>);
                        PrintF(
                            c"function: %d, phi node: %d, input#: %d, input0:%d:%s, input1:%d:%s, type: %s\n".as_ptr(),
                            rt::va!(
                                (*this).function_index_,
                                Node::id(node),
                                Operator::ValueInputCount(Node::op(node)),
                                Node::id(Node::InputAt(node, 0)),
                                <basic_string<i8>>::__Cr_c_str_const_e0295({
                                    ValueTypeBase::name(t_2.p(), {
                                        t_5 = NodeProperties::GetType(Node::InputAt(node, 0));
                                        t_6 = Type::AsWasm(&raw const t_5);
                                        &raw const t_6.type_.base
                                    });
                                    t_2.live()
                                }),
                                Node::id(Node::InputAt(node, 1)),
                                if Operator::ValueInputCount(Node::op(node)) > 1 {
                                    ValueTypeBase::name(t_3.p(), {
                                        t_7 = NodeProperties::GetType(Node::InputAt(node, 1));
                                        t_8 = Type::AsWasm(&raw const t_7);
                                        &raw const t_8.type_.base
                                    });
                                    <basic_string<i8>>::__Cr_c_str_const_e0295(t_3.live())
                                } else {
                                    c"<control>".as_ptr()
                                },
                                <basic_string<i8>>::__Cr_c_str_const_e0295({
                                    ValueTypeBase::name(t_4.p(), &raw const computed_type.type_.base);
                                    t_4.live()
                                })
                            ),
                        );
                    }
                }
            }
            IrOpcode::kWasmArrayGet => 'switch: {
                let object = NodeProperties::GetValueInput(node, 0);
                // This can happen either because the object has not been typed yet, or
                // because it is an internal VM object (e.g. the instance).
                if !NodeProperties::IsTyped(object) {
                    return Reducer::NoChange();
                }
                let object_type = Type::AsWasm(&NodeProperties::GetType(object));
                // {is_uninhabited} can happen in unreachable branches.
                if object_type.type_.base.is_uninhabited()
                    || kWasmNullRef.base.op_eq(object_type.type_)
                    || kWasmSharedNullRef.base.op_eq(object_type.type_)
                {
                    computed_type = TypeInModule::new_ValueType(kWasmBottom.base.to_ValueType(), object_type.module);
                    break 'switch;
                }
                let ref_index = object_type.type_.ref_index();
                let type_from_object = *(*WasmModule::type_(object_type.module, ref_index)).array_type();
                computed_type =
                    TypeInModule::new_ValueType((*type_from_object).element_type().Unpacked(), object_type.module);
            }
            IrOpcode::kWasmStructGet => 'switch: {
                let object = NodeProperties::GetValueInput(node, 0);
                // This can happen because the object has not been typed yet.
                if !NodeProperties::IsTyped(object) {
                    return Reducer::NoChange();
                }
                let object_type = Type::AsWasm(&NodeProperties::GetType(object));
                // {is_uninhabited} can happen in unreachable branches.
                if object_type.type_.base.is_uninhabited()
                    || kWasmNullRef.base.op_eq(object_type.type_)
                    || kWasmSharedNullRef.base.op_eq(object_type.type_)
                {
                    computed_type = TypeInModule::new_ValueType(kWasmBottom.base.to_ValueType(), object_type.module);
                    break 'switch;
                }
                let info = *OpParameter::<
                    WasmFieldInfo,
                    compiler_OpEqualTo_686cf<WasmFieldInfo>,
                    compiler_OpHash_b52b5<WasmFieldInfo>,
                >(Node::op(node));
                let ref_index = object_type.type_.ref_index();
                let struct_type_from_object = *(*WasmModule::type_(object_type.module, ref_index)).struct_type();
                computed_type = TypeInModule::new_ValueType(
                    StructType::field(struct_type_from_object, info.field_index as u32).Unpacked(),
                    object_type.module,
                );
            }
            IrOpcode::kNull => {
                let from_node = Type::AsWasm(&NodeProperties::GetType(node));
                computed_type = TypeInModule::new_ValueType(ToNullSentinel(from_node), from_node.module);
            }
            _ => return Reducer::NoChange(),
        }
        if NodeProperties::IsTyped(node) && NodeProperties::GetType(node).IsWasm() {
            let current_type = Type::AsWasm(&NodeProperties::GetType(node));
            // Imported strings can have more precise types.
            if !(current_type.type_.base.is_bottom()
                || computed_type.type_.base.is_bottom()
                || IsSubtypeOf_ValueType_ValueType_WasmModule_ptr_WasmModule_p(
                    current_type.type_,
                    computed_type.type_,
                    current_type.module,
                    computed_type.module,
                )
                || IsSubtypeOf_ValueType_ValueType_WasmModule_ptr_WasmModule_p(
                    computed_type.type_,
                    current_type.type_,
                    computed_type.module,
                    current_type.module,
                )
                || (kWasmExternRef.base.op_eq(current_type.type_.AsNullable(kNullable))
                    && kWasmStringRef.base.op_eq(computed_type.type_.AsNullable(kNullable))))
            {
                {
                    rt::temp!(t_9, basic_string<i8>);
                    rt::temp!(t_10, basic_string<i8>);
                    V8_Fatal(
                        c"Error - Incompatible types. function: %d, node: %d:%s, input0:%d, current %s, computed %s\n"
                            .as_ptr(),
                        rt::va!(
                            (*this).function_index_,
                            Node::id(node),
                            Operator::mnemonic(Node::op(node)),
                            Node::id(Node::InputAt(node, 0)),
                            <basic_string<i8>>::__Cr_c_str_const_e0295({
                                ValueTypeBase::name(t_9.p(), &raw const current_type.type_.base);
                                t_9.live()
                            }),
                            <basic_string<i8>>::__Cr_c_str_const_e0295({
                                ValueTypeBase::name(t_10.p(), &raw const computed_type.type_.base);
                                t_10.live()
                            })
                        ),
                    )
                }
            }
            if EquivalentTypes_WasmModule_ptr(
                current_type.type_,
                computed_type.type_,
                current_type.module,
                computed_type.module,
            ) {
                return Reducer::NoChange();
            }
        }
        if (*v8_flags.p()).trace_wasm_typer.to_bool() {
            {
                let mut t_13 = rt::room!(Type);
                let mut t_14 = rt::room!(TypeInModule);
                rt::temp!(t_11, basic_string<i8>);
                rt::temp!(t_12, basic_string<i8>);
                PrintF(
                    c"function: %d, node: %d:%s, from: %s, to: %s\n".as_ptr(),
                    rt::va!(
                        (*this).function_index_,
                        Node::id(node),
                        Operator::mnemonic(Node::op(node)),
                        if NodeProperties::IsTyped(node) && NodeProperties::GetType(node).IsWasm() {
                            ValueTypeBase::name(t_11.p(), {
                                t_13 = NodeProperties::GetType(node);
                                t_14 = Type::AsWasm(&raw const t_13);
                                &raw const t_14.type_.base
                            });
                            <basic_string<i8>>::__Cr_c_str_const_e0295(t_11.live())
                        } else {
                            c"<untyped>".as_ptr()
                        },
                        <basic_string<i8>>::__Cr_c_str_const_e0295({
                            ValueTypeBase::name(t_12.p(), &raw const computed_type.type_.base);
                            t_12.live()
                        })
                    ),
                );
            }
        }
        NodeProperties::SetType(node, Type::Wasm(computed_type, (*this).graph_zone_));
        Reducer::Changed(node)
    }
}

/// Recomputes wasm-gc types along the graph to assign the narrowest possible
/// type to each node.
/// Specifically, struct field accesses, array element accesses, phis, type
/// casts, and type guards are retyped.
/// Types in loops are computed to a fixed point.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmTyper {
    pub base: AdvancedReducer,
    pub function_index_: u32,
    pub graph_zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmTyper_vtable {
    pub destroy: unsafe fn(*mut WasmTyper),
    pub delete: unsafe fn(*mut WasmTyper),
    pub reducer_name: unsafe fn(*const WasmTyper) -> *const i8,
    pub Finalize: unsafe fn(*mut WasmTyper),
    pub Reduce: unsafe fn(*mut WasmTyper, *mut Node) -> Reduction,
}

pub static WasmTyper_VTABLE: rt::Const<(rt::VTable<WasmTyper_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmTyper_vtable {
        destroy: WasmTyper::dtor,
        delete: |p0| unsafe {
            WasmTyper::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        reducer_name: WasmTyper::reducer_name,
        Finalize: |p0| unsafe { Reducer::Finalize(p0 as *mut Reducer) },
        Reduce: WasmTyper::Reduce,
    },
},));

impl WasmTyper {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { AdvancedReducer::dtor(this as *mut AdvancedReducer); }

    #[inline]
    pub unsafe fn reducer_name(this: *const Self) -> *const i8 { c"WasmTyper".as_ptr() }
}
