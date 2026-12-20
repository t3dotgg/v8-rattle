// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/wasm-load-elimination.cc, src/compiler/wasm-load-elimination.h

use crate::src::compiler::common_operator::CommonOperatorBuilder;
use crate::src::compiler::graph_reducer::{AdvancedReducer, AdvancedReducer_Editor, Reducer, Reduction};
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::machine_graph::MachineGraph;
use crate::src::compiler::machine_operator::MachineOperatorBuilder;
use crate::src::compiler::node::Node;
use crate::src::compiler::node_aux_data::NodeAuxData_2040;
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcode;
use crate::src::compiler::operator::{OpParameter_WasmFieldInfo, Operator};
use crate::src::compiler::persistent_map::{
    PersistentMap_Node_ptr_FieldOrElementValue, PersistentMap_Node_ptr_FieldOrElementValue_iterator,
    PersistentMap_Node_ptr_b61d, PersistentMap_Node_ptr_b61d_iterator, PersistentMap_i32_5ccd,
    PersistentMap_i32_5ccd_iterator,
};
use crate::src::compiler::simplified_operator::WasmFieldInfo;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turbofan_types::Type;
use crate::src::copies::lib::initializer_list::initializer_list_i32;
use crate::src::copies::lib::queue::queue_Node_ptr;
use crate::src::copies::lib::tuple::{get_0_Node_ptr_Node_ptr, get_1_Node_ptr_Node_ptr, tuple_Node_ptr_Node_ptr};
use crate::src::copies::lib::unordered_set::unordered_set_Node_ptr_a740;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::v8_flags;
use crate::src::wasm::struct_types::{StructType, StructTypeBase};
use crate::src::wasm::value_type::{ValueType, kWasmI16, kWasmI8, kWasmNullRef, kWasmSharedNullRef};
use crate::src::wasm::wasm_module::WasmModule;
use crate::src::wasm::wasm_subtyping::{IsSubtypeOf_ValueType_ValueType_WasmModule_ptr, TypeInModule};
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneUnorderedSet_Node_ptr;

pub unsafe fn TypesUnrelated_ValueType(type1: ValueType, type2: ValueType, module: *const WasmModule) -> bool {
    !IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(type1, type2, module)
        && !IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(type2, type1, module)
}

pub unsafe fn TypesUnrelated(lhs: *mut Node, rhs: *mut Node) -> bool {
    let type1 = Type::AsWasm(&NodeProperties::GetType(lhs));
    let type2 = Type::AsWasm(&NodeProperties::GetType(rhs));
    TypesUnrelated_ValueType(type1.type_, type2.type_, type1.module)
}

pub unsafe fn IsFresh(node: *mut Node) -> bool {
    Node::opcode(node) as i32 == IrOpcode::kAllocate as i32
        || Node::opcode(node) as i32 == IrOpcode::kAllocateRaw as i32
}

pub unsafe fn IsConstant(node: *mut Node) -> bool {
    Node::opcode(node) as i32 == IrOpcode::kParameter as i32
        || Node::opcode(node) as i32 == IrOpcode::kHeapConstant as i32
}

pub unsafe fn MayAlias(lhs: *mut Node, rhs: *mut Node) -> bool {
    if lhs == rhs {
        return true;
    }
    if TypesUnrelated(lhs, rhs)
        || (IsFresh(lhs) && IsFresh(rhs))
        || (IsFresh(lhs) && IsConstant(rhs))
        || (IsConstant(lhs) && IsFresh(rhs))
    {
        return false;
    }
    true
}

pub unsafe fn ResolveAliases(mut node: *mut Node) -> *mut Node {
    while Node::opcode(node) as i32 == IrOpcode::kWasmTypeCast as i32
        || Node::opcode(node) as i32 == IrOpcode::kWasmTypeCastAbstract as i32
        || Node::opcode(node) as i32 == IrOpcode::kAssertNotNull as i32
        || Node::opcode(node) as i32 == IrOpcode::kTypeGuard as i32
    {
        node = NodeProperties::GetValueInput(node, 0);
    }
    node
}

// We model array length and string canonicalization as fields at negative
// indices.
pub const kArrayLengthFieldIndex: i32 = -1;

pub const kStringPrepareForGetCodeunitIndex: i32 = -2;

pub const kStringAsWtf16Index: i32 = -3;

pub const kAnyConvertExternIndex: i32 = -4;

impl WasmLoadElimination {
    pub unsafe fn UpdateState(
        this: *mut Self,
        node: *mut Node,
        state: *const WasmLoadElimination_AbstractState,
    ) -> Reduction {
        let original = NodeAuxData_2040::Get_Node_ptr(&raw const (*this).node_states_, node);
        // Only signal that the {node} has Changed, if the information about {state}
        // has changed wrt. the {original}.
        if state != original {
            if original.is_null() || !WasmLoadElimination_AbstractState::Equals(state, original) {
                NodeAuxData_2040::Set_Node_ptr(&raw mut (*this).node_states_, node, &raw const state);
                return Reducer::Changed(node);
            }
        }
        Reducer::NoChange()
    }

