// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/wasm-gc-operator-reducer.cc, src/compiler/wasm-gc-operator-reducer.h

use std::ptr;
use crate::src::compiler::common_operator::{CommonOperatorBuilder, trap_id, type_guard_type_of};
use crate::src::compiler::compiler_source_position_table::SourcePositionTable;
use crate::src::compiler::control_path_state::{
    AdvancedReducerWithControlPathState, ControlPathState, Eq, IsSet, Ne, New, NodeUniqueness,
};
use crate::src::compiler::graph_assembler::GraphAssembler;
use crate::src::compiler::graph_reducer::{AdvancedReducer, AdvancedReducerEditor, Reducer, Reduction};
use crate::src::compiler::machine_graph::MachineGraph;
use crate::src::compiler::node::{InputsConstIterator, Node};
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::operator::{OpEqualTo, OpHash, Operator, op_parameter};
use crate::src::compiler::simplified_operator::{SimplifiedOperatorBuilder, WasmFieldInfo};
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turbofan_types::Type;
use crate::src::compiler::wasm_compiler_definitions::{CheckForNull, WasmTypeCheckConfig};
use crate::src::compiler::wasm_graph_assembler::WasmGraphAssembler;
use crate::src::wasm::wasm_subtyping;
use crate::src::wasm::value_type::{Nullability, ValueType, WASM_ANY_REF, WASM_EXTERN_REF, WASM_I32, WASM_VOID};
use crate::src::wasm::wasm_module::WasmModule;
use crate::src::wasm::wasm_subtyping::{TypeInModule, heap_types_unrelated, is_heap_subtype_of, to_null_sentinel};
use crate::src::zone::zone::Zone;
#[cfg(feature = "dchecks")]
use crate::{src::common::globals::NO_SOURCE_POSITION};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeWithType {
    pub node: *mut Node,
    pub type_: TypeInModule,
}

impl NodeWithType {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { node: ptr::null_mut(), type_: TypeInModule::with_type(WASM_VOID.base.to_value_type(), ptr::null()) }
    }

    #[inline]
    pub unsafe fn with_node(node: *mut Node, type_: TypeInModule) -> Self { Self { node, type_ } }

    #[inline]
    pub unsafe fn eq(this: *const Self, other: *const Self) -> bool {
        (*this).node == (*other).node && (*this).type_.eq((*other).type_)
    }

    #[inline]
    pub unsafe fn ne(this: *const Self, other: *const Self) -> bool { !Self::eq(this, other) }

    #[inline]
    pub unsafe fn is_set(this: *mut Self) -> bool { !(*this).node.is_null() }
}

rt::forward!(NodeWithType as New: new() -> Self = Self::new);
rt::forward!(NodeWithType as Eq: eq(this: *const Self, other: *const Self) -> bool = Self::eq);
rt::forward!(NodeWithType as Ne: ne(this: *const Self, other: *const Self) -> bool = Self::ne);
rt::forward!(NodeWithType as IsSet: is_set(this: *mut Self) -> bool = Self::is_set);

/// This class optimizes away wasm-gc type checks and casts. Two types of
/// information are used:
/// - Types already marked on graph nodes.
/// - Path-dependent type information that is inferred when a type check is used
///   as a branch condition.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCOperatorReducer {
    pub base: AdvancedReducerWithControlPathState<NodeWithType, { NodeUniqueness::MultipleInstances as u32 }>,
    pub mcgraph: *mut MachineGraph,
    pub gasm: WasmGraphAssembler,
    pub module: *const WasmModule,
    pub source_position_table: *mut SourcePositionTable,
}

impl WasmGCOperatorReducer {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WasmGraphAssembler::destroy(&raw mut (*this).gasm);
        AdvancedReducerWithControlPathState::<NodeWithType, { NodeUniqueness::MultipleInstances as u32 }>::destroy(
            this as *mut AdvancedReducerWithControlPathState<
                NodeWithType,
                { NodeUniqueness::MultipleInstances as u32 },
            >,
        );
    }

    #[inline]
    pub unsafe fn reducer_name(this: *const Self) -> *const i8 { c"WasmGCOperatorReducer".as_ptr() }

    #[inline]
    pub unsafe fn graph(this: *mut Self) -> *mut TFGraph { MachineGraph::graph((*this).mcgraph) }

    #[inline]
    pub unsafe fn common(this: *mut Self) -> *mut CommonOperatorBuilder { MachineGraph::common((*this).mcgraph) }

    #[inline]
    pub unsafe fn simplified(this: *mut Self) -> *mut SimplifiedOperatorBuilder {
        WasmGraphAssembler::simplified(&raw mut (*this).gasm)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCOperatorReducerVtable {
    pub destroy: unsafe fn(*mut WasmGCOperatorReducer),
    pub delete: unsafe fn(*mut WasmGCOperatorReducer),
    pub reducer_name: unsafe fn(*const WasmGCOperatorReducer) -> *const i8,
    pub finalize: unsafe fn(*mut WasmGCOperatorReducer),
    pub reduce: unsafe fn(*mut WasmGCOperatorReducer, *mut Node) -> Reduction,
}

impl rt::Destroy for WasmGCOperatorReducer {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmGCOperatorReducer) { WasmGCOperatorReducer::destroy(this) }
}

pub static WASM_GC_OPERATOR_REDUCER_VTABLE: rt::Const<(rt::VTable<WasmGCOperatorReducerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: WasmGCOperatorReducerVtable {
            destroy: WasmGCOperatorReducer::destroy,
            delete: |p0| unsafe {
                WasmGCOperatorReducer::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            reducer_name: WasmGCOperatorReducer::reducer_name,
            finalize: |p0| unsafe { Reducer::finalize(p0 as *mut Reducer) },
            reduce: WasmGCOperatorReducer::reduce,
        },
    },));

