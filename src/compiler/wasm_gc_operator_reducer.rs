// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/wasm-gc-operator-reducer.cc, src/compiler/wasm-gc-operator-reducer.h

use crate::src::compiler::common_operator::{CommonOperatorBuilder, TypeGuardTypeOf, trap_id};
use crate::src::compiler::compiler_source_position_table::SourcePositionTable;
use crate::src::compiler::control_path_state::{AdvancedReducerWithControlPathState, ControlPathState};
use crate::src::compiler::graph_assembler::GraphAssembler;
use crate::src::compiler::graph_reducer::{AdvancedReducer, AdvancedReducer_Editor, Reducer, Reduction};
use crate::src::compiler::machine_graph::MachineGraph;
use crate::src::compiler::node::{Node, Node_Inputs_const_iterator};
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcode;
use crate::src::compiler::operator::{OpParameter, Operator, compiler_OpEqualTo_686cf, compiler_OpHash_b52b5};
use crate::src::compiler::simplified_operator::{SimplifiedOperatorBuilder, WasmFieldInfo};
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turbofan_types::Type;
use crate::src::compiler::wasm_compiler_definitions::{WasmTypeCheckConfig, kWithoutNullCheck};
use crate::src::compiler::wasm_graph_assembler::WasmGraphAssembler;
use crate::src::wasm::value_type::{ValueType, kNullable, kWasmAnyRef, kWasmExternRef, kWasmI32, kWasmVoid};
use crate::src::wasm::wasm_module::WasmModule;
use crate::src::wasm::wasm_subtyping::{HeapTypesUnrelated, IsHeapSubtypeOf, ToNullSentinel, TypeInModule};
use crate::src::zone::zone::Zone;

impl WasmGCOperatorReducer {
    pub unsafe fn ctor(
        this: *mut Self,
        editor: *mut AdvancedReducer_Editor,
        temp_zone_: *mut Zone,
        mcgraph: *mut MachineGraph,
        module: *const WasmModule,
        source_position_table: *mut SourcePositionTable,
    ) {
        *(this as *mut AdvancedReducerWithControlPathState<NodeWithType, 1>) =
            AdvancedReducerWithControlPathState::<NodeWithType, 1>::compiler_new_Editor_ptr_Zone_ptr_TFGraph_ptr_b2eb5(
                editor,
                temp_zone_,
                MachineGraph::graph(mcgraph),
            );
        *(this as *mut *const rt::Table) = &raw const WasmGCOperatorReducer_VTABLE.0.0.slots as *const rt::Table;
        (*this).mcgraph_ = mcgraph;
        WasmGraphAssembler::ctor(&raw mut (*this).gasm_, mcgraph, MachineGraph::zone(mcgraph));
        (*this).module_ = module;
        (*this).source_position_table_ = source_position_table;
    }

    pub unsafe fn Reduce(this: *mut Self, node: *mut Node) -> Reduction {
        match Node::opcode(node) {
            IrOpcode::kStart => Self::ReduceStart(this, node),
            IrOpcode::kWasmStructGet | IrOpcode::kWasmStructSet => Self::ReduceWasmStructOperation(this, node),
            IrOpcode::kWasmArrayLength => Self::ReduceWasmArrayLength(this, node),
            IrOpcode::kAssertNotNull => Self::ReduceAssertNotNull(this, node),
            IrOpcode::kIsNull | IrOpcode::kIsNotNull => Self::ReduceCheckNull(this, node),
            IrOpcode::kWasmTypeCheck => Self::ReduceWasmTypeCheck(this, node),
            IrOpcode::kWasmTypeCheckAbstract => Self::ReduceWasmTypeCheckAbstract(this, node),
            IrOpcode::kWasmTypeCast => Self::ReduceWasmTypeCast(this, node),
            IrOpcode::kWasmTypeCastAbstract => Self::ReduceWasmTypeCastAbstract(this, node),
            IrOpcode::kTypeGuard => Self::ReduceTypeGuard(this, node),
            IrOpcode::kWasmAnyConvertExtern => Self::ReduceWasmAnyConvertExtern(this, node),
            IrOpcode::kMerge => Self::ReduceMerge(this, node),
            IrOpcode::kIfTrue => Self::ReduceIf(this, node, true),
            IrOpcode::kIfFalse => Self::ReduceIf(this, node, false),
            IrOpcode::kDead => Reducer::NoChange(),
            IrOpcode::kLoop => AdvancedReducerWithControlPathState::<NodeWithType, 1>::compiler_TakeStatesFromFirstControl_Node_ptr_d657b(this as *mut AdvancedReducerWithControlPathState<NodeWithType, 1>, node),
            _ => if Operator::ControlOutputCount(Node::op(node)) > 0 { AdvancedReducerWithControlPathState::<NodeWithType, 1>::compiler_TakeStatesFromFirstControl_Node_ptr_d657b(this as *mut AdvancedReducerWithControlPathState<NodeWithType, 1>, node) } else { Reducer::NoChange() }
        }
    }
}

pub unsafe fn InDeadBranch(node: *mut Node) -> bool {
    Node::opcode(node) == IrOpcode::kDead
        || Node::opcode(node) == IrOpcode::kDeadValue
        || Type::AsWasm(&NodeProperties::GetType(node)).type_.base.is_uninhabited()
}

pub unsafe fn GetAlias(node: *mut Node) -> *mut Node {
    match Node::opcode(node) {
        IrOpcode::kWasmTypeCast | IrOpcode::kWasmTypeCastAbstract | IrOpcode::kTypeGuard | IrOpcode::kAssertNotNull => {
            NodeProperties::GetValueInput(node, 0)
        }
        _ => std::ptr::null_mut::<Node>(),
    }
}