    pub unsafe fn TruncateAndExtendOrType(
        this: *mut Self,
        value: *mut Node,
        effect: *mut Node,
        control: *mut Node,
        field_type: ValueType,
        is_signed: bool,
    ) -> tuple_Node_ptr_Node_ptr {
        if Node::opcode(value) as i32 == IrOpcode::kDead as i32
            || Node::opcode(value) as i32 == IrOpcode::kDeadValue as i32
        {
            return tuple_Node_ptr_Node_ptr::new_Node_ptr_Node_ptr_0(Self::dead(this), Self::dead(this));
        }
        // The value might be untyped or have a non-Wasm type (e.g. Type::None() from
        // DeadCodeElimination, or a JS node in case of Wasm inlined into JS). Without
        // a concrete Wasm type we cannot verify representation compatibility.
        if !NodeProperties::IsTyped(value) {
            return tuple_Node_ptr_Node_ptr::new_mutrtcvoid_mutrtcvoid_0(
                &mut std::ptr::null_mut::<rt::c_void>(),
                &mut std::ptr::null_mut::<rt::c_void>(),
            );
        }
        let value_type = NodeProperties::GetType(value);
        if !value_type.IsWasm() {
            return tuple_Node_ptr_Node_ptr::new_mutrtcvoid_mutrtcvoid_0(
                &mut std::ptr::null_mut::<rt::c_void>(),
                &mut std::ptr::null_mut::<rt::c_void>(),
            );
        }
        let node_type = Type::AsWasm(&raw const value_type);
        if node_type.type_.base.is_top() {
            return tuple_Node_ptr_Node_ptr::new_mutrtcvoid_mutrtcvoid_0(
                &mut std::ptr::null_mut::<rt::c_void>(),
                &mut std::ptr::null_mut::<rt::c_void>(),
            );
        }
        let unpacked_field_type: ValueType = field_type.Unpacked();
        if node_type.type_.base.is_uninhabited()
            || TypesUnrelated_ValueType(node_type.type_, unpacked_field_type, node_type.module)
        {
            // Uninhabited or unrelated types can occur as a result of unreachable code.
            // Example: Storing a value x of type A in a struct, then casting the struct
            // to a different struct type to then load type B from the same offset
            // results in trying to replace the load with value x.
            return tuple_Node_ptr_Node_ptr::new_Node_ptr_Node_ptr_0(Self::dead(this), Self::dead(this));
        }
        if kWasmI8.op_eq(field_type) || kWasmI16.op_eq(field_type) {
            let mut ret_: *mut Node = std::ptr::null_mut::<Node>();
            if is_signed {
                let shift: i32 = 32i32.wrapping_sub(8i32.wrapping_mul(field_type.base.value_kind_size() as i32));
                ret_ = TFGraph::NewNode_Node_ptr_Node_ptr(
                    Self::graph(this),
                    MachineOperatorBuilder::Word32Sar(Self::machine(this)),
                    TFGraph::NewNode_Node_ptr_Node_ptr(
                        Self::graph(this),
                        MachineOperatorBuilder::Word32Shl(Self::machine(this)),
                        value,
                        MachineGraph::Int32Constant(Self::jsgraph(this) as *mut MachineGraph, shift),
                    ),
                    MachineGraph::Int32Constant(Self::jsgraph(this) as *mut MachineGraph, shift),
                );
            } else {
                let mask: i32 = 1i32
                    .wrapping_shl(8i32.wrapping_mul(field_type.base.value_kind_size() as i32) as u32)
                    .wrapping_sub(1);
                ret_ = TFGraph::NewNode_Node_ptr_Node_ptr(
                    Self::graph(this),
                    MachineOperatorBuilder::Word32And(Self::machine(this)),
                    value,
                    MachineGraph::Int32Constant(Self::jsgraph(this) as *mut MachineGraph, mask),
                );
            }
            NodeProperties::SetType(ret_, value_type);
            return tuple_Node_ptr_Node_ptr::new_Node_ptr_ref_Node_ptr_ref_0(ret_, effect);
        }
        if !IsSubtypeOf_ValueType_ValueType_WasmModule_ptr(node_type.type_, field_type, node_type.module) {
            let type_ =
                Type::Wasm(TypeInModule::new_ValueType(field_type, node_type.module), TFGraph::zone(Self::graph(this)));
            let mut ret_ = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                Self::graph(this),
                CommonOperatorBuilder::TypeGuard(Self::common(this), type_),
                value,
                effect,
                control,
            );
            NodeProperties::SetType(ret_, type_);
            return tuple_Node_ptr_Node_ptr::new_Node_ptr_ref_Node_ptr_ref_0(ret_, ret_);
        }
        tuple_Node_ptr_Node_ptr::new_Node_ptr_ref_Node_ptr_ref_0(value, effect)
    }

    pub unsafe fn Reduce(this: *mut Self, node: *mut Node) -> Reduction {
        if (*v8_flags.p()).trace_turbo_load_elimination.to_bool() {}
        match Node::opcode(node) {
            IrOpcode::kWasmStructGet => Self::ReduceWasmStructGet(this, node),
            IrOpcode::kWasmStructSet => Self::ReduceWasmStructSet(this, node),
            IrOpcode::kWasmArrayLength => Self::ReduceWasmArrayLength(this, node),
            IrOpcode::kWasmArrayInitializeLength => Self::ReduceWasmArrayInitializeLength(this, node),
            IrOpcode::kStringPrepareForGetCodeunit => Self::ReduceStringPrepareForGetCodeunit(this, node),
            IrOpcode::kStringAsWtf16 => Self::ReduceStringAsWtf16(this, node),
            IrOpcode::kWasmAnyConvertExtern => Self::ReduceAnyConvertExtern(this, node),
            IrOpcode::kEffectPhi => Self::ReduceEffectPhi(this, node),
            IrOpcode::kDead => Reducer::NoChange(),
            IrOpcode::kStart => Self::ReduceStart(this, node),
            _ => Self::ReduceOtherNode(this, node),
        }
    }

    pub unsafe fn ReduceWasmStructGet(this: *mut Self, node: *mut Node) -> Reduction {
        let input_struct = NodeProperties::GetValueInput(node, 0);
        let object = ResolveAliases(input_struct);
        let effect = NodeProperties::GetEffectInput(node, 0);
        let control = NodeProperties::GetControlInput(node, 0);
        if Node::opcode(object) as i32 == IrOpcode::kDead as i32 {
            return Reducer::NoChange();
        }
        let state = NodeAuxData_2040::Get_Node_ptr(&raw const (*this).node_states_, effect);
        if state.is_null() {
            return Reducer::NoChange();
        }
        let field_info: *const WasmFieldInfo = OpParameter_WasmFieldInfo(Node::op(node));
        let is_mutable =
            StructTypeBase::mutability((*field_info).type_ as *const StructTypeBase, (*field_info).field_index as u32);
        if !NodeProperties::IsTyped(input_struct) || !NodeProperties::GetType(input_struct).IsWasm() {
            // The input should always be typed.  https://crbug.com/1507106 reported
            // that we can end up with Type None here instead of a wasm type.
            // In the worst case this only means that we miss a potential optimization,
            // still the assumption is that all inputs into StructGet should be typed.
            return Reducer::NoChange();
        }
        // Skip reduction if the input type is nullref. in this case, the struct get
        // will always trap.
        let struct_type = Type::AsWasm(&NodeProperties::GetType(input_struct)).type_;
        if kWasmNullRef.base.op_eq(struct_type) || kWasmSharedNullRef.base.op_eq(struct_type) {
            return Reducer::NoChange();
        }
        // The node is in unreachable code if its input is uninhabitable (bottom or
        // ref none type). It can also be treated as unreachable if the field index is
        // in the wrong half state. This can happen if an object gets cast to two
        // unrelated types subsequently (as the state only tracks the field index)
        // independent of the underlying type.
        if struct_type.base.is_uninhabited()
            || !WasmLoadElimination_HalfState::LookupField(
                if is_mutable { &raw const (*state).immutable_state } else { &raw const (*state).mutable_state },
                (*field_info).field_index,
                object,
            )
            .IsEmpty()
        {
            AdvancedReducer::ReplaceWithValue(
                this as *mut AdvancedReducer,
                node,
                Self::dead(this),
                Self::dead(this),
                Self::dead(this),
            );
            AdvancedReducer::MergeControlToEnd(
                this as *mut AdvancedReducer,
                Self::graph(this),
                Self::common(this),
                TFGraph::NewNode_Node_ptr_Node_ptr(
                    Self::graph(this),
                    CommonOperatorBuilder::Throw(Self::common(this)),
                    effect,
                    control,
                ),
            );
            Node::Kill(node);
            return AdvancedReducer::Replace(Self::dead(this));
        }
        let mut half_state: *const WasmLoadElimination_HalfState =
            if is_mutable { &raw const (*state).mutable_state } else { &raw const (*state).immutable_state };
        let lookup_result = WasmLoadElimination_HalfState::LookupField(half_state, (*field_info).field_index, object);
        if !lookup_result.IsEmpty() && !Node::IsDead(lookup_result.value) {
            let mut replacement = Self::TruncateAndExtendOrType(
                this,
                lookup_result.value,
                effect,
                control,
                StructType::field((*field_info).type_, (*field_info).field_index as u32),
                (*field_info).is_signed,
            );
            if *get_0_Node_ptr_Node_ptr(&raw mut replacement) == Self::dead(this) {
                // If the value is dead (unreachable), this whole code path is unreachable
                // and we can mark this control flow path as dead.
                AdvancedReducer::ReplaceWithValue(
                    this as *mut AdvancedReducer,
                    node,
                    Self::dead(this),
                    Self::dead(this),
                    Self::dead(this),
                );
                AdvancedReducer::MergeControlToEnd(
                    this as *mut AdvancedReducer,
                    Self::graph(this),
                    Self::common(this),
                    TFGraph::NewNode_Node_ptr_Node_ptr(
                        Self::graph(this),
                        CommonOperatorBuilder::Throw(Self::common(this)),
                        effect,
                        control,
                    ),
                );
                Node::Kill(node);
                return AdvancedReducer::Replace(Self::dead(this));
            }
            if !(*get_0_Node_ptr_Node_ptr(&raw mut replacement)).is_null() {
                AdvancedReducer::ReplaceWithValue(
                    this as *mut AdvancedReducer,
                    node,
                    *get_0_Node_ptr_Node_ptr(&raw mut replacement),
                    *get_1_Node_ptr_Node_ptr(&raw mut replacement),
                    control,
                );
                Node::Kill(node);
                return AdvancedReducer::Replace(*get_0_Node_ptr_Node_ptr(&raw mut replacement));
            }
        }
        half_state = WasmLoadElimination_HalfState::AddField(half_state, (*field_info).field_index, object, node);
        let new_state = if is_mutable {
            Zone::New_AbstractState_bfa6(Self::zone(this), half_state, &raw const (*state).immutable_state)
        } else {
            Zone::New_AbstractState_bfa6(Self::zone(this), &raw const (*state).mutable_state, half_state)
        } as *const WasmLoadElimination_AbstractState;
        Self::UpdateState(this, node, new_state)
    }

    pub unsafe fn ReduceWasmStructSet(this: *mut Self, node: *mut Node) -> Reduction {
        let input_struct = NodeProperties::GetValueInput(node, 0);
        let object = ResolveAliases(input_struct);
        let value = NodeProperties::GetValueInput(node, 1);
        let effect = NodeProperties::GetEffectInput(node, 0);
        let control = NodeProperties::GetControlInput(node, 0);
        if Node::opcode(object) as i32 == IrOpcode::kDead as i32 {
            return Reducer::NoChange();
        }
        let state = NodeAuxData_2040::Get_Node_ptr(&raw const (*this).node_states_, effect);
        if state.is_null() {
            return Reducer::NoChange();
        }
        if !NodeProperties::IsTyped(input_struct) || !NodeProperties::GetType(input_struct).IsWasm() {
            // Also see the same pattern in ReduceWasmStructGet. Note that this is
            // reached for cases where the StructSet has a value input that is
            // DeadValue(). Above we check for `object->opcode() == IrOpcode::kDead.
            // As an alternative that check could be extended to also check for
            // ... || object->opcode() == IrOpcode::kDeadValue.
            // It seems that the DeadValue may be caused by
            // DeadCodeElimination::ReducePureNode. If that finds any input that is a
            // Dead() node, it will replace that input with a DeadValue().
            return Reducer::NoChange();
        }
        // Skip reduction if the input type is nullref. in this case, the struct get
        // will always trap.
        let struct_type = Type::AsWasm(&NodeProperties::GetType(input_struct)).type_;
        if kWasmNullRef.base.op_eq(struct_type) || kWasmSharedNullRef.base.op_eq(struct_type) {
            return Reducer::NoChange();
        }
        let field_info: *const WasmFieldInfo = OpParameter_WasmFieldInfo(Node::op(node));
        let is_mutable =
            StructTypeBase::mutability((*field_info).type_ as *const StructTypeBase, (*field_info).field_index as u32);
        // The struct.set is unreachable if its input struct is an uninhabitable type.
        // It can also be treated as unreachable if the field index is in the wrong
        // half state. This can happen if an object gets cast to two unrelated types
        // subsequently (as the state only tracks the field index) independent of the
        // underlying type.
        if struct_type.base.is_uninhabited()
            || !WasmLoadElimination_HalfState::LookupField(
                if is_mutable { &raw const (*state).immutable_state } else { &raw const (*state).mutable_state },
                (*field_info).field_index,
                object,
            )
            .IsEmpty()
        {
            AdvancedReducer::ReplaceWithValue(
                this as *mut AdvancedReducer,
                node,
                Self::dead(this),
                Self::dead(this),
                Self::dead(this),
            );
            AdvancedReducer::MergeControlToEnd(
                this as *mut AdvancedReducer,
                Self::graph(this),
                Self::common(this),
                TFGraph::NewNode_Node_ptr_Node_ptr(
                    Self::graph(this),
                    CommonOperatorBuilder::Throw(Self::common(this)),
                    effect,
                    control,
                ),
            );
            Node::Kill(node);
            return AdvancedReducer::Replace(Self::dead(this));
        }
        if is_mutable {
            let mut mutable_state = WasmLoadElimination_HalfState::KillField(
                &raw const (*state).mutable_state,
                (*field_info).field_index,
                object,
            );
            mutable_state =
                WasmLoadElimination_HalfState::AddField(mutable_state, (*field_info).field_index, object, value);
            let new_state =
                Zone::New_AbstractState_bfa6(Self::zone(this), mutable_state, &raw const (*state).immutable_state)
                    as *const WasmLoadElimination_AbstractState;
            Self::UpdateState(this, node, new_state)
        } else {
            let immutable_state = WasmLoadElimination_HalfState::AddField(
                &raw const (*state).immutable_state,
                (*field_info).field_index,
                object,
                value,
            );
            let new_state =
                Zone::New_AbstractState_bfa6(Self::zone(this), &raw const (*state).mutable_state, immutable_state)
                    as *const WasmLoadElimination_AbstractState;
            Self::UpdateState(this, node, new_state)
        }
    }

    pub unsafe fn ReduceLoadLikeFromImmutable(this: *mut Self, node: *mut Node, index: i32) -> Reduction {
        let object = ResolveAliases(NodeProperties::GetValueInput(node, 0));
        let effect = NodeProperties::GetEffectInput(node, 0);
        let control = NodeProperties::GetControlInput(node, 0);
        if Node::opcode(object) as i32 == IrOpcode::kDead as i32 {
            return Reducer::NoChange();
        }
        let state = NodeAuxData_2040::Get_Node_ptr(&raw const (*this).node_states_, effect);
        if state.is_null() {
            return Reducer::NoChange();
        }
        let mut immutable_state: *const WasmLoadElimination_HalfState = &raw const (*state).immutable_state;
        let lookup_result = WasmLoadElimination_HalfState::LookupField(immutable_state, index, object);
        if !lookup_result.IsEmpty() && !Node::IsDead(lookup_result.value) {
            AdvancedReducer::ReplaceWithValue(this as *mut AdvancedReducer, node, lookup_result.value, effect, control);
            Node::Kill(node);
            return AdvancedReducer::Replace(lookup_result.value);
        }
        immutable_state = WasmLoadElimination_HalfState::AddField(immutable_state, index, object, node);
        let new_state =
            Zone::New_AbstractState_bfa6(Self::zone(this), &raw const (*state).mutable_state, immutable_state)
                as *const WasmLoadElimination_AbstractState;
        Self::UpdateState(this, node, new_state)
    }

    pub unsafe fn ReduceWasmArrayLength(this: *mut Self, node: *mut Node) -> Reduction {
        Self::ReduceLoadLikeFromImmutable(this, node, kArrayLengthFieldIndex)
    }

    pub unsafe fn ReduceWasmArrayInitializeLength(this: *mut Self, node: *mut Node) -> Reduction {
        let object = ResolveAliases(NodeProperties::GetValueInput(node, 0));
        let value = NodeProperties::GetValueInput(node, 1);
        let effect = NodeProperties::GetEffectInput(node, 0);
        if Node::opcode(object) as i32 == IrOpcode::kDead as i32 {
            return Reducer::NoChange();
        }
        let state = NodeAuxData_2040::Get_Node_ptr(&raw const (*this).node_states_, effect);
        if state.is_null() {
            return Reducer::NoChange();
        }
        let immutable_state = WasmLoadElimination_HalfState::AddField(
            &raw const (*state).immutable_state,
            kArrayLengthFieldIndex,
            object,
            value,
        );
        let new_state =
            Zone::New_AbstractState_bfa6(Self::zone(this), &raw const (*state).mutable_state, immutable_state)
                as *const WasmLoadElimination_AbstractState;
        Self::UpdateState(this, node, new_state)
    }

    pub unsafe fn ReduceStringPrepareForGetCodeunit(this: *mut Self, node: *mut Node) -> Reduction {
        let object = ResolveAliases(NodeProperties::GetValueInput(node, 0));
        let effect = NodeProperties::GetEffectInput(node, 0);
        let control = NodeProperties::GetControlInput(node, 0);
        if Node::opcode(object) as i32 == IrOpcode::kDead as i32 {
            return Reducer::NoChange();
        }
        let state = NodeAuxData_2040::Get_Node_ptr(&raw const (*this).node_states_, effect);
        if state.is_null() {
            return Reducer::NoChange();
        }
        let mut mutable_state: *const WasmLoadElimination_HalfState = &raw const (*state).mutable_state;
        let lookup_result =
            WasmLoadElimination_HalfState::LookupField(mutable_state, kStringPrepareForGetCodeunitIndex, object);
        if !lookup_result.IsEmpty() && !Node::IsDead(lookup_result.value) {
            {
                let mut t_1 = rt::room!([i32; 3]);
                *(&raw mut t_1 as *mut i32) = 0;
                *(&raw mut t_1 as *mut i32).add(1) = 1;
                *(&raw mut t_1 as *mut i32).add(2) = 2;
                let range_1 = initializer_list_i32 { __begin_: &raw mut t_1 as *const i32, __size_: 3 };
                for at_1 in rt::each(range_1.begin(), range_1.end()) {
                    let i = *at_1 as usize;
                    let proj_to_replace = NodeProperties::FindProjection(node, i);
                    AdvancedReducer::ReplaceWithValue(
                        this as *mut AdvancedReducer,
                        proj_to_replace,
                        NodeProperties::FindProjection(lookup_result.value, i),
                        std::ptr::null_mut::<Node>(),
                        std::ptr::null_mut::<Node>(),
                    );
                    Node::Kill(proj_to_replace);
                }
            }
            AdvancedReducer::ReplaceWithValue(this as *mut AdvancedReducer, node, lookup_result.value, effect, control);
            Node::Kill(node);
            return AdvancedReducer::Replace(lookup_result.value);
        }
        mutable_state =
            WasmLoadElimination_HalfState::AddField(mutable_state, kStringPrepareForGetCodeunitIndex, object, node);
        let new_state =
            Zone::New_AbstractState_bfa6(Self::zone(this), mutable_state, &raw const (*state).immutable_state)
                as *const WasmLoadElimination_AbstractState;
        Self::UpdateState(this, node, new_state)
    }

    pub unsafe fn ReduceStringAsWtf16(this: *mut Self, node: *mut Node) -> Reduction {
        Self::ReduceLoadLikeFromImmutable(this, node, kStringAsWtf16Index)
    }

    pub unsafe fn ReduceAnyConvertExtern(this: *mut Self, node: *mut Node) -> Reduction {
        // An externref is not immutable meaning it could change. However, the values
        // relevant for any.convert_extern (null, HeapNumber, Smi) are immutable, so
        // we can treat the externref as immutable.
        Self::ReduceLoadLikeFromImmutable(this, node, kAnyConvertExternIndex)
    }

    pub unsafe fn ReduceOtherNode(this: *mut Self, node: *mut Node) -> Reduction {
        if Operator::EffectOutputCount(Node::op(node)) == 0 {
            return Reducer::NoChange();
        }
        let effect = NodeProperties::GetEffectInput(node, 0);
        let state = NodeAuxData_2040::Get_Node_ptr(&raw const (*this).node_states_, effect);
        // If we do not know anything about the predecessor, do not propagate just
        // yet because we will have to recompute anyway once we compute the
        // predecessor.
        if state.is_null() {
            return Reducer::NoChange();
        }
        // If this {node} has some uncontrolled side effects (i.e. it is a call
        // without {kNoWrite}), set its state to the immutable half-state of its
        // input state, otherwise to its input state.
        // Any cached StringPrepareForGetCodeUnit nodes must be killed at any point
        // that can cause internalization or externalization of strings (i.e. that
        // can turn sequential strings into thin strings, or move characters
        // off-heap). Currently, that can only happen in JS, so from Wasm's point
        // of view only in calls.
        {
            let mut t_1 = rt::room!(WasmLoadElimination_HalfState);
            Self::UpdateState(
                this,
                node,
                if !Operator::HasProperty(Node::op(node), Operator::kNoWrite) {
                    Zone::New_AbstractState_a336(
                        Self::zone(this),
                        {
                            t_1 = WasmLoadElimination_HalfState::new(Self::zone(this));
                            &raw mut t_1
                        },
                        &raw const (*state).immutable_state,
                    )
                } else {
                    state
                },
            )
        }
    }

    pub unsafe fn ReduceStart(this: *mut Self, node: *mut Node) -> Reduction {
        Self::UpdateState(this, node, Self::empty_state(this))
    }

    pub unsafe fn ReduceEffectPhi(this: *mut Self, node: *mut Node) -> Reduction {
        let effect0 = NodeProperties::GetEffectInput(node, 0);
        let control = NodeProperties::GetControlInput(node, 0);
        let state0 = NodeAuxData_2040::Get_Node_ptr(&raw const (*this).node_states_, effect0);
        if state0.is_null() {
            return Reducer::NoChange();
        }
        if Node::opcode(control) as i32 == IrOpcode::kLoop as i32 {
            // Here we rely on having only reducible loops:
            // The loop entry edge always dominates the header, so we can just take
            // the state from the first input, and compute the loop state based on it.
            let state = Self::ComputeLoopState(this, node, state0);
            return Self::UpdateState(this, node, state);
        }
        // Shortcut for the case when we do not know anything about some input.
        let input_count = Operator::EffectInputCount(Node::op(node));
        for i in 1..input_count {
            let effect = NodeProperties::GetEffectInput(node, i);
            if NodeAuxData_2040::Get_Node_ptr(&raw const (*this).node_states_, effect).is_null() {
                return Reducer::NoChange();
            }
        }
        // Make a copy of the first input's state and intersect it with the state
        // from other inputs.
        // TODO(manoskouk): Consider computing phis for at least a subset of the
        // state.
        let state =
            Zone::internal_New_AbstractState_AbstractState_ref_AbstractState_ref_102_093b8(Self::zone(this), state0);
        for i in 1..input_count {
            let input = NodeProperties::GetEffectInput(node, i);
            WasmLoadElimination_AbstractState::IntersectWith(
                state,
                NodeAuxData_2040::Get_Node_ptr(&raw const (*this).node_states_, input),
            );
        }
        Self::UpdateState(this, node, state)
    }
}