impl WasmGCOperatorReducer {
    pub unsafe fn construct(
        this: *mut Self,
        editor: *mut AdvancedReducerEditor,
        temp_zone_: *mut Zone,
        mcgraph: *mut MachineGraph,
        module: *const WasmModule,
        source_position_table: *mut SourcePositionTable,
    ) {
        *(this as *mut AdvancedReducerWithControlPathState<
            NodeWithType,
            { NodeUniqueness::MultipleInstances as u32 },
        >) = AdvancedReducerWithControlPathState::<NodeWithType, { NodeUniqueness::MultipleInstances as u32 }>::new(
            editor,
            temp_zone_,
            MachineGraph::graph(mcgraph),
        );
        *(this as *mut *const rt::Table) = rt::table!(WASM_GC_OPERATOR_REDUCER_VTABLE);
        (*this).mcgraph = mcgraph;
        WasmGraphAssembler::construct(&raw mut (*this).gasm, mcgraph, MachineGraph::zone(mcgraph));
        (*this).module = module;
        (*this).source_position_table = source_position_table;
    }

    pub unsafe fn reduce(this: *mut Self, node: *mut Node) -> Reduction {
        match Node::opcode(node) {
            IrOpcodeValue::Start => Self::reduce_start(this, node),
            IrOpcodeValue::WasmStructGet | IrOpcodeValue::WasmStructSet => {
                Self::reduce_wasm_struct_operation(this, node)
            }
            IrOpcodeValue::WasmArrayLength => Self::reduce_wasm_array_length(this, node),
            IrOpcodeValue::AssertNotNull => Self::reduce_assert_not_null(this, node),
            IrOpcodeValue::IsNull | IrOpcodeValue::IsNotNull => Self::reduce_check_null(this, node),
            IrOpcodeValue::WasmTypeCheck => Self::reduce_wasm_type_check(this, node),
            IrOpcodeValue::WasmTypeCheckAbstract => Self::reduce_wasm_type_check_abstract(this, node),
            IrOpcodeValue::WasmTypeCast => Self::reduce_wasm_type_cast(this, node),
            IrOpcodeValue::WasmTypeCastAbstract => Self::reduce_wasm_type_cast_abstract(this, node),
            IrOpcodeValue::TypeGuard => Self::reduce_type_guard(this, node),
            IrOpcodeValue::WasmAnyConvertExtern => Self::reduce_wasm_any_convert_extern(this, node),
            IrOpcodeValue::Merge => Self::reduce_merge(this, node),
            IrOpcodeValue::IfTrue => Self::reduce_if(this, node, true),
            IrOpcodeValue::IfFalse => Self::reduce_if(this, node, false),
            IrOpcodeValue::Dead => Reducer::no_change(),
            IrOpcodeValue::Loop => AdvancedReducerWithControlPathState::take_states_from_first_control(
                this as *mut AdvancedReducerWithControlPathState<
                    NodeWithType,
                    { NodeUniqueness::MultipleInstances as u32 },
                >,
                node,
            ),
            _ => {
                if Operator::control_output_count(Node::op(node)) > 0 {
                    AdvancedReducerWithControlPathState::take_states_from_first_control(
                        this as *mut AdvancedReducerWithControlPathState<
                            NodeWithType,
                            { NodeUniqueness::MultipleInstances as u32 },
                        >,
                        node,
                    )
                } else {
                    Reducer::no_change()
                }
            }
        }
    }
}

pub unsafe fn in_dead_branch(node: *mut Node) -> bool {
    matches!(Node::opcode(node), IrOpcodeValue::Dead)
        || matches!(Node::opcode(node), IrOpcodeValue::DeadValue)
        || Type::as_wasm(&NodeProperties::get_type(node)).type_.base.is_uninhabited()
}

pub unsafe fn get_alias(node: *mut Node) -> *mut Node {
    match Node::opcode(node) {
        IrOpcodeValue::WasmTypeCast
        | IrOpcodeValue::WasmTypeCastAbstract
        | IrOpcodeValue::TypeGuard
        | IrOpcodeValue::AssertNotNull => NodeProperties::get_value_input(node, 0),
        _ => ptr::null_mut(),
    }
}

// DCHECK_EQ(type1.module, type2.module);
pub unsafe fn intersection(type1: TypeInModule, type2: TypeInModule) -> TypeInModule {
    wasm_subtyping::intersection(type1.type_, type2.type_, type1.module)
}

impl WasmGCOperatorReducer {
    pub unsafe fn set_type(this: *mut Self, node: *mut Node, type_: ValueType) -> *mut Node {
        NodeProperties::set_type(node, Type::wasm_value_type(type_, (*this).module, TFGraph::zone(Self::graph(this))));
        node
    }

    pub unsafe fn update_node_and_aliases_types(
        this: *mut Self,
        state_owner: *mut Node,
        parent_state: ControlPathState<NodeWithType, { NodeUniqueness::MultipleInstances as u32 }>,
        node: *mut Node,
        type_: TypeInModule,
        mut in_new_block: bool,
    ) -> Reduction {
        let mut previous_knowledge = AdvancedReducerWithControlPathState::get_state(
            this as *mut AdvancedReducerWithControlPathState<
                NodeWithType,
                { NodeUniqueness::MultipleInstances as u32 },
            >,
            state_owner,
        );
        if !ControlPathState::is_empty(&raw mut previous_knowledge) {
            let mut current_info = ControlPathState::lookup_state(&raw const previous_knowledge, node);
            if NodeWithType::is_set(&raw mut current_info) && current_info.type_.eq(type_) {
                return Reducer::no_change();
            }
        }
        let mut current = node;
        let mut current_state = parent_state;
        while !current.is_null() {
            AdvancedReducerWithControlPathState::update_states_with_additional_node(
                this as *mut AdvancedReducerWithControlPathState<
                    NodeWithType,
                    { NodeUniqueness::MultipleInstances as u32 },
                >,
                state_owner,
                current_state,
                current,
                NodeWithType::with_node(current, type_),
                in_new_block,
            );
            current = get_alias(current);
            current_state = AdvancedReducerWithControlPathState::get_state(
                this as *mut AdvancedReducerWithControlPathState<
                    NodeWithType,
                    { NodeUniqueness::MultipleInstances as u32 },
                >,
                state_owner,
            );
            in_new_block = false;
        }
        Reducer::changed(state_owner)
    }

