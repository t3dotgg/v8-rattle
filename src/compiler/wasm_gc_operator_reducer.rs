// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/wasm-gc-operator-reducer.cc, src/compiler/wasm-gc-operator-reducer.h

use std::ptr;
use crate::src::compiler::common_operator::{CommonOperatorBuilder, trap_id, type_guard_type_of};
use crate::src::compiler::compiler_source_position_table::SourcePositionTable;
use crate::src::compiler::control_path_state::{AdvancedReducerWithControlPathState, ControlPathState, New, NodeUniqueness};
use crate::src::compiler::graph_reducer::{AdvancedReducer, AdvancedReducerEditor, Reducer, Reduction};
use crate::src::compiler::machine_graph::MachineGraph;
use crate::src::compiler::node::Node;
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
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::common::globals::NO_SOURCE_POSITION};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeWithType {
    pub node: Ptr<Node>,
    pub type_: TypeInModule,
}

impl NodeWithType {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { node: Ptr::null(), type_: TypeInModule::with_type(WASM_VOID.to_value_type(), Ptr::null()) }
    }

    #[inline]
    pub unsafe fn with_node(node: Ptr<Node>, type_: TypeInModule) -> Self { Self { node, type_ } }

    #[inline]
    pub unsafe fn eq(&self, other: Ptr<Self>) -> bool { self.node == other.node && self.type_.eq(other.type_) }

    #[inline]
    pub unsafe fn ne(&self, other: Ptr<Self>) -> bool { !self.eq(other) }

    #[inline]
    pub unsafe fn is_set(&self) -> bool { !self.node.is_null() }
}

rt::forward!(NodeWithType as New: new() -> Self = Self::new);

/// This class optimizes away wasm-gc type checks and casts. Two types of
/// information are used:
/// - Types already marked on graph nodes.
/// - Path-dependent type information that is inferred when a type check is used
///   as a branch condition.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCOperatorReducer {
    pub base: AdvancedReducerWithControlPathState<NodeWithType, { NodeUniqueness::MultipleInstances as u32 }>,
    pub mcgraph: Ptr<MachineGraph>,
    pub gasm: WasmGraphAssembler,
    pub module: Ptr<WasmModule>,
    pub source_position_table: Ptr<SourcePositionTable>,
}

rt::derives!(WasmGCOperatorReducer, base: AdvancedReducerWithControlPathState<NodeWithType, { NodeUniqueness::MultipleInstances as u32 }>);

impl WasmGCOperatorReducer {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.gasm.destroy();
        AdvancedReducerWithControlPathState::<NodeWithType, { NodeUniqueness::MultipleInstances as u32 }>::destroy(
            self,
        );
    }

    #[inline]
    pub unsafe fn reducer_name(&self) -> Ptr<i8> { c"WasmGCOperatorReducer".p() }

    #[inline]
    pub unsafe fn graph(&self) -> Ptr<TFGraph> { self.mcgraph.graph() }

    #[inline]
    pub unsafe fn common(&self) -> Ptr<CommonOperatorBuilder> { self.mcgraph.common() }

    #[inline]
    pub unsafe fn simplified(&self) -> Ptr<SimplifiedOperatorBuilder> { self.gasm.simplified() }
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
    unsafe fn destroy(this: *mut WasmGCOperatorReducer) { WasmGCOperatorReducer::destroy(&*this) }
}