impl WasmLoadElimination_HalfState {
    pub unsafe fn LookupField(
        this: *const Self,
        field_index: i32,
        object: *mut Node,
    ) -> WasmLoadElimination_FieldOrElementValue {
        *PersistentMap_Node_ptr_FieldOrElementValue::Get(
            PersistentMap_i32_5ccd::Get(&raw const (*this).fields_, &raw const field_index),
            &raw const object,
        )
    }

    pub unsafe fn AddField(this: *const Self, field_index: i32, object: *mut Node, value: *mut Node) -> *const Self {
        let new_state = Zone::internal_New_HalfState_HalfState_ref_HalfState_ref_102_1e9f6((*this).zone_, this);
        Self::Update_i32(
            &raw mut (*new_state).fields_,
            field_index,
            object,
            WasmLoadElimination_FieldOrElementValue::new_Node_ptr(value),
        );
        new_state
    }

    pub unsafe fn KillField(this: *const Self, field_index: i32, object: *mut Node) -> *const Self {
        let same_index_map: *const PersistentMap_Node_ptr_FieldOrElementValue =
            PersistentMap_i32_5ccd::Get(&raw const (*this).fields_, &raw const field_index);
        let mut new_map = *same_index_map;
        let mut begin_1 = PersistentMap_Node_ptr_FieldOrElementValue::begin(same_index_map);
        let end_1 = PersistentMap_Node_ptr_FieldOrElementValue::end(same_index_map);
        while PersistentMap_Node_ptr_FieldOrElementValue_iterator::op_ne(&raw const begin_1, &raw const end_1) {
            let pair = PersistentMap_Node_ptr_FieldOrElementValue_iterator::op_deref(&raw const begin_1);
            if MayAlias(pair.first, object) {
                PersistentMap_Node_ptr_FieldOrElementValue::Set(
                    &raw mut new_map,
                    pair.first,
                    WasmLoadElimination_FieldOrElementValue::new(),
                );
            }
            PersistentMap_Node_ptr_FieldOrElementValue_iterator::op_inc(&raw mut begin_1);
        }
        let result = Zone::internal_New_HalfState_HalfState_ref_HalfState_ref_102_1e9f6((*this).zone_, this);
        PersistentMap_i32_5ccd::Set(&raw mut (*result).fields_, field_index, new_map);
        result
    }
}