    pub unsafe fn reduce_start(this: *mut Self, node: *mut Node) -> Reduction {
        AdvancedReducerWithControlPathState::update_states(
            this as *mut AdvancedReducerWithControlPathState<
                NodeWithType,
                { NodeUniqueness::MultipleInstances as u32 },
            >,
            node,
            ControlPathState::<NodeWithType, { NodeUniqueness::MultipleInstances as u32 }>::new(
                AdvancedReducerWithControlPathState::zone(
                    this as *mut AdvancedReducerWithControlPathState<
                        NodeWithType,
                        { NodeUniqueness::MultipleInstances as u32 },
                    >,
                ),
            ),
        )
    }

    /// Returns the intersection of the type marked on {object} and the type
    /// information about object tracked on {control}'s control path (if present).
    /// If {allow_non_wasm}, we bail out if the object's type is not a wasm type
    /// by returning bottom.
    pub unsafe fn object_type_from_context(
        this: *mut Self,
        mut object: *mut Node,
        control: *mut Node,
        allow_non_wasm: bool,
    ) -> TypeInModule {
        if matches!(Node::opcode(object), IrOpcodeValue::Dead)
            || matches!(Node::opcode(object), IrOpcodeValue::DeadValue)
        {
            return TypeInModule::new();
        }
        if !AdvancedReducerWithControlPathState::is_reduced(
            this as *mut AdvancedReducerWithControlPathState<
                NodeWithType,
                { NodeUniqueness::MultipleInstances as u32 },
            >,
            control,
        ) {
            return TypeInModule::new();
        }
        if allow_non_wasm && !NodeProperties::is_typed(object) {
            return TypeInModule::new();
        }
        let raw_type = NodeProperties::get_type(object);
        if allow_non_wasm && !raw_type.is_wasm() {
            return TypeInModule::new();
        }
        let type_from_node = Type::as_wasm(&raw const raw_type);
        let state = AdvancedReducerWithControlPathState::get_state(
            this as *mut AdvancedReducerWithControlPathState<
                NodeWithType,
                { NodeUniqueness::MultipleInstances as u32 },
            >,
            control,
        );
        let mut type_from_state = ControlPathState::lookup_state(&raw const state, object);
        // We manually resolve type_guard aliases in the state.
        while matches!(Node::opcode(object), IrOpcodeValue::TypeGuard)
            && !NodeWithType::is_set(&raw mut type_from_state)
        {
            object = NodeProperties::get_value_input(object, 0);
            type_from_state = ControlPathState::lookup_state(&raw const state, object);
        }
        if !NodeWithType::is_set(&raw mut type_from_state) {
            return type_from_node;
        }
        intersection(type_from_node, type_from_state.type_)
    }

    pub unsafe fn reduce_wasm_struct_operation(this: *mut Self, node: *mut Node) -> Reduction {
        rt::dcheck!(
            matches!(Node::opcode(node), IrOpcodeValue::WasmStructGet)
                || matches!(Node::opcode(node), IrOpcodeValue::WasmStructSet)
        );
        let control = NodeProperties::get_control_input(node, 0);
        if !AdvancedReducerWithControlPathState::is_reduced(
            this as *mut AdvancedReducerWithControlPathState<
                NodeWithType,
                { NodeUniqueness::MultipleInstances as u32 },
            >,
            control,
        ) {
            return Reducer::no_change();
        }
        let object = NodeProperties::get_value_input(node, 0);
        let mut object_type = Self::object_type_from_context(this, object, control, false);
        if object_type.type_.base.is_uninhabited() {
            return Reducer::no_change();
        }
        if object_type.type_.base.is_non_nullable() {
            // If the object is known to be non-nullable in the context, remove the null
            // check.
            let op_params =
                *op_parameter::<WasmFieldInfo, OpEqualTo<WasmFieldInfo>, OpHash<WasmFieldInfo>>(Node::op(node));
            let new_op: *const Operator = if matches!(Node::opcode(node), IrOpcodeValue::WasmStructGet) {
                SimplifiedOperatorBuilder::wasm_struct_get(
                    Self::simplified(this),
                    op_params.type_,
                    op_params.field_index,
                    op_params.is_signed,
                    CheckForNull::WithoutNullCheck,
                )
            } else {
                SimplifiedOperatorBuilder::wasm_struct_set(
                    Self::simplified(this),
                    op_params.type_,
                    op_params.field_index,
                    CheckForNull::WithoutNullCheck,
                )
            };
            NodeProperties::change_op(node, new_op);
        }
        object_type.type_ = object_type.type_.as_non_null();
        Self::update_node_and_aliases_types(
            this,
            node,
            AdvancedReducerWithControlPathState::get_state(
                this as *mut AdvancedReducerWithControlPathState<
                    NodeWithType,
                    { NodeUniqueness::MultipleInstances as u32 },
                >,
                control,
            ),
            object,
            object_type,
            false,
        )
    }