pub unsafe fn Intersection(type1: TypeInModule, type2: TypeInModule) -> TypeInModule {
    crate::src::wasm::wasm_subtyping::Intersection(type1.type_, type2.type_, type1.module)
}

impl WasmGCOperatorReducer {
    pub unsafe fn SetType(this: *mut Self, node: *mut Node, type_: ValueType) -> *mut Node {
        NodeProperties::SetType(node, Type::Wasm_ValueType(type_, (*this).module_, TFGraph::zone(Self::graph(this))));
        node
    }

    pub unsafe fn UpdateNodeAndAliasesTypes(
        this: *mut Self,
        state_owner: *mut Node,
        parent_state: ControlPathState<NodeWithType, 1>,
        node: *mut Node,
        type_: TypeInModule,
        mut in_new_block: bool,
    ) -> Reduction {
        let mut previous_knowledge =
            AdvancedReducerWithControlPathState::<NodeWithType, 1>::compiler_GetState_Node_ptr_75219(
                this as *mut AdvancedReducerWithControlPathState<NodeWithType, 1>,
                state_owner,
            );
        if !ControlPathState::<NodeWithType, 1>::IsEmpty(&raw mut previous_knowledge) {
            let mut current_info = ControlPathState::<NodeWithType, 1>::compiler_LookupState_Node_ptr_const_09330(
                &raw const previous_knowledge,
                node,
            );
            if NodeWithType::IsSet(&raw mut current_info) && current_info.type_.op_eq(type_) {
                return Reducer::NoChange();
            }
        }
        let mut current = node;
        let mut current_state = parent_state;
        while !current.is_null() {
            AdvancedReducerWithControlPathState::<NodeWithType, 1>::UpdateStates_Node_ptr(
                this as *mut AdvancedReducerWithControlPathState<NodeWithType, 1>,
                state_owner,
                current_state,
                current,
                NodeWithType::new_Node_ptr(current, type_),
                in_new_block,
            );
            current = GetAlias(current);
            current_state = AdvancedReducerWithControlPathState::<NodeWithType, 1>::compiler_GetState_Node_ptr_75219(
                this as *mut AdvancedReducerWithControlPathState<NodeWithType, 1>,
                state_owner,
            );
            in_new_block = false;
        }
        Reducer::Changed(state_owner)
    }

    pub unsafe fn ReduceStart(this: *mut Self, node: *mut Node) -> Reduction {
        AdvancedReducerWithControlPathState::<NodeWithType, 1>::UpdateStates(
            this as *mut AdvancedReducerWithControlPathState<NodeWithType, 1>,
            node,
            ControlPathState::<NodeWithType, 1>::compiler_new_Zone_ptr_24ff7(AdvancedReducerWithControlPathState::<
                NodeWithType,
                1,
            >::zone(
                this as *mut AdvancedReducerWithControlPathState<NodeWithType, 1>,
            )),
        )
    }

    /// Returns the intersection of the type marked on {object} and the type
    /// information about object tracked on {control}'s control path (if present).
    /// If {allow_non_wasm}, we bail out if the object's type is not a wasm type
    /// by returning bottom.
    pub unsafe fn ObjectTypeFromContext(
        this: *mut Self,
        mut object: *mut Node,
        control: *mut Node,
        allow_non_wasm: bool,
    ) -> TypeInModule {
        if Node::opcode(object) == IrOpcode::kDead || Node::opcode(object) == IrOpcode::kDeadValue {
            return TypeInModule::new();
        }
        if !AdvancedReducerWithControlPathState::<NodeWithType, 1>::IsReduced(
            this as *mut AdvancedReducerWithControlPathState<NodeWithType, 1>,
            control,
        ) {
            return TypeInModule::new();
        }
        if allow_non_wasm && !NodeProperties::IsTyped(object) {
            return TypeInModule::new();
        }
        let raw_type = NodeProperties::GetType(object);
        if allow_non_wasm && !raw_type.IsWasm() {
            return TypeInModule::new();
        }
        let type_from_node = Type::AsWasm(&raw const raw_type);
        let state = AdvancedReducerWithControlPathState::<NodeWithType, 1>::compiler_GetState_Node_ptr_75219(
            this as *mut AdvancedReducerWithControlPathState<NodeWithType, 1>,
            control,
        );
        let mut type_from_state =
            ControlPathState::<NodeWithType, 1>::compiler_LookupState_Node_ptr_const_09330(&raw const state, object);
        // We manually resolve TypeGuard aliases in the state.
        while Node::opcode(object) == IrOpcode::kTypeGuard && !NodeWithType::IsSet(&raw mut type_from_state) {
            object = NodeProperties::GetValueInput(object, 0);
            type_from_state = ControlPathState::<NodeWithType, 1>::compiler_LookupState_Node_ptr_const_09330(
                &raw const state,
                object,
            );
        }
        if !NodeWithType::IsSet(&raw mut type_from_state) {
            return type_from_node;
        }
        Intersection(type_from_node, type_from_state.type_)
    }