impl WasmLoadElimination {
    pub unsafe fn ComputeLoopState(
        this: *const Self,
        node: *mut Node,
        mut state: *const WasmLoadElimination_AbstractState,
    ) -> *const WasmLoadElimination_AbstractState {
        if WasmLoadElimination_HalfState::IsEmpty(&raw const (*state).mutable_state) {
            return state;
        }
        let mut queue = queue_Node_ptr::new();
        let _queue = rt::guard(&raw mut queue);
        let mut temp_set_zone = rt::room!(Zone);
        Zone::ctor(&raw mut temp_set_zone, Zone::allocator(Self::zone(this)), c"ComputeLoopState".as_ptr());
        let _temp_set_zone = rt::guard(&raw mut temp_set_zone);
        let mut visited = rt::room!(ZoneUnorderedSet_Node_ptr);
        ZoneUnorderedSet_Node_ptr::ctor(&raw mut visited, &raw mut temp_set_zone, 0);
        let _visited = rt::guard(&raw mut visited);
        unordered_set_Node_ptr_a740::insert(&raw mut visited.base, &raw const node);
        let mut i: i32 = 1;
        while i < Node::InputCount(node).wrapping_sub(1) {
            queue_Node_ptr::push(&raw mut queue, &mut Node::InputAt(node, i));
            i = i.wrapping_add(1);
        }
        while !queue_Node_ptr::empty(&raw const queue) {
            let current = *queue_Node_ptr::front(&raw mut queue);
            queue_Node_ptr::pop(&raw mut queue);
            if unordered_set_Node_ptr_a740::insert(&raw mut visited.base, &raw const current).second {
                if Node::opcode(current) as i32 == IrOpcode::kWasmStructSet as i32 {
                    let object = NodeProperties::GetValueInput(current, 0);
                    if Node::opcode(object) as i32 == IrOpcode::kDead as i32
                        || Node::opcode(object) as i32 == IrOpcode::kDeadValue as i32
                    {
                        // We are in dead code. Bail out with no mutable state.
                        return Zone::New_AbstractState_a336(
                            Self::zone(this),
                            &mut WasmLoadElimination_HalfState::new(Self::zone(this)),
                            &raw const (*state).immutable_state,
                        );
                    }
                    let field_info = *OpParameter_WasmFieldInfo(Node::op(current));
                    let is_mutable = StructTypeBase::mutability(
                        field_info.type_ as *const StructTypeBase,
                        field_info.field_index as u32,
                    );
                    if is_mutable {
                        let new_mutable_state = WasmLoadElimination_HalfState::KillField(
                            &raw const (*state).mutable_state,
                            field_info.field_index,
                            object,
                        );
                        state = Zone::New_AbstractState_bfa6(
                            Self::zone(this),
                            new_mutable_state,
                            &raw const (*state).immutable_state,
                        );
                    }
                } else if !Operator::HasProperty(Node::op(current), Operator::kNoWrite) {
                    return Zone::New_AbstractState_a336(
                        Self::zone(this),
                        &mut WasmLoadElimination_HalfState::new(Self::zone(this)),
                        &raw const (*state).immutable_state,
                    );
                }
                let mut i: i32 = 0;
                while i < Operator::EffectInputCount(Node::op(current)) {
                    queue_Node_ptr::push(&raw mut queue, &mut NodeProperties::GetEffectInput(current, i));
                    i = i.wrapping_add(1);
                }
            }
        }
        state
    }
}