    pub unsafe fn reduce_wasm_array_length(this: *mut Self, node: *mut Node) -> Reduction {
        rt::dcheck!(matches!(Node::opcode(node), IrOpcodeValue::WasmArrayLength));
        let control = NodeProperties::get_control_input(node, 0);
        if !AdvancedReducerWithControlPathState::is_reduced(
            this as *mut AdvancedReducerWithControlPathState<
                NodeWithType,
                { NodeUniqueness::MultipleInstances as u32 },
            >,
            control,
        ) {
            return Reducer::no_change();
        }
        let object = NodeProperties::get_value_input(node, 0);
        let mut object_type = Self::object_type_from_context(this, object, control, false);
        if object_type.type_.base.is_uninhabited() {
            return Reducer::no_change();
        }
        if object_type.type_.base.is_non_nullable() {
            // If the object is known to be non-nullable in the context, remove the null
            // check.
            let new_op =
                SimplifiedOperatorBuilder::wasm_array_length(Self::simplified(this), CheckForNull::WithoutNullCheck);
            NodeProperties::change_op(node, new_op);
        }
        object_type.type_ = object_type.type_.as_non_null();
        Self::update_node_and_aliases_types(
            this,
            node,
            AdvancedReducerWithControlPathState::get_state(
                this as *mut AdvancedReducerWithControlPathState<
                    NodeWithType,
                    { NodeUniqueness::MultipleInstances as u32 },
                >,
                control,
            ),
            object,
            object_type,
            false,
        )
    }