    pub unsafe fn ReduceWasmStructOperation(this: *mut Self, node: *mut Node) -> Reduction {
        let control = NodeProperties::GetControlInput(node, 0);
        if !AdvancedReducerWithControlPathState::<NodeWithType, 1>::IsReduced(
            this as *mut AdvancedReducerWithControlPathState<NodeWithType, 1>,
            control,
        ) {
            return Reducer::NoChange();
        }
        let object = NodeProperties::GetValueInput(node, 0);
        let mut object_type = Self::ObjectTypeFromContext(this, object, control, false);
        if object_type.type_.base.is_uninhabited() {
            return Reducer::NoChange();
        }
        if object_type.type_.base.is_non_nullable() {
            // If the object is known to be non-nullable in the context, remove the null
            // check.
            let op_params = *OpParameter::<
                WasmFieldInfo,
                compiler_OpEqualTo_686cf<WasmFieldInfo>,
                compiler_OpHash_b52b5<WasmFieldInfo>,
            >(Node::op(node));
            let new_op: *const Operator = if Node::opcode(node) == IrOpcode::kWasmStructGet {
                SimplifiedOperatorBuilder::WasmStructGet(
                    Self::simplified(this),
                    op_params.type_,
                    op_params.field_index,
                    op_params.is_signed,
                    kWithoutNullCheck,
                )
            } else {
                SimplifiedOperatorBuilder::WasmStructSet(
                    Self::simplified(this),
                    op_params.type_,
                    op_params.field_index,
                    kWithoutNullCheck,
                )
            };
            NodeProperties::ChangeOp(node, new_op);
        }
        object_type.type_ = object_type.type_.AsNonNull();
        Self::UpdateNodeAndAliasesTypes(
            this,
            node,
            AdvancedReducerWithControlPathState::<NodeWithType, 1>::compiler_GetState_Node_ptr_75219(
                this as *mut AdvancedReducerWithControlPathState<NodeWithType, 1>,
                control,
            ),
            object,
            object_type,
            false,
        )
    }