impl WasmLoadElimination_HalfState {
    pub unsafe fn IntersectWith(this: *mut Self, that: *const Self) {
        let empty = WasmLoadElimination_FieldOrElementValue::new();
        let mut begin_1 = PersistentMap_i32_5ccd::begin(&raw const (*this).fields_);
        let end_1 = PersistentMap_i32_5ccd::end(&raw const (*this).fields_);
        while PersistentMap_i32_5ccd_iterator::op_ne(&raw const begin_1, &raw const end_1) {
            let to_map = PersistentMap_i32_5ccd_iterator::op_deref(&raw const begin_1);
            let mut to_map_copy = to_map.second;
            let key = to_map.first;
            let current_map: *const PersistentMap_Node_ptr_FieldOrElementValue =
                PersistentMap_i32_5ccd::Get(&raw const (*that).fields_, &raw const key);
            let mut begin_2 = PersistentMap_Node_ptr_FieldOrElementValue::begin(&raw const to_map.second);
            let end_2 = PersistentMap_Node_ptr_FieldOrElementValue::end(&raw const to_map.second);
            while PersistentMap_Node_ptr_FieldOrElementValue_iterator::op_ne(&raw const begin_2, &raw const end_2) {
                let value = PersistentMap_Node_ptr_FieldOrElementValue_iterator::op_deref(&raw const begin_2);
                if (*PersistentMap_Node_ptr_FieldOrElementValue::Get(current_map, &raw const value.first))
                    .op_ne(value.second)
                {
                    PersistentMap_Node_ptr_FieldOrElementValue::Set(&raw mut to_map_copy, value.first, empty);
                }
                PersistentMap_Node_ptr_FieldOrElementValue_iterator::op_inc(&raw mut begin_2);
            }
            PersistentMap_i32_5ccd::Set(&raw mut (*this).fields_, key, to_map_copy);
            PersistentMap_i32_5ccd_iterator::op_inc(&raw mut begin_1);
        }
    }
}