    /// If the condition of this node's branch is a type check or a null check,
    /// add the additional information about the type-checked node to the path
    /// state.
    pub unsafe fn reduce_if(this: *mut Self, node: *mut Node, condition: bool) -> Reduction {
        rt::dcheck!(
            matches!(Node::opcode(node), IrOpcodeValue::IfTrue) || matches!(Node::opcode(node), IrOpcodeValue::IfFalse)
        );
        let branch = NodeProperties::get_control_input(node, 0);
        if matches!(Node::opcode(branch), IrOpcodeValue::Dead) {
            return Reducer::no_change();
        }
        rt::dcheck!(matches!(Node::opcode(branch), IrOpcodeValue::Branch));
        if !AdvancedReducerWithControlPathState::is_reduced(
            this as *mut AdvancedReducerWithControlPathState<
                NodeWithType,
                { NodeUniqueness::MultipleInstances as u32 },
            >,
            branch,
        ) {
            return Reducer::no_change();
        }
        let parent_state = AdvancedReducerWithControlPathState::get_state(
            this as *mut AdvancedReducerWithControlPathState<
                NodeWithType,
                { NodeUniqueness::MultipleInstances as u32 },
            >,
            branch,
        );
        let condition_node = NodeProperties::get_value_input(branch, 0);
        match Node::opcode(condition_node) {
            IrOpcodeValue::WasmTypeCheck | IrOpcodeValue::WasmTypeCheckAbstract => 'switch: {
                if !condition {
                    break 'switch;
                }
                let object = NodeProperties::get_value_input(condition_node, 0);
                let mut object_type = Self::object_type_from_context(this, object, branch, false);
                if object_type.type_.base.is_uninhabited() {
                    return Reducer::no_change();
                }
                let to_type =
                    (*op_parameter::<WasmTypeCheckConfig, OpEqualTo<WasmTypeCheckConfig>, OpHash<WasmTypeCheckConfig>>(
                        Node::op(condition_node),
                    ))
                    .to;
                let new_type = wasm_subtyping::intersection(object_type.type_, to_type, (*this).module);
                return Self::update_node_and_aliases_types(this, node, parent_state, object, new_type, true);
            }
            IrOpcodeValue::IsNull | IrOpcodeValue::IsNotNull => {
                let object = NodeProperties::get_value_input(condition_node, 0);
                let control = NodeProperties::get_control_input(condition_node, 0);
                let mut object_type = Self::object_type_from_context(this, object, control, false);
                if object_type.type_.base.is_uninhabited() {
                    return Reducer::no_change();
                }
                // If the checked value is null, narrow the type to the corresponding
                // null type, otherwise to a non-null reference.
                let is_null = condition == matches!(Node::opcode(condition_node), IrOpcodeValue::IsNull);
                object_type.type_ =
                    if is_null { to_null_sentinel(object_type) } else { object_type.type_.as_non_null() };
                return Self::update_node_and_aliases_types(this, node, parent_state, object, object_type, true);
            }
            _ => {}
        }
        AdvancedReducerWithControlPathState::take_states_from_first_control(
            this as *mut AdvancedReducerWithControlPathState<
                NodeWithType,
                { NodeUniqueness::MultipleInstances as u32 },
            >,
            node,
        )
    }

    pub unsafe fn reduce_merge(this: *mut Self, node: *mut Node) -> Reduction {
        // Shortcut for the case when we do not know anything about some
        // input.
        let inputs = Node::inputs(node);
        let mut begin = inputs.begin();
        let end = inputs.end();
        while begin.ne(end) {
            let input = begin.deref();
            if !AdvancedReducerWithControlPathState::is_reduced(
                this as *mut AdvancedReducerWithControlPathState<
                    NodeWithType,
                    { NodeUniqueness::MultipleInstances as u32 },
                >,
                input,
            ) {
                return Reducer::no_change();
            }
            InputsConstIterator::inc(&raw mut begin);
        }
        let mut input_it = inputs.begin();
        rt::dcheck!(inputs.count() > 0);
        let mut types = AdvancedReducerWithControlPathState::get_state(
            this as *mut AdvancedReducerWithControlPathState<
                NodeWithType,
                { NodeUniqueness::MultipleInstances as u32 },
            >,
            input_it.deref(),
        );
        InputsConstIterator::inc(&raw mut input_it);
        let input_end = inputs.end();
        while input_it.ne(input_end) {
            // Change the current type block list to a longest common prefix of this
            // state list and the other list. (The common prefix should correspond to
            // the state of the common dominator.)
            // TODO(manoskouk): Consider computing unions for some types.
            ControlPathState::<NodeWithType, { NodeUniqueness::MultipleInstances as u32 }>::reset_to_common_ancestor(
                &raw mut types,
                AdvancedReducerWithControlPathState::get_state(
                    this as *mut AdvancedReducerWithControlPathState<
                        NodeWithType,
                        { NodeUniqueness::MultipleInstances as u32 },
                    >,
                    input_it.deref(),
                ),
            );
            InputsConstIterator::inc(&raw mut input_it);
        }
        AdvancedReducerWithControlPathState::update_states(
            this as *mut AdvancedReducerWithControlPathState<
                NodeWithType,
                { NodeUniqueness::MultipleInstances as u32 },
            >,
            node,
            types,
        )
    }

    pub unsafe fn reduce_assert_not_null(this: *mut Self, node: *mut Node) -> Reduction {
        rt::dcheck!(matches!(Node::opcode(node), IrOpcodeValue::AssertNotNull));
        let object = NodeProperties::get_value_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        let mut object_type = Self::object_type_from_context(this, object, control, false);
        if object_type.type_.base.is_uninhabited() {
            return Reducer::no_change();
        }
        // Optimize the check away if the argument is known to be non-null.
        if object_type.type_.base.is_non_nullable() {
            // First, relax control.
            AdvancedReducer::replace_with_value(this as *mut AdvancedReducer, node, node, node, control);
            // Use a type_guard node to not lose any type information.
            NodeProperties::change_op(
                node,
                CommonOperatorBuilder::type_guard(Self::common(this), NodeProperties::get_type(node)),
            );
            return Reducer::changed(node);
        }
        object_type.type_ = object_type.type_.as_non_null();
        Self::update_node_and_aliases_types(
            this,
            node,
            AdvancedReducerWithControlPathState::get_state(
                this as *mut AdvancedReducerWithControlPathState<
                    NodeWithType,
                    { NodeUniqueness::MultipleInstances as u32 },
                >,
                control,
            ),
            node,
            object_type,
            false,
        )
    }

    pub unsafe fn reduce_check_null(this: *mut Self, node: *mut Node) -> Reduction {
        rt::dcheck!(
            matches!(Node::opcode(node), IrOpcodeValue::IsNull)
                || matches!(Node::opcode(node), IrOpcodeValue::IsNotNull)
        );
        let object = NodeProperties::get_value_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        let object_type = Self::object_type_from_context(this, object, control, false);
        if object_type.type_.base.is_uninhabited() {
            return Reducer::no_change();
        }
        // Optimize the check away if the argument is known to be non-null.
        if object_type.type_.base.is_non_nullable() {
            AdvancedReducer::replace_with_value(
                this as *mut AdvancedReducer,
                node,
                Self::set_type(
                    this,
                    GraphAssembler::int32_constant(
                        &raw mut (*this).gasm.base,
                        if matches!(Node::opcode(node), IrOpcodeValue::IsNull) { 0 } else { 1 },
                    ),
                    WASM_I32.to_value_type(),
                ),
                ptr::null_mut(),
                ptr::null_mut(),
            );
            Node::kill(node);
            // Irrelevant replacement.
            return AdvancedReducer::replace(object);
        }
        // Optimize the check away if the argument is known to be null.
        if matches!(Node::opcode(object), IrOpcodeValue::Null) {
            AdvancedReducer::replace_with_value(
                this as *mut AdvancedReducer,
                node,
                Self::set_type(
                    this,
                    GraphAssembler::int32_constant(
                        &raw mut (*this).gasm.base,
                        if matches!(Node::opcode(node), IrOpcodeValue::IsNull) { 1 } else { 0 },
                    ),
                    WASM_I32.to_value_type(),
                ),
                ptr::null_mut(),
                ptr::null_mut(),
            );
            Node::kill(node);
            // Irrelevant replacement.
            return AdvancedReducer::replace(object);
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_wasm_any_convert_extern(this: *mut Self, node: *mut Node) -> Reduction {
        rt::dcheck!(matches!(Node::opcode(node), IrOpcodeValue::WasmAnyConvertExtern));
        // Remove redundant any.convert_extern(extern.convert_any(...)) pattern.
        let mut input = NodeProperties::get_value_input(node, 0);
        while matches!(Node::opcode(input), IrOpcodeValue::TypeGuard) {
            input = NodeProperties::get_value_input(input, 0);
        }
        if matches!(Node::opcode(input), IrOpcodeValue::Dead) || matches!(Node::opcode(input), IrOpcodeValue::DeadValue)
        {
            return Reducer::no_change();
        }
        if matches!(Node::opcode(input), IrOpcodeValue::WasmExternConvertAny) {
            // "Skip" the extern.convert_any which doesn't have an effect on the value.
            input = NodeProperties::get_value_input(input, 0);
            AdvancedReducer::replace_with_value(
                this as *mut AdvancedReducer,
                node,
                input,
                ptr::null_mut(),
                ptr::null_mut(),
            );
            Node::kill(node);
            return AdvancedReducer::replace(input);
        }
        AdvancedReducerWithControlPathState::take_states_from_first_control(
            this as *mut AdvancedReducerWithControlPathState<
                NodeWithType,
                { NodeUniqueness::MultipleInstances as u32 },
            >,
            node,
        )
    }

    pub unsafe fn reduce_type_guard(this: *mut Self, node: *mut Node) -> Reduction {
        rt::dcheck!(matches!(Node::opcode(node), IrOpcodeValue::TypeGuard));
        let control = NodeProperties::get_control_input(node, 0);
        let object = NodeProperties::get_value_input(node, 0);
        // Since TypeGuards can be generated for JavaScript, and this phase is run
        // for wasm-into-JS inlining, we cannot assume the object has a wasm type.
        let object_type = Self::object_type_from_context(this, object, control, /* allow_non_wasm = */ true);
        if object_type.type_.base.is_uninhabited() {
            return Reducer::no_change();
        }
        let guarded_type = type_guard_type_of(Node::op(node));
        if !guarded_type.is_wasm() {
            return Reducer::no_change();
        }
        let new_type = intersection(object_type, Type::as_wasm(&raw const guarded_type));
        Self::update_node_and_aliases_types(
            this,
            node,
            AdvancedReducerWithControlPathState::get_state(
                this as *mut AdvancedReducerWithControlPathState<
                    NodeWithType,
                    { NodeUniqueness::MultipleInstances as u32 },
                >,
                control,
            ),
            node,
            new_type,
            false,
        )
    }

    pub unsafe fn reduce_wasm_type_cast(this: *mut Self, node: *mut Node) -> Reduction {
        rt::dcheck!(matches!(Node::opcode(node), IrOpcodeValue::WasmTypeCast));
        let effect = NodeProperties::get_effect_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        let object = NodeProperties::get_value_input(node, 0);
        let rtt = NodeProperties::get_value_input(node, 1);
        let object_type = Self::object_type_from_context(this, object, control, false);
        if object_type.type_.base.is_uninhabited() {
            return Reducer::no_change();
        }
        if in_dead_branch(rtt) {
            return Reducer::no_change();
        }
        let rtt_type = Type::as_wasm(&NodeProperties::get_type(rtt));
        rt::dcheck!(object_type.module == rtt_type.module);
        let to_nullable =
            (*op_parameter::<WasmTypeCheckConfig, OpEqualTo<WasmTypeCheckConfig>, OpHash<WasmTypeCheckConfig>>(
                Node::op(node),
            ))
            .to
            .base
            .is_nullable();
        if is_heap_subtype_of(object_type.type_.heap_type(), rtt_type.type_.heap_type(), object_type.module) {
            if to_nullable {
                // Type cast will always succeed. Turn it into a type_guard to not lose any
                // type information.
                // First, relax control.
                AdvancedReducer::replace_with_value(this as *mut AdvancedReducer, node, node, node, control);
                // Remove rtt input.
                Node::remove_input(node, 1);
                NodeProperties::change_op(
                    node,
                    CommonOperatorBuilder::type_guard(Self::common(this), NodeProperties::get_type(node)),
                );
                return Reducer::changed(node);
            } else {
                GraphAssembler::initialize_effect_control(&raw mut (*this).gasm.base, effect, control);
                let assert_not_null = WasmGraphAssembler::assert_not_null(
                    &raw mut (*this).gasm,
                    object,
                    object_type.type_,
                    trap_id::TRAP_ILLEGAL_CAST,
                );
                Self::update_source_position(this, assert_not_null, node);
                return AdvancedReducer::replace(Self::set_type(
                    this,
                    assert_not_null,
                    object_type.type_.as_non_null(),
                ));
            }
        }
        if heap_types_unrelated(object_type.type_.heap_type(), rtt_type.type_.heap_type(), object_type.module) {
            GraphAssembler::initialize_effect_control(&raw mut (*this).gasm.base, effect, control);
            // A cast between unrelated types can only succeed if the argument is null.
            // Otherwise, it always fails.
            let non_trapping_condition: *mut Node = if object_type.type_.base.is_nullable() && to_nullable {
                WasmGraphAssembler::is_null(&raw mut (*this).gasm, object, object_type.type_)
            } else {
                GraphAssembler::int32_constant(&raw mut (*this).gasm.base, 0)
            };
            WasmGraphAssembler::trap_unless(
                &raw mut (*this).gasm,
                Self::set_type(this, non_trapping_condition, WASM_I32.to_value_type()),
                trap_id::TRAP_ILLEGAL_CAST,
            );
            Self::update_source_position(
                this,
                GraphAssembler::effect(&raw const (*this).gasm.base).base.to_node_ptr(),
                node,
            );
            let null_node = Self::set_type(
                this,
                WasmGraphAssembler::null(&raw mut (*this).gasm, object_type.type_),
                to_null_sentinel(object_type),
            );
            AdvancedReducer::replace_with_value(
                this as *mut AdvancedReducer,
                node,
                null_node,
                GraphAssembler::effect(&raw const (*this).gasm.base).base.to_node_ptr(),
                GraphAssembler::control(&raw const (*this).gasm.base).base.to_node_ptr(),
            );
            Node::kill(node);
            return AdvancedReducer::replace(null_node);
        }
        // Update the from-type in the type cast.
        let current_config =
            *op_parameter::<WasmTypeCheckConfig, OpEqualTo<WasmTypeCheckConfig>, OpHash<WasmTypeCheckConfig>>(
                Node::op(node),
            );
        NodeProperties::change_op(
            node,
            SimplifiedOperatorBuilder::wasm_type_cast(
                WasmGraphAssembler::simplified(&raw mut (*this).gasm),
                WasmTypeCheckConfig {
                    from: object_type.type_,
                    to: current_config.to,
                    exactness: current_config.exactness,
                },
            ),
        );
        let new_type = wasm_subtyping::intersection(
            object_type.type_,
            rtt_type.type_.as_nullable(Nullability::Nullable),
            (*this).module,
        );
        Self::update_node_and_aliases_types(
            this,
            node,
            AdvancedReducerWithControlPathState::get_state(
                this as *mut AdvancedReducerWithControlPathState<
                    NodeWithType,
                    { NodeUniqueness::MultipleInstances as u32 },
                >,
                control,
            ),
            node,
            new_type,
            false,
        )
    }

    pub unsafe fn reduce_wasm_type_cast_abstract(this: *mut Self, node: *mut Node) -> Reduction {
        rt::dcheck!(matches!(Node::opcode(node), IrOpcodeValue::WasmTypeCastAbstract));
        let effect = NodeProperties::get_effect_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        let object = NodeProperties::get_value_input(node, 0);
        let config = *op_parameter::<WasmTypeCheckConfig, OpEqualTo<WasmTypeCheckConfig>, OpHash<WasmTypeCheckConfig>>(
            Node::op(node),
        );
        let object_type = Self::object_type_from_context(this, object, control, false);
        if object_type.type_.base.is_uninhabited() {
            return Reducer::no_change();
        }
        let to_nullable = config.to.base.is_nullable();
        if is_heap_subtype_of(object_type.type_.heap_type(), config.to.heap_type(), object_type.module) {
            if to_nullable || object_type.type_.base.is_non_nullable() {
                // Type cast will always succeed. Turn it into a type_guard to not lose any
                // type information.
                // First, relax control.
                AdvancedReducer::replace_with_value(this as *mut AdvancedReducer, node, node, node, control);
                NodeProperties::change_op(
                    node,
                    CommonOperatorBuilder::type_guard(Self::common(this), NodeProperties::get_type(node)),
                );
                return Reducer::changed(node);
            } else {
                GraphAssembler::initialize_effect_control(&raw mut (*this).gasm.base, effect, control);
                let assert_not_null = WasmGraphAssembler::assert_not_null(
                    &raw mut (*this).gasm,
                    object,
                    object_type.type_,
                    trap_id::TRAP_ILLEGAL_CAST,
                );
                Self::update_source_position(this, assert_not_null, node);
                return AdvancedReducer::replace(Self::set_type(
                    this,
                    assert_not_null,
                    object_type.type_.as_non_null(),
                ));
            }
        }
        if heap_types_unrelated(object_type.type_.heap_type(), config.to.heap_type(), object_type.module) {
            GraphAssembler::initialize_effect_control(&raw mut (*this).gasm.base, effect, control);
            // A cast between unrelated types can only succeed if the argument is null.
            // Otherwise, it always fails.
            let non_trapping_condition: *mut Node = if object_type.type_.base.is_nullable() && to_nullable {
                WasmGraphAssembler::is_null(&raw mut (*this).gasm, object, object_type.type_)
            } else {
                GraphAssembler::int32_constant(&raw mut (*this).gasm.base, 0)
            };
            WasmGraphAssembler::trap_unless(
                &raw mut (*this).gasm,
                Self::set_type(this, non_trapping_condition, WASM_I32.to_value_type()),
                trap_id::TRAP_ILLEGAL_CAST,
            );
            Self::update_source_position(
                this,
                GraphAssembler::effect(&raw const (*this).gasm.base).base.to_node_ptr(),
                node,
            );
            let null_node = Self::set_type(
                this,
                WasmGraphAssembler::null(&raw mut (*this).gasm, object_type.type_),
                to_null_sentinel(object_type),
            );
            AdvancedReducer::replace_with_value(
                this as *mut AdvancedReducer,
                node,
                null_node,
                GraphAssembler::effect(&raw const (*this).gasm.base).base.to_node_ptr(),
                GraphAssembler::control(&raw const (*this).gasm.base).base.to_node_ptr(),
            );
            Node::kill(node);
            return AdvancedReducer::replace(null_node);
        }
        // Update the from-type in the type cast.
        NodeProperties::change_op(
            node,
            SimplifiedOperatorBuilder::wasm_type_cast_abstract(
                WasmGraphAssembler::simplified(&raw mut (*this).gasm),
                WasmTypeCheckConfig { from: object_type.type_, to: config.to, exactness: config.exactness },
            ),
        );
        let new_type = wasm_subtyping::intersection(object_type.type_, config.to, (*this).module);
        Self::update_node_and_aliases_types(
            this,
            node,
            AdvancedReducerWithControlPathState::get_state(
                this as *mut AdvancedReducerWithControlPathState<
                    NodeWithType,
                    { NodeUniqueness::MultipleInstances as u32 },
                >,
                control,
            ),
            node,
            new_type,
            false,
        )
    }

    pub unsafe fn reduce_wasm_type_check(this: *mut Self, node: *mut Node) -> Reduction {
        rt::dcheck!(matches!(Node::opcode(node), IrOpcodeValue::WasmTypeCheck));
        let object = NodeProperties::get_value_input(node, 0);
        let rtt = NodeProperties::get_value_input(node, 1);
        let effect = NodeProperties::get_effect_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        let object_type = Self::object_type_from_context(this, object, control, false);
        if object_type.type_.base.is_uninhabited() {
            return Reducer::no_change();
        }
        if in_dead_branch(rtt) {
            return Reducer::no_change();
        }
        let rtt_type = Type::as_wasm(&NodeProperties::get_type(rtt));
        rt::dcheck!(object_type.module == rtt_type.module);
        if is_heap_subtype_of(object_type.type_.heap_type(), rtt_type.type_.heap_type(), object_type.module) {
            let null_succeeds =
                (*op_parameter::<WasmTypeCheckConfig, OpEqualTo<WasmTypeCheckConfig>, OpHash<WasmTypeCheckConfig>>(
                    Node::op(node),
                ))
                .to
                .base
                .is_nullable();
            // Type cast will fail only on null.
            GraphAssembler::initialize_effect_control(&raw mut (*this).gasm.base, effect, control);
            let condition = Self::set_type(
                this,
                if object_type.type_.base.is_nullable() && !null_succeeds {
                    WasmGraphAssembler::is_not_null(&raw mut (*this).gasm, object, object_type.type_)
                } else {
                    GraphAssembler::int32_constant(&raw mut (*this).gasm.base, 1)
                },
                WASM_I32.to_value_type(),
            );
            AdvancedReducer::replace_with_value(
                this as *mut AdvancedReducer,
                node,
                condition,
                ptr::null_mut(),
                ptr::null_mut(),
            );
            Node::kill(node);
            return AdvancedReducer::replace(condition);
        }
        if heap_types_unrelated(object_type.type_.heap_type(), rtt_type.type_.heap_type(), object_type.module) {
            let null_succeeds =
                (*op_parameter::<WasmTypeCheckConfig, OpEqualTo<WasmTypeCheckConfig>, OpHash<WasmTypeCheckConfig>>(
                    Node::op(node),
                ))
                .to
                .base
                .is_nullable();
            let condition: *mut Node = if null_succeeds && object_type.type_.base.is_nullable() {
                // The cast only succeeds in case of null.
                GraphAssembler::initialize_effect_control(&raw mut (*this).gasm.base, effect, control);
                Self::set_type(
                    this,
                    WasmGraphAssembler::is_null(&raw mut (*this).gasm, object, object_type.type_),
                    WASM_I32.to_value_type(),
                )
            } else {
                // The cast never succeeds.
                Self::set_type(
                    this,
                    GraphAssembler::int32_constant(&raw mut (*this).gasm.base, 0),
                    WASM_I32.to_value_type(),
                )
            };
            AdvancedReducer::replace_with_value(
                this as *mut AdvancedReducer,
                node,
                condition,
                ptr::null_mut(),
                ptr::null_mut(),
            );
            Node::kill(node);
            return AdvancedReducer::replace(condition);
        }
        // TODO(12166): Think about modules below if we have cross-module inlining.

        // Update the from-type in the type cast.
        let current_config =
            *op_parameter::<WasmTypeCheckConfig, OpEqualTo<WasmTypeCheckConfig>, OpHash<WasmTypeCheckConfig>>(
                Node::op(node),
            );
        NodeProperties::change_op(
            node,
            SimplifiedOperatorBuilder::wasm_type_check(
                WasmGraphAssembler::simplified(&raw mut (*this).gasm),
                WasmTypeCheckConfig {
                    from: object_type.type_,
                    to: current_config.to,
                    exactness: current_config.exactness,
                },
            ),
        );
        AdvancedReducerWithControlPathState::take_states_from_first_control(
            this as *mut AdvancedReducerWithControlPathState<
                NodeWithType,
                { NodeUniqueness::MultipleInstances as u32 },
            >,
            node,
        )
    }

    pub unsafe fn reduce_wasm_type_check_abstract(this: *mut Self, node: *mut Node) -> Reduction {
        rt::dcheck!(matches!(Node::opcode(node), IrOpcodeValue::WasmTypeCheckAbstract));
        let object = NodeProperties::get_value_input(node, 0);
        let effect = NodeProperties::get_effect_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        let config = *op_parameter::<WasmTypeCheckConfig, OpEqualTo<WasmTypeCheckConfig>, OpHash<WasmTypeCheckConfig>>(
            Node::op(node),
        );
        let object_type = Self::object_type_from_context(this, object, control, false);
        if object_type.type_.base.is_uninhabited() {
            return Reducer::no_change();
        }
        let null_succeeds = config.to.base.is_nullable();
        if is_heap_subtype_of(object_type.type_.heap_type(), config.to.heap_type(), object_type.module) {
            // Type cast will fail only on null.
            GraphAssembler::initialize_effect_control(&raw mut (*this).gasm.base, effect, control);
            let condition = Self::set_type(
                this,
                if object_type.type_.base.is_nullable() && !null_succeeds {
                    WasmGraphAssembler::is_not_null(&raw mut (*this).gasm, object, object_type.type_)
                } else {
                    GraphAssembler::int32_constant(&raw mut (*this).gasm.base, 1)
                },
                WASM_I32.to_value_type(),
            );
            AdvancedReducer::replace_with_value(
                this as *mut AdvancedReducer,
                node,
                condition,
                ptr::null_mut(),
                ptr::null_mut(),
            );
            Node::kill(node);
            return AdvancedReducer::replace(condition);
        }
        // This can never result from user code, only from internal shortcuts,
        // e.g. when using externrefs as strings.
        let implicit_internalize = WASM_EXTERN_REF.base.eq(config.from.as_nullable(Nullability::Nullable))
            && is_heap_subtype_of(config.to.heap_type(), WASM_ANY_REF.to_heap_type(), object_type.module);
        if !implicit_internalize
            && heap_types_unrelated(object_type.type_.heap_type(), config.to.heap_type(), object_type.module)
        {
            let condition: *mut Node = if null_succeeds && object_type.type_.base.is_nullable() {
                // The cast only succeeds in case of null.
                GraphAssembler::initialize_effect_control(&raw mut (*this).gasm.base, effect, control);
                Self::set_type(
                    this,
                    WasmGraphAssembler::is_null(&raw mut (*this).gasm, object, object_type.type_),
                    WASM_I32.to_value_type(),
                )
            } else {
                // The cast never succeeds.
                Self::set_type(
                    this,
                    GraphAssembler::int32_constant(&raw mut (*this).gasm.base, 0),
                    WASM_I32.to_value_type(),
                )
            };
            AdvancedReducer::replace_with_value(
                this as *mut AdvancedReducer,
                node,
                condition,
                ptr::null_mut(),
                ptr::null_mut(),
            );
            Node::kill(node);
            return AdvancedReducer::replace(condition);
        }
        // Update the from-type in the type cast.
        NodeProperties::change_op(
            node,
            SimplifiedOperatorBuilder::wasm_type_check_abstract(
                WasmGraphAssembler::simplified(&raw mut (*this).gasm),
                WasmTypeCheckConfig { from: object_type.type_, to: config.to, exactness: config.exactness },
            ),
        );
        AdvancedReducerWithControlPathState::take_states_from_first_control(
            this as *mut AdvancedReducerWithControlPathState<
                NodeWithType,
                { NodeUniqueness::MultipleInstances as u32 },
            >,
            node,
        )
    }

    pub unsafe fn update_source_position(this: *mut Self, new_node: *mut Node, old_node: *mut Node) {
        if !(*this).source_position_table.is_null() {
            let position = SourcePositionTable::get_source_position((*this).source_position_table, old_node);
            rt::dcheck!(position.script_offset() != NO_SOURCE_POSITION);
            SourcePositionTable::set_source_position((*this).source_position_table, new_node, position);
        }
    }
}