pub static WASM_GC_OPERATOR_REDUCER_VTABLE: rt::Const<(rt::VTable<WasmGCOperatorReducerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: WasmGCOperatorReducerVtable {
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

impl WasmGCOperatorReducer {
    pub unsafe fn construct(
        &self,
        editor: Ptr<AdvancedReducerEditor>,
        temp_zone_: Ptr<Zone>,
        mcgraph: Ptr<MachineGraph>,
        module: Ptr<WasmModule>,
        source_position_table: Ptr<SourcePositionTable>,
    ) {
        *self
            .p()
            .cast::<AdvancedReducerWithControlPathState<NodeWithType, { NodeUniqueness::MultipleInstances as u32 }>>()
            .m() =
            AdvancedReducerWithControlPathState::<NodeWithType, { NodeUniqueness::MultipleInstances as u32 }>::new(
                editor,
                temp_zone_,
                mcgraph.graph(),
            );
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(WASM_GC_OPERATOR_REDUCER_VTABLE));
        self.m().mcgraph = mcgraph;
        self.gasm.construct(mcgraph, mcgraph.zone());
        self.m().module = module;
        self.m().source_position_table = source_position_table;
    }

    pub unsafe fn reduce(&self, node: Ptr<Node>) -> Reduction {
        match node.opcode() {
            IrOpcodeValue::Start => self.reduce_start(node),
            IrOpcodeValue::WasmStructGet | IrOpcodeValue::WasmStructSet => self.reduce_wasm_struct_operation(node),
            IrOpcodeValue::WasmArrayLength => self.reduce_wasm_array_length(node),
            IrOpcodeValue::AssertNotNull => self.reduce_assert_not_null(node),
            IrOpcodeValue::IsNull | IrOpcodeValue::IsNotNull => self.reduce_check_null(node),
            IrOpcodeValue::WasmTypeCheck => self.reduce_wasm_type_check(node),
            IrOpcodeValue::WasmTypeCheckAbstract => self.reduce_wasm_type_check_abstract(node),
            IrOpcodeValue::WasmTypeCast => self.reduce_wasm_type_cast(node),
            IrOpcodeValue::WasmTypeCastAbstract => self.reduce_wasm_type_cast_abstract(node),
            IrOpcodeValue::TypeGuard => self.reduce_type_guard(node),
            IrOpcodeValue::WasmAnyConvertExtern => self.reduce_wasm_any_convert_extern(node),
            IrOpcodeValue::Merge => self.reduce_merge(node),
            IrOpcodeValue::IfTrue => self.reduce_if(node, true),
            IrOpcodeValue::IfFalse => self.reduce_if(node, false),
            IrOpcodeValue::Dead => Reducer::no_change(),
            IrOpcodeValue::Loop => self.take_states_from_first_control(node),
            _ => {
                if node.op().control_output_count() > 0 {
                    self.take_states_from_first_control(node)
                } else {
                    Reducer::no_change()
                }
            }
        }
    }
}

pub unsafe fn in_dead_branch(node: Ptr<Node>) -> bool {
    matches!(node.opcode(), IrOpcodeValue::Dead)
        || matches!(node.opcode(), IrOpcodeValue::DeadValue)
        || NodeProperties::get_type(node).as_wasm().type_.is_uninhabited()
}

pub unsafe fn get_alias(node: Ptr<Node>) -> Ptr<Node> {
    match node.opcode() {
        IrOpcodeValue::WasmTypeCast
        | IrOpcodeValue::WasmTypeCastAbstract
        | IrOpcodeValue::TypeGuard
        | IrOpcodeValue::AssertNotNull => NodeProperties::get_value_input(node, 0),
        _ => Ptr::null(),
    }
}

// DCHECK_EQ(type1.module, type2.module);
pub unsafe fn intersection(type1: TypeInModule, type2: TypeInModule) -> TypeInModule {
    wasm_subtyping::intersection(type1.type_, type2.type_, type1.module)
}

impl WasmGCOperatorReducer {
    pub unsafe fn set_type(&self, node: Ptr<Node>, type_: ValueType) -> Ptr<Node> {
        NodeProperties::set_type(node, Type::wasm_value_type(type_, self.module, self.graph().zone()));
        node
    }

    pub unsafe fn update_node_and_aliases_types(
        &self,
        state_owner: Ptr<Node>,
        parent_state: ControlPathState<NodeWithType, { NodeUniqueness::MultipleInstances as u32 }>,
        node: Ptr<Node>,
        type_: TypeInModule,
        mut in_new_block: bool,
    ) -> Reduction {
        let previous_knowledge = self.get_state(state_owner);
        if !previous_knowledge.is_empty() {
            let current_info = previous_knowledge.lookup_state(node);
            if current_info.is_set() && current_info.type_.eq(type_) {
                return Reducer::no_change();
            }
        }
        let mut current = node;
        let mut current_state = parent_state;
        while !current.is_null() {
            self.update_states_with_additional_node(
                state_owner,
                current_state,
                current,
                NodeWithType::with_node(current, type_),
                in_new_block,
            );
            current = get_alias(current);
            current_state = self.get_state(state_owner);
            in_new_block = false;
        }
        Reducer::changed(state_owner)
    }

    pub unsafe fn reduce_start(&self, node: Ptr<Node>) -> Reduction {
        self.update_states(
            node,
            ControlPathState::<NodeWithType, { NodeUniqueness::MultipleInstances as u32 }>::new(self.zone()),
        )
    }

    /// Returns the intersection of the type marked on {object} and the type
    /// information about object tracked on {control}'s control path (if present).
    /// If {allow_non_wasm}, we bail out if the object's type is not a wasm type
    /// by returning bottom.
    pub unsafe fn object_type_from_context(
        &self,
        mut object: Ptr<Node>,
        control: Ptr<Node>,
        allow_non_wasm: bool,
    ) -> TypeInModule {
        if matches!(object.opcode(), IrOpcodeValue::Dead) || matches!(object.opcode(), IrOpcodeValue::DeadValue) {
            return TypeInModule::new();
        }
        if !self.is_reduced(control) {
            return TypeInModule::new();
        }
        if allow_non_wasm && !NodeProperties::is_typed(object) {
            return TypeInModule::new();
        }
        let raw_type = NodeProperties::get_type(object);
        if allow_non_wasm && !raw_type.is_wasm() {
            return TypeInModule::new();
        }
        let type_from_node = raw_type.as_wasm();
        let state = self.get_state(control);
        let mut type_from_state = state.lookup_state(object);
        // We manually resolve type_guard aliases in the state.
        while matches!(object.opcode(), IrOpcodeValue::TypeGuard) && !type_from_state.is_set() {
            object = NodeProperties::get_value_input(object, 0);
            type_from_state = state.lookup_state(object);
        }
        if !type_from_state.is_set() {
            return type_from_node;
        }
        intersection(type_from_node, type_from_state.type_)
    }

    pub unsafe fn reduce_wasm_struct_operation(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(
            matches!(node.opcode(), IrOpcodeValue::WasmStructGet)
                || matches!(node.opcode(), IrOpcodeValue::WasmStructSet)
        );
        let control = NodeProperties::get_control_input(node, 0);
        if !self.is_reduced(control) {
            return Reducer::no_change();
        }
        let object = NodeProperties::get_value_input(node, 0);
        let mut object_type = self.object_type_from_context(object, control, false);
        if object_type.type_.is_uninhabited() {
            return Reducer::no_change();
        }
        if object_type.type_.is_non_nullable() {
            // If the object is known to be non-nullable in the context, remove the null
            // check.
            let op_params = *op_parameter::<WasmFieldInfo, OpEqualTo<WasmFieldInfo>, OpHash<WasmFieldInfo>>(node.op());
            let new_op: Ptr<Operator> = if matches!(node.opcode(), IrOpcodeValue::WasmStructGet) {
                self.simplified().wasm_struct_get(
                    op_params.type_,
                    op_params.field_index,
                    op_params.is_signed,
                    CheckForNull::WithoutNullCheck,
                )
            } else {
                self.simplified().wasm_struct_set(
                    op_params.type_,
                    op_params.field_index,
                    CheckForNull::WithoutNullCheck,
                )
            };
            NodeProperties::change_op(node, new_op);
        }
        object_type.type_ = object_type.type_.as_non_null();
        self.update_node_and_aliases_types(node, self.get_state(control), object, object_type, false)
    }

    pub unsafe fn reduce_wasm_array_length(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::WasmArrayLength));
        let control = NodeProperties::get_control_input(node, 0);
        if !self.is_reduced(control) {
            return Reducer::no_change();
        }
        let object = NodeProperties::get_value_input(node, 0);
        let mut object_type = self.object_type_from_context(object, control, false);
        if object_type.type_.is_uninhabited() {
            return Reducer::no_change();
        }
        if object_type.type_.is_non_nullable() {
            // If the object is known to be non-nullable in the context, remove the null
            // check.
            let new_op = self.simplified().wasm_array_length(CheckForNull::WithoutNullCheck);
            NodeProperties::change_op(node, new_op);
        }
        object_type.type_ = object_type.type_.as_non_null();
        self.update_node_and_aliases_types(node, self.get_state(control), object, object_type, false)
    }

    /// If the condition of this node's branch is a type check or a null check,
    /// add the additional information about the type-checked node to the path
    /// state.
    pub unsafe fn reduce_if(&self, node: Ptr<Node>, condition: bool) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::IfTrue) || matches!(node.opcode(), IrOpcodeValue::IfFalse));
        let branch = NodeProperties::get_control_input(node, 0);
        if matches!(branch.opcode(), IrOpcodeValue::Dead) {
            return Reducer::no_change();
        }
        rt::dcheck!(matches!(branch.opcode(), IrOpcodeValue::Branch));
        if !self.is_reduced(branch) {
            return Reducer::no_change();
        }
        let parent_state = self.get_state(branch);
        let condition_node = NodeProperties::get_value_input(branch, 0);
        match condition_node.opcode() {
            IrOpcodeValue::WasmTypeCheck | IrOpcodeValue::WasmTypeCheckAbstract => 'switch: {
                if !condition {
                    break 'switch;
                }
                let object = NodeProperties::get_value_input(condition_node, 0);
                let mut object_type = self.object_type_from_context(object, branch, false);
                if object_type.type_.is_uninhabited() {
                    return Reducer::no_change();
                }
                let to_type =
                    op_parameter::<WasmTypeCheckConfig, OpEqualTo<WasmTypeCheckConfig>, OpHash<WasmTypeCheckConfig>>(
                        condition_node.op(),
                    )
                    .to;
                let new_type = wasm_subtyping::intersection(object_type.type_, to_type, self.module);
                return self.update_node_and_aliases_types(node, parent_state, object, new_type, true);
            }
            IrOpcodeValue::IsNull | IrOpcodeValue::IsNotNull => {
                let object = NodeProperties::get_value_input(condition_node, 0);
                let control = NodeProperties::get_control_input(condition_node, 0);
                let mut object_type = self.object_type_from_context(object, control, false);
                if object_type.type_.is_uninhabited() {
                    return Reducer::no_change();
                }
                // If the checked value is null, narrow the type to the corresponding
                // null type, otherwise to a non-null reference.
                let is_null = condition == matches!(condition_node.opcode(), IrOpcodeValue::IsNull);
                object_type.type_ =
                    if is_null { to_null_sentinel(object_type) } else { object_type.type_.as_non_null() };
                return self.update_node_and_aliases_types(node, parent_state, object, object_type, true);
            }
            _ => {}
        }
        self.take_states_from_first_control(node)
    }

    pub unsafe fn reduce_merge(&self, node: Ptr<Node>) -> Reduction {
        // Shortcut for the case when we do not know anything about some
        // input.
        let inputs = node.inputs();
        let begin = inputs.begin();
        let end = inputs.end();
        while begin.ne(end) {
            let input = begin.deref();
            if !self.is_reduced(input) {
                return Reducer::no_change();
            }
            begin.inc();
        }
        let input_it = inputs.begin();
        rt::dcheck!(inputs.count() > 0);
        let types = self.get_state(input_it.deref());
        input_it.inc();
        let input_end = inputs.end();
        while input_it.ne(input_end) {
            // Change the current type block list to a longest common prefix of this
            // state list and the other list. (The common prefix should correspond to
            // the state of the common dominator.)
            // TODO(manoskouk): Consider computing unions for some types.
            types.reset_to_common_ancestor(self.get_state(input_it.deref()));
            input_it.inc();
        }
        self.update_states(node, types)
    }

    pub unsafe fn reduce_assert_not_null(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::AssertNotNull));
        let object = NodeProperties::get_value_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        let mut object_type = self.object_type_from_context(object, control, false);
        if object_type.type_.is_uninhabited() {
            return Reducer::no_change();
        }
        // Optimize the check away if the argument is known to be non-null.
        if object_type.type_.is_non_nullable() {
            // First, relax control.
            self.replace_with_value(node, node, node, control);
            // Use a type_guard node to not lose any type information.
            NodeProperties::change_op(node, self.common().type_guard(NodeProperties::get_type(node)));
            return Reducer::changed(node);
        }
        object_type.type_ = object_type.type_.as_non_null();
        self.update_node_and_aliases_types(node, self.get_state(control), node, object_type, false)
    }

    pub unsafe fn reduce_check_null(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(
            matches!(node.opcode(), IrOpcodeValue::IsNull) || matches!(node.opcode(), IrOpcodeValue::IsNotNull)
        );
        let object = NodeProperties::get_value_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        let object_type = self.object_type_from_context(object, control, false);
        if object_type.type_.is_uninhabited() {
            return Reducer::no_change();
        }
        // Optimize the check away if the argument is known to be non-null.
        if object_type.type_.is_non_nullable() {
            self.replace_with_value(
                node,
                self.set_type(
                    self.gasm.int32_constant(if matches!(node.opcode(), IrOpcodeValue::IsNull) { 0 } else { 1 }),
                    WASM_I32.to_value_type(),
                ),
                Ptr::null(),
                Ptr::null(),
            );
            node.kill();
            // Irrelevant replacement.
            return AdvancedReducer::replace(object);
        }
        // Optimize the check away if the argument is known to be null.
        if matches!(object.opcode(), IrOpcodeValue::Null) {
            self.replace_with_value(
                node,
                self.set_type(
                    self.gasm.int32_constant(if matches!(node.opcode(), IrOpcodeValue::IsNull) { 1 } else { 0 }),
                    WASM_I32.to_value_type(),
                ),
                Ptr::null(),
                Ptr::null(),
            );
            node.kill();
            // Irrelevant replacement.
            return AdvancedReducer::replace(object);
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_wasm_any_convert_extern(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::WasmAnyConvertExtern));
        // Remove redundant any.convert_extern(extern.convert_any(...)) pattern.
        let mut input = NodeProperties::get_value_input(node, 0);
        while matches!(input.opcode(), IrOpcodeValue::TypeGuard) {
            input = NodeProperties::get_value_input(input, 0);
        }
        if matches!(input.opcode(), IrOpcodeValue::Dead) || matches!(input.opcode(), IrOpcodeValue::DeadValue) {
            return Reducer::no_change();
        }
        if matches!(input.opcode(), IrOpcodeValue::WasmExternConvertAny) {
            // "Skip" the extern.convert_any which doesn't have an effect on the value.
            input = NodeProperties::get_value_input(input, 0);
            self.replace_with_value(node, input, Ptr::null(), Ptr::null());
            node.kill();
            return AdvancedReducer::replace(input);
        }
        self.take_states_from_first_control(node)
    }

    pub unsafe fn reduce_type_guard(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::TypeGuard));
        let control = NodeProperties::get_control_input(node, 0);
        let object = NodeProperties::get_value_input(node, 0);
        // Since TypeGuards can be generated for JavaScript, and this phase is run
        // for wasm-into-JS inlining, we cannot assume the object has a wasm type.
        let object_type = self.object_type_from_context(object, control, /* allow_non_wasm = */ true);
        if object_type.type_.is_uninhabited() {
            return Reducer::no_change();
        }
        let guarded_type = type_guard_type_of(node.op());
        if !guarded_type.is_wasm() {
            return Reducer::no_change();
        }
        let new_type = intersection(object_type, guarded_type.as_wasm());
        self.update_node_and_aliases_types(node, self.get_state(control), node, new_type, false)
    }

    pub unsafe fn reduce_wasm_type_cast(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::WasmTypeCast));
        let effect = NodeProperties::get_effect_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        let object = NodeProperties::get_value_input(node, 0);
        let rtt = NodeProperties::get_value_input(node, 1);
        let object_type = self.object_type_from_context(object, control, false);
        if object_type.type_.is_uninhabited() {
            return Reducer::no_change();
        }
        if in_dead_branch(rtt) {
            return Reducer::no_change();
        }
        let rtt_type = NodeProperties::get_type(rtt).as_wasm();
        rt::dcheck!(object_type.module == rtt_type.module);
        let to_nullable =
            op_parameter::<WasmTypeCheckConfig, OpEqualTo<WasmTypeCheckConfig>, OpHash<WasmTypeCheckConfig>>(node.op())
                .to
                .is_nullable();
        if is_heap_subtype_of(object_type.type_.heap_type(), rtt_type.type_.heap_type(), object_type.module) {
            if to_nullable {
                // Type cast will always succeed. Turn it into a type_guard to not lose any
                // type information.
                // First, relax control.
                self.replace_with_value(node, node, node, control);
                // Remove rtt input.
                node.remove_input(1);
                NodeProperties::change_op(node, self.common().type_guard(NodeProperties::get_type(node)));
                return Reducer::changed(node);
            } else {
                self.gasm.initialize_effect_control(effect, control);
                let assert_not_null = self.gasm.assert_not_null(object, object_type.type_, trap_id::TRAP_ILLEGAL_CAST);
                self.update_source_position(assert_not_null, node);
                return AdvancedReducer::replace(self.set_type(assert_not_null, object_type.type_.as_non_null()));
            }
        }
        if heap_types_unrelated(object_type.type_.heap_type(), rtt_type.type_.heap_type(), object_type.module) {
            self.gasm.initialize_effect_control(effect, control);
            // A cast between unrelated types can only succeed if the argument is null.
            // Otherwise, it always fails.
            let non_trapping_condition: Ptr<Node> = if object_type.type_.is_nullable() && to_nullable {
                self.gasm.is_null(object, object_type.type_)
            } else {
                self.gasm.int32_constant(0)
            };
            self.gasm.trap_unless(
                self.set_type(non_trapping_condition, WASM_I32.to_value_type()),
                trap_id::TRAP_ILLEGAL_CAST,
            );
            self.update_source_position(self.gasm.effect().to_node_ptr(), node);
            let null_node = self.set_type(self.gasm.null(object_type.type_), to_null_sentinel(object_type));
            self.replace_with_value(
                node,
                null_node,
                self.gasm.effect().to_node_ptr(),
                self.gasm.control().to_node_ptr(),
            );
            node.kill();
            return AdvancedReducer::replace(null_node);
        }
        // Update the from-type in the type cast.
        let current_config =
            *op_parameter::<WasmTypeCheckConfig, OpEqualTo<WasmTypeCheckConfig>, OpHash<WasmTypeCheckConfig>>(
                node.op(),
            );
        NodeProperties::change_op(
            node,
            self.gasm.simplified().wasm_type_cast(WasmTypeCheckConfig {
                from: object_type.type_,
                to: current_config.to,
                exactness: current_config.exactness,
            }),
        );
        let new_type = wasm_subtyping::intersection(
            object_type.type_,
            rtt_type.type_.as_nullable(Nullability::Nullable),
            self.module,
        );
        self.update_node_and_aliases_types(node, self.get_state(control), node, new_type, false)
    }

    pub unsafe fn reduce_wasm_type_cast_abstract(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::WasmTypeCastAbstract));
        let effect = NodeProperties::get_effect_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        let object = NodeProperties::get_value_input(node, 0);
        let config = *op_parameter::<WasmTypeCheckConfig, OpEqualTo<WasmTypeCheckConfig>, OpHash<WasmTypeCheckConfig>>(
            node.op(),
        );
        let object_type = self.object_type_from_context(object, control, false);
        if object_type.type_.is_uninhabited() {
            return Reducer::no_change();
        }
        let to_nullable = config.to.is_nullable();
        if is_heap_subtype_of(object_type.type_.heap_type(), config.to.heap_type(), object_type.module) {
            if to_nullable || object_type.type_.is_non_nullable() {
                // Type cast will always succeed. Turn it into a type_guard to not lose any
                // type information.
                // First, relax control.
                self.replace_with_value(node, node, node, control);
                NodeProperties::change_op(node, self.common().type_guard(NodeProperties::get_type(node)));
                return Reducer::changed(node);
            } else {
                self.gasm.initialize_effect_control(effect, control);
                let assert_not_null = self.gasm.assert_not_null(object, object_type.type_, trap_id::TRAP_ILLEGAL_CAST);
                self.update_source_position(assert_not_null, node);
                return AdvancedReducer::replace(self.set_type(assert_not_null, object_type.type_.as_non_null()));
            }
        }
        if heap_types_unrelated(object_type.type_.heap_type(), config.to.heap_type(), object_type.module) {
            self.gasm.initialize_effect_control(effect, control);
            // A cast between unrelated types can only succeed if the argument is null.
            // Otherwise, it always fails.
            let non_trapping_condition: Ptr<Node> = if object_type.type_.is_nullable() && to_nullable {
                self.gasm.is_null(object, object_type.type_)
            } else {
                self.gasm.int32_constant(0)
            };
            self.gasm.trap_unless(
                self.set_type(non_trapping_condition, WASM_I32.to_value_type()),
                trap_id::TRAP_ILLEGAL_CAST,
            );
            self.update_source_position(self.gasm.effect().to_node_ptr(), node);
            let null_node = self.set_type(self.gasm.null(object_type.type_), to_null_sentinel(object_type));
            self.replace_with_value(
                node,
                null_node,
                self.gasm.effect().to_node_ptr(),
                self.gasm.control().to_node_ptr(),
            );
            node.kill();
            return AdvancedReducer::replace(null_node);
        }
        // Update the from-type in the type cast.
        NodeProperties::change_op(
            node,
            self.gasm.simplified().wasm_type_cast_abstract(WasmTypeCheckConfig {
                from: object_type.type_,
                to: config.to,
                exactness: config.exactness,
            }),
        );
        let new_type = wasm_subtyping::intersection(object_type.type_, config.to, self.module);
        self.update_node_and_aliases_types(node, self.get_state(control), node, new_type, false)
    }

    pub unsafe fn reduce_wasm_type_check(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::WasmTypeCheck));
        let object = NodeProperties::get_value_input(node, 0);
        let rtt = NodeProperties::get_value_input(node, 1);
        let effect = NodeProperties::get_effect_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        let object_type = self.object_type_from_context(object, control, false);
        if object_type.type_.is_uninhabited() {
            return Reducer::no_change();
        }
        if in_dead_branch(rtt) {
            return Reducer::no_change();
        }
        let rtt_type = NodeProperties::get_type(rtt).as_wasm();
        rt::dcheck!(object_type.module == rtt_type.module);
        if is_heap_subtype_of(object_type.type_.heap_type(), rtt_type.type_.heap_type(), object_type.module) {
            let null_succeeds =
                op_parameter::<WasmTypeCheckConfig, OpEqualTo<WasmTypeCheckConfig>, OpHash<WasmTypeCheckConfig>>(
                    node.op(),
                )
                .to
                .is_nullable();
            // Type cast will fail only on null.
            self.gasm.initialize_effect_control(effect, control);
            let condition = self.set_type(
                if object_type.type_.is_nullable() && !null_succeeds {
                    self.gasm.is_not_null(object, object_type.type_)
                } else {
                    self.gasm.int32_constant(1)
                },
                WASM_I32.to_value_type(),
            );
            self.replace_with_value(node, condition, Ptr::null(), Ptr::null());
            node.kill();
            return AdvancedReducer::replace(condition);
        }
        if heap_types_unrelated(object_type.type_.heap_type(), rtt_type.type_.heap_type(), object_type.module) {
            let null_succeeds =
                op_parameter::<WasmTypeCheckConfig, OpEqualTo<WasmTypeCheckConfig>, OpHash<WasmTypeCheckConfig>>(
                    node.op(),
                )
                .to
                .is_nullable();
            let condition: Ptr<Node> = if null_succeeds && object_type.type_.is_nullable() {
                // The cast only succeeds in case of null.
                self.gasm.initialize_effect_control(effect, control);
                self.set_type(self.gasm.is_null(object, object_type.type_), WASM_I32.to_value_type())
            } else {
                // The cast never succeeds.
                self.set_type(self.gasm.int32_constant(0), WASM_I32.to_value_type())
            };
            self.replace_with_value(node, condition, Ptr::null(), Ptr::null());
            node.kill();
            return AdvancedReducer::replace(condition);
        }
        // TODO(12166): Think about modules below if we have cross-module inlining.

        // Update the from-type in the type cast.
        let current_config =
            *op_parameter::<WasmTypeCheckConfig, OpEqualTo<WasmTypeCheckConfig>, OpHash<WasmTypeCheckConfig>>(
                node.op(),
            );
        NodeProperties::change_op(
            node,
            self.gasm.simplified().wasm_type_check(WasmTypeCheckConfig {
                from: object_type.type_,
                to: current_config.to,
                exactness: current_config.exactness,
            }),
        );
        self.take_states_from_first_control(node)
    }

    pub unsafe fn reduce_wasm_type_check_abstract(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::WasmTypeCheckAbstract));
        let object = NodeProperties::get_value_input(node, 0);
        let effect = NodeProperties::get_effect_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        let config = *op_parameter::<WasmTypeCheckConfig, OpEqualTo<WasmTypeCheckConfig>, OpHash<WasmTypeCheckConfig>>(
            node.op(),
        );
        let object_type = self.object_type_from_context(object, control, false);
        if object_type.type_.is_uninhabited() {
            return Reducer::no_change();
        }
        let null_succeeds = config.to.is_nullable();
        if is_heap_subtype_of(object_type.type_.heap_type(), config.to.heap_type(), object_type.module) {
            // Type cast will fail only on null.
            self.gasm.initialize_effect_control(effect, control);
            let condition = self.set_type(
                if object_type.type_.is_nullable() && !null_succeeds {
                    self.gasm.is_not_null(object, object_type.type_)
                } else {
                    self.gasm.int32_constant(1)
                },
                WASM_I32.to_value_type(),
            );
            self.replace_with_value(node, condition, Ptr::null(), Ptr::null());
            node.kill();
            return AdvancedReducer::replace(condition);
        }
        // This can never result from user code, only from internal shortcuts,
        // e.g. when using externrefs as strings.
        let implicit_internalize = WASM_EXTERN_REF.eq(config.from.as_nullable(Nullability::Nullable))
            && is_heap_subtype_of(config.to.heap_type(), WASM_ANY_REF.to_heap_type(), object_type.module);
        if !implicit_internalize
            && heap_types_unrelated(object_type.type_.heap_type(), config.to.heap_type(), object_type.module)
        {
            let condition: Ptr<Node> = if null_succeeds && object_type.type_.is_nullable() {
                // The cast only succeeds in case of null.
                self.gasm.initialize_effect_control(effect, control);
                self.set_type(self.gasm.is_null(object, object_type.type_), WASM_I32.to_value_type())
            } else {
                // The cast never succeeds.
                self.set_type(self.gasm.int32_constant(0), WASM_I32.to_value_type())
            };
            self.replace_with_value(node, condition, Ptr::null(), Ptr::null());
            node.kill();
            return AdvancedReducer::replace(condition);
        }
        // Update the from-type in the type cast.
        NodeProperties::change_op(
            node,
            self.gasm.simplified().wasm_type_check_abstract(WasmTypeCheckConfig {
                from: object_type.type_,
                to: config.to,
                exactness: config.exactness,
            }),
        );
        self.take_states_from_first_control(node)
    }

    pub unsafe fn update_source_position(&self, new_node: Ptr<Node>, old_node: Ptr<Node>) {
        if !self.source_position_table.is_null() {
            let position = self.source_position_table.get_source_position(old_node);
            rt::dcheck!(position.script_offset() != NO_SOURCE_POSITION);
            self.source_position_table.set_source_position(new_node, position);
        }
    }
}