impl WasmLoadElimination {
    // **** Constructor/ trivial accessors ****
    pub unsafe fn ctor(this: *mut Self, editor: *mut AdvancedReducer_Editor, jsgraph: *mut JSGraph, zone: *mut Zone) {
        *(this as *mut AdvancedReducer) = AdvancedReducer::new(editor);
        (*this).base.base.vptr = &raw const WasmLoadElimination_VTABLE.0.0.slots as *const rt::Table;
        WasmLoadElimination_AbstractState::ctor(&raw mut (*this).empty_state_, zone);
        (*this).node_states_ =
            NodeAuxData_2040::new(TFGraph::NodeCount(MachineGraph::graph(jsgraph as *const MachineGraph)), zone);
        (*this).jsgraph_ = jsgraph;
        (*this).dead_ = MachineGraph::Dead(jsgraph as *mut MachineGraph);
        (*this).zone_ = zone;
    }

    pub unsafe fn common(this: *const Self) -> *mut CommonOperatorBuilder {
        MachineGraph::common(Self::jsgraph(this) as *const MachineGraph)
    }

    pub unsafe fn machine(this: *const Self) -> *mut MachineOperatorBuilder {
        MachineGraph::machine(Self::jsgraph(this) as *const MachineGraph)
    }

    pub unsafe fn graph(this: *const Self) -> *mut TFGraph {
        MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph)
    }

    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { JSGraph::isolate(Self::jsgraph(this)) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadElimination {
    pub base: AdvancedReducer,
    pub empty_state_: WasmLoadElimination_AbstractState,
    pub node_states_: NodeAuxData_2040,
    pub jsgraph_: *mut JSGraph,
    pub dead_: *mut Node,
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadElimination_vtable {
    pub destroy: unsafe fn(*mut WasmLoadElimination),
    pub delete: unsafe fn(*mut WasmLoadElimination),
    pub reducer_name: unsafe fn(*const WasmLoadElimination) -> *const i8,
    pub Finalize: unsafe fn(*mut WasmLoadElimination),
    pub Reduce: unsafe fn(*mut WasmLoadElimination, *mut Node) -> Reduction,
}

impl rt::Destroy for WasmLoadElimination {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmLoadElimination) { WasmLoadElimination::dtor(this) }
}

pub static WasmLoadElimination_VTABLE: rt::Const<(rt::VTable<WasmLoadElimination_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmLoadElimination_vtable {
            destroy: WasmLoadElimination::dtor,
            delete: |p0| unsafe {
                WasmLoadElimination::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            reducer_name: WasmLoadElimination::reducer_name,
            Finalize: |p0| unsafe { Reducer::Finalize(p0 as *mut Reducer) },
            Reduce: WasmLoadElimination::Reduce,
        },
    },));