    pub unsafe fn ReduceWasmArrayLength(this: *mut Self, node: *mut Node) -> Reduction {
        let control = NodeProperties::GetControlInput(node, 0);
        if !AdvancedReducerWithControlPathState::<NodeWithType, 1>::IsReduced(
            this as *mut AdvancedReducerWithControlPathState<NodeWithType, 1>,
            control,
        ) {
            return Reducer::NoChange();
        }
        let object = NodeProperties::GetValueInput(node, 0);
        let mut object_type = Self::ObjectTypeFromContext(this, object, control, false);
        if object_type.type_.base.is_uninhabited() {
            return Reducer::NoChange();
        }
        if object_type.type_.base.is_non_nullable() {
            // If the object is known to be non-nullable in the context, remove the null
            // check.
            let new_op = SimplifiedOperatorBuilder::WasmArrayLength(Self::simplified(this), kWithoutNullCheck);
            NodeProperties::ChangeOp(node, new_op);
        }
        object_type.type_ = object_type.type_.AsNonNull();
        Self::UpdateNodeAndAliasesTypes(
            this,
            node,
            AdvancedReducerWithControlPathState::<NodeWithType, 1>::compiler_GetState_Node_ptr_75219(
                this as *mut AdvancedReducerWithControlPathState<NodeWithType, 1>,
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
    pub unsafe fn ReduceIf(this: *mut Self, node: *mut Node, condition: bool) -> Reduction {
        let branch = NodeProperties::GetControlInput(node, 0);
        if Node::opcode(branch) == IrOpcode::kDead {
            return Reducer::NoChange();
        }
        if !AdvancedReducerWithControlPathState::<NodeWithType, 1>::IsReduced(
            this as *mut AdvancedReducerWithControlPathState<NodeWithType, 1>,
            branch,
        ) {
            return Reducer::NoChange();
        }
        let parent_state = AdvancedReducerWithControlPathState::<NodeWithType, 1>::compiler_GetState_Node_ptr_75219(
            this as *mut AdvancedReducerWithControlPathState<NodeWithType, 1>,
            branch,
        );
        let condition_node = NodeProperties::GetValueInput(branch, 0);
        match Node::opcode(condition_node) {
            IrOpcode::kWasmTypeCheck | IrOpcode::kWasmTypeCheckAbstract => 'switch: {
                if !condition {
                    break 'switch;
                }
                let object = NodeProperties::GetValueInput(condition_node, 0);
                let mut object_type = Self::ObjectTypeFromContext(this, object, branch, false);
                if object_type.type_.base.is_uninhabited() {
                    return Reducer::NoChange();
                }
                let to_type = (*OpParameter::<
                    WasmTypeCheckConfig,
                    compiler_OpEqualTo_686cf<WasmTypeCheckConfig>,
                    compiler_OpHash_b52b5<WasmTypeCheckConfig>,
                >(Node::op(condition_node)))
                .to;
                let new_type =
                    crate::src::wasm::wasm_subtyping::Intersection(object_type.type_, to_type, (*this).module_);
                return Self::UpdateNodeAndAliasesTypes(this, node, parent_state, object, new_type, true);
            }
            IrOpcode::kIsNull | IrOpcode::kIsNotNull => {
                let object = NodeProperties::GetValueInput(condition_node, 0);
                let control = NodeProperties::GetControlInput(condition_node, 0);
                let mut object_type = Self::ObjectTypeFromContext(this, object, control, false);
                if object_type.type_.base.is_uninhabited() {
                    return Reducer::NoChange();
                }
                // If the checked value is null, narrow the type to the corresponding
                // null type, otherwise to a non-null reference.
                let is_null = condition == (Node::opcode(condition_node) == IrOpcode::kIsNull);
                object_type.type_ = if is_null { ToNullSentinel(object_type) } else { object_type.type_.AsNonNull() };
                return Self::UpdateNodeAndAliasesTypes(this, node, parent_state, object, object_type, true);
            }
            _ => {}
        }
        AdvancedReducerWithControlPathState::<NodeWithType, 1>::compiler_TakeStatesFromFirstControl_Node_ptr_d657b(
            this as *mut AdvancedReducerWithControlPathState<NodeWithType, 1>,
            node,
        )
    }

    pub unsafe fn ReduceMerge(this: *mut Self, node: *mut Node) -> Reduction {
        // Shortcut for the case when we do not know anything about some
        // input.
        let inputs = Node::inputs(node);
        let mut begin_1 = inputs.begin();
        let end_1 = inputs.end();
        while begin_1.op_ne(end_1) {
            let input = begin_1.op_deref();
            if !AdvancedReducerWithControlPathState::<NodeWithType, 1>::IsReduced(
                this as *mut AdvancedReducerWithControlPathState<NodeWithType, 1>,
                input,
            ) {
                return Reducer::NoChange();
            }
            Node_Inputs_const_iterator::op_inc(&raw mut begin_1);
        }
        let mut input_it = inputs.begin();
        let mut types = AdvancedReducerWithControlPathState::<NodeWithType, 1>::compiler_GetState_Node_ptr_75219(
            this as *mut AdvancedReducerWithControlPathState<NodeWithType, 1>,
            input_it.op_deref(),
        );
        Node_Inputs_const_iterator::op_inc(&raw mut input_it);
        let input_end = inputs.end();
        while input_it.op_ne(input_end) {
            // Change the current type block list to a longest common prefix of this
            // state list and the other list. (The common prefix should correspond to
            // the state of the common dominator.)
            // TODO(manoskouk): Consider computing unions for some types.
            ControlPathState::<NodeWithType, 1>::ResetToCommonAncestor(
                &raw mut types,
                AdvancedReducerWithControlPathState::<NodeWithType, 1>::compiler_GetState_Node_ptr_75219(
                    this as *mut AdvancedReducerWithControlPathState<NodeWithType, 1>,
                    input_it.op_deref(),
                ),
            );
            Node_Inputs_const_iterator::op_inc(&raw mut input_it);
        }
        AdvancedReducerWithControlPathState::<NodeWithType, 1>::UpdateStates(
            this as *mut AdvancedReducerWithControlPathState<NodeWithType, 1>,
            node,
            types,
        )
    }

    pub unsafe fn ReduceAssertNotNull(this: *mut Self, node: *mut Node) -> Reduction {
        let object = NodeProperties::GetValueInput(node, 0);
        let control = NodeProperties::GetControlInput(node, 0);
        let mut object_type = Self::ObjectTypeFromContext(this, object, control, false);
        if object_type.type_.base.is_uninhabited() {
            return Reducer::NoChange();
        }
        // Optimize the check away if the argument is known to be non-null.
        if object_type.type_.base.is_non_nullable() {
            // First, relax control.
            AdvancedReducer::ReplaceWithValue(this as *mut AdvancedReducer, node, node, node, control);
            // Use a TypeGuard node to not lose any type information.
            NodeProperties::ChangeOp(
                node,
                CommonOperatorBuilder::TypeGuard(Self::common(this), NodeProperties::GetType(node)),
            );
            return Reducer::Changed(node);
        }
        object_type.type_ = object_type.type_.AsNonNull();
        Self::UpdateNodeAndAliasesTypes(
            this,
            node,
            AdvancedReducerWithControlPathState::<NodeWithType, 1>::compiler_GetState_Node_ptr_75219(
                this as *mut AdvancedReducerWithControlPathState<NodeWithType, 1>,
                control,
            ),
            node,
            object_type,
            false,
        )
    }

    pub unsafe fn ReduceCheckNull(this: *mut Self, node: *mut Node) -> Reduction {
        let object = NodeProperties::GetValueInput(node, 0);
        let control = NodeProperties::GetControlInput(node, 0);
        let object_type = Self::ObjectTypeFromContext(this, object, control, false);
        if object_type.type_.base.is_uninhabited() {
            return Reducer::NoChange();
        }
        // Optimize the check away if the argument is known to be non-null.
        if object_type.type_.base.is_non_nullable() {
            AdvancedReducer::ReplaceWithValue(
                this as *mut AdvancedReducer,
                node,
                Self::SetType(
                    this,
                    GraphAssembler::Int32Constant(
                        &raw mut (*this).gasm_.base,
                        if Node::opcode(node) == IrOpcode::kIsNull { 0 } else { 1 },
                    ),
                    kWasmI32.to_ValueType(),
                ),
                std::ptr::null_mut::<Node>(),
                std::ptr::null_mut::<Node>(),
            );
            Node::Kill(node);
            // Irrelevant replacement.
            return AdvancedReducer::Replace(object);
        }
        // Optimize the check away if the argument is known to be null.
        if Node::opcode(object) == IrOpcode::kNull {
            AdvancedReducer::ReplaceWithValue(
                this as *mut AdvancedReducer,
                node,
                Self::SetType(
                    this,
                    GraphAssembler::Int32Constant(
                        &raw mut (*this).gasm_.base,
                        if Node::opcode(node) == IrOpcode::kIsNull { 1 } else { 0 },
                    ),
                    kWasmI32.to_ValueType(),
                ),
                std::ptr::null_mut::<Node>(),
                std::ptr::null_mut::<Node>(),
            );
            Node::Kill(node);
            // Irrelevant replacement.
            return AdvancedReducer::Replace(object);
        }
        Reducer::NoChange()
    }

    pub unsafe fn ReduceWasmAnyConvertExtern(this: *mut Self, node: *mut Node) -> Reduction {
        // Remove redundant any.convert_extern(extern.convert_any(...)) pattern.
        let mut input = NodeProperties::GetValueInput(node, 0);
        while Node::opcode(input) == IrOpcode::kTypeGuard {
            input = NodeProperties::GetValueInput(input, 0);
        }
        if Node::opcode(input) == IrOpcode::kDead || Node::opcode(input) == IrOpcode::kDeadValue {
            return Reducer::NoChange();
        }
        if Node::opcode(input) == IrOpcode::kWasmExternConvertAny {
            // "Skip" the extern.convert_any which doesn't have an effect on the value.
            input = NodeProperties::GetValueInput(input, 0);
            AdvancedReducer::ReplaceWithValue(
                this as *mut AdvancedReducer,
                node,
                input,
                std::ptr::null_mut::<Node>(),
                std::ptr::null_mut::<Node>(),
            );
            Node::Kill(node);
            return AdvancedReducer::Replace(input);
        }
        AdvancedReducerWithControlPathState::<NodeWithType, 1>::compiler_TakeStatesFromFirstControl_Node_ptr_d657b(
            this as *mut AdvancedReducerWithControlPathState<NodeWithType, 1>,
            node,
        )
    }

    pub unsafe fn ReduceTypeGuard(this: *mut Self, node: *mut Node) -> Reduction {
        let control = NodeProperties::GetControlInput(node, 0);
        let object = NodeProperties::GetValueInput(node, 0);
        // Since TypeGuards can be generated for JavaScript, and this phase is run
        // for wasm-into-JS inlining, we cannot assume the object has a wasm type.
        let object_type = Self::ObjectTypeFromContext(this, object, control, /* allow_non_wasm = */ true);
        if object_type.type_.base.is_uninhabited() {
            return Reducer::NoChange();
        }
        let guarded_type = TypeGuardTypeOf(Node::op(node));
        if !guarded_type.IsWasm() {
            return Reducer::NoChange();
        }
        let new_type = Intersection(object_type, Type::AsWasm(&raw const guarded_type));
        Self::UpdateNodeAndAliasesTypes(
            this,
            node,
            AdvancedReducerWithControlPathState::<NodeWithType, 1>::compiler_GetState_Node_ptr_75219(
                this as *mut AdvancedReducerWithControlPathState<NodeWithType, 1>,
                control,
            ),
            node,
            new_type,
            false,
        )
    }

    pub unsafe fn ReduceWasmTypeCast(this: *mut Self, node: *mut Node) -> Reduction {
        let effect = NodeProperties::GetEffectInput(node, 0);
        let control = NodeProperties::GetControlInput(node, 0);
        let object = NodeProperties::GetValueInput(node, 0);
        let rtt = NodeProperties::GetValueInput(node, 1);
        let object_type = Self::ObjectTypeFromContext(this, object, control, false);
        if object_type.type_.base.is_uninhabited() {
            return Reducer::NoChange();
        }
        if InDeadBranch(rtt) {
            return Reducer::NoChange();
        }
        let rtt_type = Type::AsWasm(&NodeProperties::GetType(rtt));
        let to_nullable = (*OpParameter::<
            WasmTypeCheckConfig,
            compiler_OpEqualTo_686cf<WasmTypeCheckConfig>,
            compiler_OpHash_b52b5<WasmTypeCheckConfig>,
        >(Node::op(node)))
        .to
        .base
        .is_nullable();
        if IsHeapSubtypeOf(object_type.type_.heap_type(), rtt_type.type_.heap_type(), object_type.module) {
            if to_nullable {
                // Type cast will always succeed. Turn it into a TypeGuard to not lose any
                // type information.
                // First, relax control.
                AdvancedReducer::ReplaceWithValue(this as *mut AdvancedReducer, node, node, node, control);
                // Remove rtt input.
                Node::RemoveInput(node, 1);
                NodeProperties::ChangeOp(
                    node,
                    CommonOperatorBuilder::TypeGuard(Self::common(this), NodeProperties::GetType(node)),
                );
                return Reducer::Changed(node);
            } else {
                GraphAssembler::InitializeEffectControl(&raw mut (*this).gasm_.base, effect, control);
                let assert_not_null = WasmGraphAssembler::AssertNotNull(
                    &raw mut (*this).gasm_,
                    object,
                    object_type.type_,
                    trap_id::kTrapIllegalCast,
                );
                Self::UpdateSourcePosition(this, assert_not_null, node);
                return AdvancedReducer::Replace(Self::SetType(this, assert_not_null, object_type.type_.AsNonNull()));
            }
        }
        if HeapTypesUnrelated(object_type.type_.heap_type(), rtt_type.type_.heap_type(), object_type.module) {
            GraphAssembler::InitializeEffectControl(&raw mut (*this).gasm_.base, effect, control);
            // A cast between unrelated types can only succeed if the argument is null.
            // Otherwise, it always fails.
            let non_trapping_condition: *mut Node = if object_type.type_.base.is_nullable() && to_nullable {
                WasmGraphAssembler::IsNull(&raw mut (*this).gasm_, object, object_type.type_)
            } else {
                GraphAssembler::Int32Constant(&raw mut (*this).gasm_.base, 0)
            };
            WasmGraphAssembler::TrapUnless(
                &raw mut (*this).gasm_,
                Self::SetType(this, non_trapping_condition, kWasmI32.to_ValueType()),
                trap_id::kTrapIllegalCast,
            );
            Self::UpdateSourcePosition(
                this,
                GraphAssembler::effect(&raw const (*this).gasm_.base).base.to_Node_ptr(),
                node,
            );
            let null_node = Self::SetType(
                this,
                WasmGraphAssembler::Null(&raw mut (*this).gasm_, object_type.type_),
                ToNullSentinel(object_type),
            );
            AdvancedReducer::ReplaceWithValue(
                this as *mut AdvancedReducer,
                node,
                null_node,
                GraphAssembler::effect(&raw const (*this).gasm_.base).base.to_Node_ptr(),
                GraphAssembler::control(&raw const (*this).gasm_.base).base.to_Node_ptr(),
            );
            Node::Kill(node);
            return AdvancedReducer::Replace(null_node);
        }
        // Update the from-type in the type cast.
        let current_config = *OpParameter::<
            WasmTypeCheckConfig,
            compiler_OpEqualTo_686cf<WasmTypeCheckConfig>,
            compiler_OpHash_b52b5<WasmTypeCheckConfig>,
        >(Node::op(node));
        NodeProperties::ChangeOp(
            node,
            SimplifiedOperatorBuilder::WasmTypeCast(
                WasmGraphAssembler::simplified(&raw mut (*this).gasm_),
                WasmTypeCheckConfig {
                    from: object_type.type_,
                    to: current_config.to,
                    exactness: current_config.exactness,
                },
            ),
        );
        let new_type = crate::src::wasm::wasm_subtyping::Intersection(
            object_type.type_,
            rtt_type.type_.AsNullable(kNullable),
            (*this).module_,
        );
        Self::UpdateNodeAndAliasesTypes(
            this,
            node,
            AdvancedReducerWithControlPathState::<NodeWithType, 1>::compiler_GetState_Node_ptr_75219(
                this as *mut AdvancedReducerWithControlPathState<NodeWithType, 1>,
                control,
            ),
            node,
            new_type,
            false,
        )
    }

    pub unsafe fn ReduceWasmTypeCastAbstract(this: *mut Self, node: *mut Node) -> Reduction {
        let effect = NodeProperties::GetEffectInput(node, 0);
        let control = NodeProperties::GetControlInput(node, 0);
        let object = NodeProperties::GetValueInput(node, 0);
        let config = *OpParameter::<
            WasmTypeCheckConfig,
            compiler_OpEqualTo_686cf<WasmTypeCheckConfig>,
            compiler_OpHash_b52b5<WasmTypeCheckConfig>,
        >(Node::op(node));
        let object_type = Self::ObjectTypeFromContext(this, object, control, false);
        if object_type.type_.base.is_uninhabited() {
            return Reducer::NoChange();
        }
        let to_nullable = config.to.base.is_nullable();
        if IsHeapSubtypeOf(object_type.type_.heap_type(), config.to.heap_type(), object_type.module) {
            if to_nullable || object_type.type_.base.is_non_nullable() {
                // Type cast will always succeed. Turn it into a TypeGuard to not lose any
                // type information.
                // First, relax control.
                AdvancedReducer::ReplaceWithValue(this as *mut AdvancedReducer, node, node, node, control);
                NodeProperties::ChangeOp(
                    node,
                    CommonOperatorBuilder::TypeGuard(Self::common(this), NodeProperties::GetType(node)),
                );
                return Reducer::Changed(node);
            } else {
                GraphAssembler::InitializeEffectControl(&raw mut (*this).gasm_.base, effect, control);
                let assert_not_null = WasmGraphAssembler::AssertNotNull(
                    &raw mut (*this).gasm_,
                    object,
                    object_type.type_,
                    trap_id::kTrapIllegalCast,
                );
                Self::UpdateSourcePosition(this, assert_not_null, node);
                return AdvancedReducer::Replace(Self::SetType(this, assert_not_null, object_type.type_.AsNonNull()));
            }
        }
        if HeapTypesUnrelated(object_type.type_.heap_type(), config.to.heap_type(), object_type.module) {
            GraphAssembler::InitializeEffectControl(&raw mut (*this).gasm_.base, effect, control);
            // A cast between unrelated types can only succeed if the argument is null.
            // Otherwise, it always fails.
            let non_trapping_condition: *mut Node = if object_type.type_.base.is_nullable() && to_nullable {
                WasmGraphAssembler::IsNull(&raw mut (*this).gasm_, object, object_type.type_)
            } else {
                GraphAssembler::Int32Constant(&raw mut (*this).gasm_.base, 0)
            };
            WasmGraphAssembler::TrapUnless(
                &raw mut (*this).gasm_,
                Self::SetType(this, non_trapping_condition, kWasmI32.to_ValueType()),
                trap_id::kTrapIllegalCast,
            );
            Self::UpdateSourcePosition(
                this,
                GraphAssembler::effect(&raw const (*this).gasm_.base).base.to_Node_ptr(),
                node,
            );
            let null_node = Self::SetType(
                this,
                WasmGraphAssembler::Null(&raw mut (*this).gasm_, object_type.type_),
                ToNullSentinel(object_type),
            );
            AdvancedReducer::ReplaceWithValue(
                this as *mut AdvancedReducer,
                node,
                null_node,
                GraphAssembler::effect(&raw const (*this).gasm_.base).base.to_Node_ptr(),
                GraphAssembler::control(&raw const (*this).gasm_.base).base.to_Node_ptr(),
            );
            Node::Kill(node);
            return AdvancedReducer::Replace(null_node);
        }
        // Update the from-type in the type cast.
        NodeProperties::ChangeOp(
            node,
            SimplifiedOperatorBuilder::WasmTypeCastAbstract(
                WasmGraphAssembler::simplified(&raw mut (*this).gasm_),
                WasmTypeCheckConfig { from: object_type.type_, to: config.to, exactness: config.exactness },
            ),
        );
        let new_type = crate::src::wasm::wasm_subtyping::Intersection(object_type.type_, config.to, (*this).module_);
        Self::UpdateNodeAndAliasesTypes(
            this,
            node,
            AdvancedReducerWithControlPathState::<NodeWithType, 1>::compiler_GetState_Node_ptr_75219(
                this as *mut AdvancedReducerWithControlPathState<NodeWithType, 1>,
                control,
            ),
            node,
            new_type,
            false,
        )
    }

    pub unsafe fn ReduceWasmTypeCheck(this: *mut Self, node: *mut Node) -> Reduction {
        let object = NodeProperties::GetValueInput(node, 0);
        let rtt = NodeProperties::GetValueInput(node, 1);
        let effect = NodeProperties::GetEffectInput(node, 0);
        let control = NodeProperties::GetControlInput(node, 0);
        let object_type = Self::ObjectTypeFromContext(this, object, control, false);
        if object_type.type_.base.is_uninhabited() {
            return Reducer::NoChange();
        }
        if InDeadBranch(rtt) {
            return Reducer::NoChange();
        }
        let rtt_type = Type::AsWasm(&NodeProperties::GetType(rtt));
        if IsHeapSubtypeOf(object_type.type_.heap_type(), rtt_type.type_.heap_type(), object_type.module) {
            let null_succeeds = (*OpParameter::<
                WasmTypeCheckConfig,
                compiler_OpEqualTo_686cf<WasmTypeCheckConfig>,
                compiler_OpHash_b52b5<WasmTypeCheckConfig>,
            >(Node::op(node)))
            .to
            .base
            .is_nullable();
            // Type cast will fail only on null.
            GraphAssembler::InitializeEffectControl(&raw mut (*this).gasm_.base, effect, control);
            let condition = Self::SetType(
                this,
                if object_type.type_.base.is_nullable() && !null_succeeds {
                    WasmGraphAssembler::IsNotNull(&raw mut (*this).gasm_, object, object_type.type_)
                } else {
                    GraphAssembler::Int32Constant(&raw mut (*this).gasm_.base, 1)
                },
                kWasmI32.to_ValueType(),
            );
            AdvancedReducer::ReplaceWithValue(
                this as *mut AdvancedReducer,
                node,
                condition,
                std::ptr::null_mut::<Node>(),
                std::ptr::null_mut::<Node>(),
            );
            Node::Kill(node);
            return AdvancedReducer::Replace(condition);
        }
        if HeapTypesUnrelated(object_type.type_.heap_type(), rtt_type.type_.heap_type(), object_type.module) {
            let null_succeeds = (*OpParameter::<
                WasmTypeCheckConfig,
                compiler_OpEqualTo_686cf<WasmTypeCheckConfig>,
                compiler_OpHash_b52b5<WasmTypeCheckConfig>,
            >(Node::op(node)))
            .to
            .base
            .is_nullable();
            let condition: *mut Node = if null_succeeds && object_type.type_.base.is_nullable() {
                // The cast only succeeds in case of null.
                GraphAssembler::InitializeEffectControl(&raw mut (*this).gasm_.base, effect, control);
                Self::SetType(
                    this,
                    WasmGraphAssembler::IsNull(&raw mut (*this).gasm_, object, object_type.type_),
                    kWasmI32.to_ValueType(),
                )
            } else {
                // The cast never succeeds.
                Self::SetType(
                    this,
                    GraphAssembler::Int32Constant(&raw mut (*this).gasm_.base, 0),
                    kWasmI32.to_ValueType(),
                )
            };
            AdvancedReducer::ReplaceWithValue(
                this as *mut AdvancedReducer,
                node,
                condition,
                std::ptr::null_mut::<Node>(),
                std::ptr::null_mut::<Node>(),
            );
            Node::Kill(node);
            return AdvancedReducer::Replace(condition);
        }
        // TODO(12166): Think about modules below if we have cross-module inlining.

        // Update the from-type in the type cast.
        let current_config = *OpParameter::<
            WasmTypeCheckConfig,
            compiler_OpEqualTo_686cf<WasmTypeCheckConfig>,
            compiler_OpHash_b52b5<WasmTypeCheckConfig>,
        >(Node::op(node));
        NodeProperties::ChangeOp(
            node,
            SimplifiedOperatorBuilder::WasmTypeCheck(
                WasmGraphAssembler::simplified(&raw mut (*this).gasm_),
                WasmTypeCheckConfig {
                    from: object_type.type_,
                    to: current_config.to,
                    exactness: current_config.exactness,
                },
            ),
        );
        AdvancedReducerWithControlPathState::<NodeWithType, 1>::compiler_TakeStatesFromFirstControl_Node_ptr_d657b(
            this as *mut AdvancedReducerWithControlPathState<NodeWithType, 1>,
            node,
        )
    }

    pub unsafe fn ReduceWasmTypeCheckAbstract(this: *mut Self, node: *mut Node) -> Reduction {
        let object = NodeProperties::GetValueInput(node, 0);
        let effect = NodeProperties::GetEffectInput(node, 0);
        let control = NodeProperties::GetControlInput(node, 0);
        let config = *OpParameter::<
            WasmTypeCheckConfig,
            compiler_OpEqualTo_686cf<WasmTypeCheckConfig>,
            compiler_OpHash_b52b5<WasmTypeCheckConfig>,
        >(Node::op(node));
        let object_type = Self::ObjectTypeFromContext(this, object, control, false);
        if object_type.type_.base.is_uninhabited() {
            return Reducer::NoChange();
        }
        let null_succeeds = config.to.base.is_nullable();
        if IsHeapSubtypeOf(object_type.type_.heap_type(), config.to.heap_type(), object_type.module) {
            // Type cast will fail only on null.
            GraphAssembler::InitializeEffectControl(&raw mut (*this).gasm_.base, effect, control);
            let condition = Self::SetType(
                this,
                if object_type.type_.base.is_nullable() && !null_succeeds {
                    WasmGraphAssembler::IsNotNull(&raw mut (*this).gasm_, object, object_type.type_)
                } else {
                    GraphAssembler::Int32Constant(&raw mut (*this).gasm_.base, 1)
                },
                kWasmI32.to_ValueType(),
            );
            AdvancedReducer::ReplaceWithValue(
                this as *mut AdvancedReducer,
                node,
                condition,
                std::ptr::null_mut::<Node>(),
                std::ptr::null_mut::<Node>(),
            );
            Node::Kill(node);
            return AdvancedReducer::Replace(condition);
        }
        // This can never result from user code, only from internal shortcuts,
        // e.g. when using externrefs as strings.
        let implicit_internalize = kWasmExternRef.base.op_eq(config.from.AsNullable(kNullable))
            && IsHeapSubtypeOf(config.to.heap_type(), kWasmAnyRef.to_HeapType(), object_type.module);
        if !implicit_internalize
            && HeapTypesUnrelated(object_type.type_.heap_type(), config.to.heap_type(), object_type.module)
        {
            let condition: *mut Node = if null_succeeds && object_type.type_.base.is_nullable() {
                // The cast only succeeds in case of null.
                GraphAssembler::InitializeEffectControl(&raw mut (*this).gasm_.base, effect, control);
                Self::SetType(
                    this,
                    WasmGraphAssembler::IsNull(&raw mut (*this).gasm_, object, object_type.type_),
                    kWasmI32.to_ValueType(),
                )
            } else {
                // The cast never succeeds.
                Self::SetType(
                    this,
                    GraphAssembler::Int32Constant(&raw mut (*this).gasm_.base, 0),
                    kWasmI32.to_ValueType(),
                )
            };
            AdvancedReducer::ReplaceWithValue(
                this as *mut AdvancedReducer,
                node,
                condition,
                std::ptr::null_mut::<Node>(),
                std::ptr::null_mut::<Node>(),
            );
            Node::Kill(node);
            return AdvancedReducer::Replace(condition);
        }
        // Update the from-type in the type cast.
        NodeProperties::ChangeOp(
            node,
            SimplifiedOperatorBuilder::WasmTypeCheckAbstract(
                WasmGraphAssembler::simplified(&raw mut (*this).gasm_),
                WasmTypeCheckConfig { from: object_type.type_, to: config.to, exactness: config.exactness },
            ),
        );
        AdvancedReducerWithControlPathState::<NodeWithType, 1>::compiler_TakeStatesFromFirstControl_Node_ptr_d657b(
            this as *mut AdvancedReducerWithControlPathState<NodeWithType, 1>,
            node,
        )
    }

    pub unsafe fn UpdateSourcePosition(this: *mut Self, new_node: *mut Node, old_node: *mut Node) {
        if !(*this).source_position_table_.is_null() {
            let position = SourcePositionTable::GetSourcePosition_Node_ptr((*this).source_position_table_, old_node);
            SourcePositionTable::SetSourcePosition((*this).source_position_table_, new_node, position);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeWithType {
    pub node: *mut Node,
    pub type_: TypeInModule,
}

impl NodeWithType {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            node: std::ptr::null_mut::<Node>(),
            type_: TypeInModule::new_ValueType(kWasmVoid.base.to_ValueType(), std::ptr::null::<WasmModule>()),
        }
    }

    #[inline]
    pub unsafe fn new_Node_ptr(node: *mut Node, type_: TypeInModule) -> Self { Self { node, type_ } }

    #[inline]
    pub unsafe fn op_eq(this: *const Self, other: *const Self) -> bool {
        (*this).node == (*other).node && (*this).type_.op_eq((*other).type_)
    }

    #[inline]
    pub unsafe fn op_ne(this: *const Self, other: *const Self) -> bool { !Self::op_eq(this, other) }

    #[inline]
    pub unsafe fn IsSet(this: *mut Self) -> bool { !(*this).node.is_null() }
}

/// This class optimizes away wasm-gc type checks and casts. Two types of
/// information are used:
/// - Types already marked on graph nodes.
/// - Path-dependent type information that is inferred when a type check is used
///   as a branch condition.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCOperatorReducer {
    pub base: AdvancedReducerWithControlPathState<NodeWithType, 1>,
    pub mcgraph_: *mut MachineGraph,
    pub gasm_: WasmGraphAssembler,
    pub module_: *const WasmModule,
    pub source_position_table_: *mut SourcePositionTable,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCOperatorReducer_vtable {
    pub destroy: unsafe fn(*mut WasmGCOperatorReducer),
    pub delete: unsafe fn(*mut WasmGCOperatorReducer),
    pub reducer_name: unsafe fn(*const WasmGCOperatorReducer) -> *const i8,
    pub Finalize: unsafe fn(*mut WasmGCOperatorReducer),
    pub Reduce: unsafe fn(*mut WasmGCOperatorReducer, *mut Node) -> Reduction,
}

impl rt::Destroy for WasmGCOperatorReducer {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmGCOperatorReducer) { WasmGCOperatorReducer::dtor(this) }
}

pub static WasmGCOperatorReducer_VTABLE: rt::Const<(rt::VTable<WasmGCOperatorReducer_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmGCOperatorReducer_vtable {
            destroy: WasmGCOperatorReducer::dtor,
            delete: |p0| unsafe {
                WasmGCOperatorReducer::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            reducer_name: WasmGCOperatorReducer::reducer_name,
            Finalize: |p0| unsafe { Reducer::Finalize(p0 as *mut Reducer) },
            Reduce: WasmGCOperatorReducer::Reduce,
        },
    },));

impl WasmGCOperatorReducer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WasmGraphAssembler::dtor(&raw mut (*this).gasm_);
        AdvancedReducerWithControlPathState::<NodeWithType, 1>::compiler_dtor_538ce(
            this as *mut AdvancedReducerWithControlPathState<NodeWithType, 1>,
        );
    }

    #[inline]
    pub unsafe fn reducer_name(this: *const Self) -> *const i8 { c"WasmGCOperatorReducer".as_ptr() }

    #[inline]
    pub unsafe fn graph(this: *mut Self) -> *mut TFGraph { MachineGraph::graph((*this).mcgraph_) }

    #[inline]
    pub unsafe fn common(this: *mut Self) -> *mut CommonOperatorBuilder { MachineGraph::common((*this).mcgraph_) }

    #[inline]
    pub unsafe fn simplified(this: *mut Self) -> *mut SimplifiedOperatorBuilder {
        WasmGraphAssembler::simplified(&raw mut (*this).gasm_)
    }
}