impl WasmLoadElimination {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { AdvancedReducer::dtor(this as *mut AdvancedReducer); }

    #[inline]
    pub unsafe fn reducer_name(this: *const Self) -> *const i8 { c"WasmLoadElimination".as_ptr() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadElimination_FieldOrElementValue {
    pub value: *mut Node,
}

impl WasmLoadElimination_FieldOrElementValue {
    #[inline]
    pub unsafe fn new() -> Self { Self { value: std::ptr::null_mut::<Node>() } }

    #[inline]
    pub unsafe fn new_Node_ptr(value: *mut Node) -> Self { Self { value } }

    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool { self.value == other.value }

    #[inline]
    pub unsafe fn op_ne(self, other: Self) -> bool { !self.op_eq(other) }

    #[inline]
    pub unsafe fn IsEmpty(self) -> bool { self.value.is_null() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadElimination_HalfState {
    pub zone_: *mut Zone,
    pub fields_: PersistentMap_i32_5ccd,
    pub elements_: PersistentMap_Node_ptr_b61d,
}

impl WasmLoadElimination_HalfState {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        Self {
            zone_: zone,
            fields_: PersistentMap_i32_5ccd::new(
                zone,
                PersistentMap_Node_ptr_FieldOrElementValue::new(zone, WasmLoadElimination_FieldOrElementValue::new()),
            ),
            elements_: PersistentMap_Node_ptr_b61d::new(
                zone,
                PersistentMap_Node_ptr_FieldOrElementValue::new(zone, WasmLoadElimination_FieldOrElementValue::new()),
            ),
        }
    }

    #[inline]
    pub unsafe fn Equals(this: *const Self, that: *const Self) -> bool {
        PersistentMap_i32_5ccd::op_eq(&raw const (*this).fields_, &raw const (*that).fields_)
            && PersistentMap_Node_ptr_b61d::op_eq(&raw const (*this).elements_, &raw const (*that).elements_)
    }

    #[inline]
    pub unsafe fn IsEmpty(this: *const Self) -> bool {
        PersistentMap_i32_5ccd_iterator::op_eq(
            &PersistentMap_i32_5ccd::begin(&raw const (*this).fields_),
            &PersistentMap_i32_5ccd::end(&raw const (*this).fields_),
        ) && PersistentMap_Node_ptr_b61d_iterator::op_eq(
            &PersistentMap_Node_ptr_b61d::begin(&raw const (*this).elements_),
            &PersistentMap_Node_ptr_b61d::end(&raw const (*this).elements_),
        )
    }

    // Update {map} so that {map.Get(outer_key).Get(inner_key)} returns {info}.
    #[inline]
    pub unsafe fn Update_i32(
        map: *mut PersistentMap_i32_5ccd,
        outer_key: i32,
        inner_key: *mut Node,
        info: WasmLoadElimination_FieldOrElementValue,
    ) {
        let mut map_copy = *PersistentMap_i32_5ccd::Get(map, &raw const outer_key);
        PersistentMap_Node_ptr_FieldOrElementValue::Set(&raw mut map_copy, inner_key, info);
        PersistentMap_i32_5ccd::Set(map, outer_key, map_copy);
    }
}

// An {AbstractState} consists of two {HalfState}s, representing the sets of
// known mutable and immutable struct fields, respectively. The two
// half-states should not overlap.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadElimination_AbstractState {
    pub _empty: [u8; 8],
    pub mutable_state: WasmLoadElimination_HalfState,
    pub immutable_state: WasmLoadElimination_HalfState,
}

impl WasmLoadElimination_AbstractState {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        (*this).mutable_state = WasmLoadElimination_HalfState::new(zone);
        (*this).immutable_state = WasmLoadElimination_HalfState::new(zone);
    }

    #[inline]
    pub unsafe fn ctor_HalfState(
        this: *mut Self,
        mutable_state: WasmLoadElimination_HalfState,
        immutable_state: WasmLoadElimination_HalfState,
    ) {
        (*this).mutable_state = mutable_state;
        (*this).immutable_state = immutable_state;
    }

    #[inline]
    pub unsafe fn Equals(this: *const Self, that: *const Self) -> bool {
        WasmLoadElimination_HalfState::Equals(&raw const (*this).immutable_state, &raw const (*that).immutable_state)
            && WasmLoadElimination_HalfState::Equals(&raw const (*this).mutable_state, &raw const (*that).mutable_state)
    }

    #[inline]
    pub unsafe fn IntersectWith(this: *mut Self, that: *const Self) {
        WasmLoadElimination_HalfState::IntersectWith(&raw mut (*this).mutable_state, &raw const (*that).mutable_state);
        WasmLoadElimination_HalfState::IntersectWith(
            &raw mut (*this).immutable_state,
            &raw const (*that).immutable_state,
        );
    }
}

impl WasmLoadElimination {
    #[inline]
    pub unsafe fn jsgraph(this: *const Self) -> *mut JSGraph { (*this).jsgraph_ }

    #[inline]
    pub unsafe fn dead(this: *const Self) -> *mut Node { (*this).dead_ }

    #[inline]
    pub unsafe fn zone(this: *const Self) -> *mut Zone { (*this).zone_ }

    #[inline]
    pub unsafe fn empty_state(this: *const Self) -> *const WasmLoadElimination_AbstractState {
        &raw const (*this).empty_state_
    }
}
