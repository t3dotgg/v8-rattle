// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/wasm-load-elimination.cc, src/compiler/wasm-load-elimination.h

use crate::lib::deque::deque;
use crate::lib::initializer_list::initializer_list;
use crate::lib::queue::queue;
use crate::lib::tuple::tuple_2;
use crate::lib::unordered_set::UnorderedSetNodeZoneAllocator;
use crate::src::compiler::common_operator::CommonOperatorBuilder;
use crate::src::compiler::graph_reducer::{AdvancedReducer, AdvancedReducerEditor, Reducer, Reduction};
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::machine_graph::MachineGraph;
use crate::src::compiler::machine_operator::MachineOperatorBuilder;
use crate::src::compiler::node::Node;
use crate::src::compiler::node_aux_data::NodeAuxData;
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::operator::{OpEqualTo, OpHash, Operator, OperatorProperty, op_parameter};
use crate::src::compiler::persistent_map::{
    PersistentMap, PersistentMapIterator, PersistentMapIteratorNode, PersistentMapNode,
};
use crate::src::compiler::simplified_operator::WasmFieldInfo;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turbofan_types::Type;
use crate::src::copies::lib::tuple::{get_mut_node_0, get_mut_node_1};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::wasm::struct_types::{StructType, StructTypeBase};
use crate::src::wasm::value_type::{ValueType, WASM_I16, WASM_I8, WASM_NULL_REF, WASM_SHARED_NULL_REF};
use crate::src::wasm::wasm_module::WasmModule;
use crate::src::wasm::wasm_subtyping::{TypeInModule, is_subtype_of_value_type};
use crate::src::zone::zone::{ConstructWithMutableState, Zone};
use crate::src::zone::zone_containers::ZoneUnorderedSetNode;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadElimination {
    pub base: AdvancedReducer,
    pub empty_state: WasmLoadEliminationAbstractState,
    pub node_states: NodeAuxData<*const WasmLoadEliminationAbstractState>,
    pub jsgraph: *mut JSGraph,
    pub dead: *mut Node,
    pub zone: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldOrElementValue {
    pub value: *mut Node,
}

impl FieldOrElementValue {
    #[inline]
    pub unsafe fn new() -> Self { Self { value: std::ptr::null_mut::<Node>() } }

    #[inline]
    pub unsafe fn with_value(value: *mut Node) -> Self { Self { value } }

    #[inline]
    pub unsafe fn eq(self, other: Self) -> bool { self.value == other.value }

    #[inline]
    pub unsafe fn ne(self, other: Self) -> bool { !self.eq(other) }

    #[inline]
    pub unsafe fn is_empty(self) -> bool { self.value.is_null() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadEliminationHalfState {
    pub zone: *mut Zone,
    pub fields: PersistentMap<i32, PersistentMap<*mut Node, FieldOrElementValue>>,
    pub elements: PersistentMapNode,
}

impl WasmLoadEliminationHalfState {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        Self {
            zone,
            fields: PersistentMap::<i32, PersistentMap<*mut Node, FieldOrElementValue>>::new(
                zone,
                PersistentMap::<*mut Node, FieldOrElementValue>::new(zone, FieldOrElementValue::new()),
            ),
            elements: PersistentMapNode::new(
                zone,
                PersistentMap::<*mut Node, FieldOrElementValue>::new(zone, FieldOrElementValue::new()),
            ),
        }
    }

    #[inline]
    pub unsafe fn equals(this: *const Self, that: *const Self) -> bool {
        PersistentMap::<i32, PersistentMap<*mut Node, FieldOrElementValue>>::eq(
            &raw const (*this).fields,
            &raw const (*that).fields,
        ) && PersistentMapNode::eq(&raw const (*this).elements, &raw const (*that).elements)
    }

    #[inline]
    pub unsafe fn is_empty(this: *const Self) -> bool {
        <PersistentMapIterator<i32, PersistentMap<*mut Node, FieldOrElementValue>>>::eq(
            &PersistentMap::<i32, PersistentMap<*mut Node, FieldOrElementValue>>::begin::<
                PersistentMap<i32, PersistentMap<*mut Node, FieldOrElementValue>>,
            >(&raw const (*this).fields),
            &PersistentMap::<i32, PersistentMap<*mut Node, FieldOrElementValue>>::end(&raw const (*this).fields),
        ) && PersistentMapIteratorNode::eq(
            &PersistentMapNode::begin(&raw const (*this).elements),
            &PersistentMapNode::end(&raw const (*this).elements),
        )
    }

    /// Update {map} so that {map.Get(outer_key).Get(inner_key)} returns {info}.
    #[inline]
    pub unsafe fn update(
        map: *mut PersistentMap<i32, PersistentMap<*mut Node, FieldOrElementValue>>,
        outer_key: i32,
        inner_key: *mut Node,
        info: FieldOrElementValue,
    ) {
        let mut map_copy =
            *PersistentMap::<i32, PersistentMap<*mut Node, FieldOrElementValue>>::get(map, &raw const outer_key);
        PersistentMap::<*mut Node, FieldOrElementValue>::set(&raw mut map_copy, inner_key, info);
        PersistentMap::<i32, PersistentMap<*mut Node, FieldOrElementValue>>::set(map, outer_key, map_copy);
    }
}

/// An {AbstractState} consists of two {HalfState}s, representing the sets of
/// known mutable and immutable struct fields, respectively. The two
/// half-states should not overlap.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadEliminationAbstractState {
    pub _empty: [u8; 8],
    pub mutable_state: WasmLoadEliminationHalfState,
    pub immutable_state: WasmLoadEliminationHalfState,
}

impl WasmLoadEliminationAbstractState {
    #[inline]
    pub unsafe fn construct(this: *mut Self, zone: *mut Zone) {
        (*this).mutable_state = WasmLoadEliminationHalfState::new(zone);
        (*this).immutable_state = WasmLoadEliminationHalfState::new(zone);
    }

    #[inline]
    pub unsafe fn construct_with_mutable_state(
        this: *mut Self,
        mutable_state: WasmLoadEliminationHalfState,
        immutable_state: WasmLoadEliminationHalfState,
    ) {
        (*this).mutable_state = mutable_state;
        (*this).immutable_state = immutable_state;
    }

    #[inline]
    pub unsafe fn equals(this: *const Self, that: *const Self) -> bool {
        WasmLoadEliminationHalfState::equals(&raw const (*this).immutable_state, &raw const (*that).immutable_state)
            && WasmLoadEliminationHalfState::equals(&raw const (*this).mutable_state, &raw const (*that).mutable_state)
    }

    #[inline]
    pub unsafe fn intersect_with(this: *mut Self, that: *const Self) {
        WasmLoadEliminationHalfState::intersect_with(&raw mut (*this).mutable_state, &raw const (*that).mutable_state);
        WasmLoadEliminationHalfState::intersect_with(
            &raw mut (*this).immutable_state,
            &raw const (*that).immutable_state,
        );
    }
}

impl WasmLoadElimination {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { AdvancedReducer::destroy(this as *mut AdvancedReducer); }

    #[inline]
    pub unsafe fn reducer_name(this: *const Self) -> *const i8 { c"WasmLoadElimination".as_ptr() }

    #[inline]
    pub unsafe fn jsgraph(this: *const Self) -> *mut JSGraph { (*this).jsgraph }

    #[inline]
    pub unsafe fn dead(this: *const Self) -> *mut Node { (*this).dead }

    #[inline]
    pub unsafe fn zone(this: *const Self) -> *mut Zone { (*this).zone }

    #[inline]
    pub unsafe fn empty_state(this: *const Self) -> *const WasmLoadEliminationAbstractState {
        &raw const (*this).empty_state
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadEliminationVtable {
    pub destroy: unsafe fn(*mut WasmLoadElimination),
    pub delete: unsafe fn(*mut WasmLoadElimination),
    pub reducer_name: unsafe fn(*const WasmLoadElimination) -> *const i8,
    pub finalize: unsafe fn(*mut WasmLoadElimination),
    pub reduce: unsafe fn(*mut WasmLoadElimination, *mut Node) -> Reduction,
}

impl rt::Destroy for WasmLoadElimination {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmLoadElimination) { WasmLoadElimination::destroy(this) }
}

pub static WASM_LOAD_ELIMINATION_VTABLE: rt::Const<(rt::VTable<WasmLoadEliminationVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmLoadEliminationVtable {
            destroy: WasmLoadElimination::destroy,
            delete: |p0| unsafe {
                WasmLoadElimination::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            reducer_name: WasmLoadElimination::reducer_name,
            finalize: |p0| unsafe { Reducer::finalize(p0 as *mut Reducer) },
            reduce: WasmLoadElimination::reduce,
        },
    },));

rt::forward!(WasmLoadEliminationAbstractState as ConstructWithMutableState<WasmLoadEliminationHalfState>: construct(this: *mut Self, mutable_state: WasmLoadEliminationHalfState, immutable_state: WasmLoadEliminationHalfState) = Self::construct_with_mutable_state);

// Helpers

pub unsafe fn types_unrelated_value_type(type1: ValueType, type2: ValueType, module: *const WasmModule) -> bool {
    !is_subtype_of_value_type(type1, type2, module) && !is_subtype_of_value_type(type2, type1, module)
}

pub unsafe fn types_unrelated(lhs: *mut Node, rhs: *mut Node) -> bool {
    let type1 = Type::as_wasm(&NodeProperties::get_type(lhs));
    let type2 = Type::as_wasm(&NodeProperties::get_type(rhs));
    types_unrelated_value_type(type1.type_, type2.type_, type1.module)
}

pub unsafe fn is_fresh(node: *mut Node) -> bool {
    matches!(Node::opcode(node), IrOpcodeValue::Allocate) || matches!(Node::opcode(node), IrOpcodeValue::AllocateRaw)
}

pub unsafe fn is_constant(node: *mut Node) -> bool {
    matches!(Node::opcode(node), IrOpcodeValue::Parameter) || matches!(Node::opcode(node), IrOpcodeValue::HeapConstant)
}

pub unsafe fn may_alias(lhs: *mut Node, rhs: *mut Node) -> bool {
    if lhs == rhs {
        return true;
    }
    if types_unrelated(lhs, rhs)
        || (is_fresh(lhs) && is_fresh(rhs))
        || (is_fresh(lhs) && is_constant(rhs))
        || (is_constant(lhs) && is_fresh(rhs))
    {
        return false;
    }
    true
}

pub unsafe fn resolve_aliases(mut node: *mut Node) -> *mut Node {
    while matches!(Node::opcode(node), IrOpcodeValue::WasmTypeCast)
        || matches!(Node::opcode(node), IrOpcodeValue::WasmTypeCastAbstract)
        || matches!(Node::opcode(node), IrOpcodeValue::AssertNotNull)
        || matches!(Node::opcode(node), IrOpcodeValue::TypeGuard)
    {
        node = NodeProperties::get_value_input(node, 0);
    }
    node
}

/// We model array length and string canonicalization as fields at negative
/// indices.
pub const ARRAY_LENGTH_FIELD_INDEX: i32 = -1;

pub const STRING_PREPARE_FOR_GET_CODEUNIT_INDEX: i32 = -2;

pub const STRING_AS_WTF16_INDEX: i32 = -3;

pub const ANY_CONVERT_EXTERN_INDEX: i32 = -4;

impl WasmLoadElimination {
    pub unsafe fn update_state(
        this: *mut Self,
        node: *mut Node,
        state: *const WasmLoadEliminationAbstractState,
    ) -> Reduction {
        let original =
            NodeAuxData::<*const WasmLoadEliminationAbstractState>::get(&raw const (*this).node_states, node);
        // Only signal that the {node} has Changed, if the information about {state}
        // has changed wrt. the {original}.
        if state != original {
            if original.is_null() || !WasmLoadEliminationAbstractState::equals(state, original) {
                NodeAuxData::<*const WasmLoadEliminationAbstractState>::set(
                    &raw mut (*this).node_states,
                    node,
                    &raw const state,
                );
                return Reducer::changed(node);
            }
        }
        Reducer::no_change()
    }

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
    ) -> tuple_2<*mut Node, *mut Node> {
        if matches!(Node::opcode(value), IrOpcodeValue::Dead) || matches!(Node::opcode(value), IrOpcodeValue::DeadValue)
        {
            return tuple_2::new_0(Self::dead(this), Self::dead(this));
        }
        // The value might be untyped or have a non-Wasm type (e.g. Type::None() from
        // DeadCodeElimination, or a JS node in case of Wasm inlined into JS). Without
        // a concrete Wasm type we cannot verify representation compatibility.
        if !NodeProperties::is_typed(value) {
            return tuple_2::<*mut Node, *mut Node>::new_0_mutrtcvoid(
                &mut std::ptr::null_mut::<rt::c_void>(),
                &mut std::ptr::null_mut::<rt::c_void>(),
            );
        }
        let value_type = NodeProperties::get_type(value);
        if !value_type.is_wasm() {
            return tuple_2::<*mut Node, *mut Node>::new_0_mutrtcvoid(
                &mut std::ptr::null_mut::<rt::c_void>(),
                &mut std::ptr::null_mut::<rt::c_void>(),
            );
        }
        let node_type = Type::as_wasm(&raw const value_type);
        if node_type.type_.base.is_top() {
            return tuple_2::<*mut Node, *mut Node>::new_0_mutrtcvoid(
                &mut std::ptr::null_mut::<rt::c_void>(),
                &mut std::ptr::null_mut::<rt::c_void>(),
            );
        }
        let unpacked_field_type = field_type.unpacked();
        if node_type.type_.base.is_uninhabited()
            || types_unrelated_value_type(node_type.type_, unpacked_field_type, node_type.module)
        {
            // Uninhabited or unrelated types can occur as a result of unreachable code.
            // Example: Storing a value x of type A in a struct, then casting the struct
            // to a different struct type to then load type B from the same offset
            // results in trying to replace the load with value x.
            return tuple_2::new_0(Self::dead(this), Self::dead(this));
        }
        if WASM_I8.eq(field_type) || WASM_I16.eq(field_type) {
            let ret_: *mut Node = if is_signed {
                let shift: i32 = 32 - 8 * field_type.base.value_kind_size() as i32;
                TFGraph::new_node_node_operator_node(
                    Self::graph(this),
                    MachineOperatorBuilder::word32_sar(Self::machine(this)),
                    TFGraph::new_node_node_operator_node(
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
                TFGraph::new_node_node_operator_node(
                    Self::graph(this),
                    MachineOperatorBuilder::word32_and(Self::machine(this)),
                    value,
                    MachineGraph::int32_constant(Self::jsgraph(this) as *mut MachineGraph, mask),
                )
            };
            NodeProperties::set_type(ret_, value_type);
            return tuple_2::new_0(ret_, effect);
        }
        if !is_subtype_of_value_type(node_type.type_, field_type, node_type.module) {
            let type_ =
                Type::wasm(TypeInModule::with_type(field_type, node_type.module), TFGraph::zone(Self::graph(this)));
            let ret_ = TFGraph::new_node_node_node_operator_3(
                Self::graph(this),
                CommonOperatorBuilder::type_guard(Self::common(this), type_),
                value,
                effect,
                control,
            );
            NodeProperties::set_type(ret_, type_);
            return tuple_2::new_0(ret_, ret_);
        }
        tuple_2::new_0(value, effect)
    }

    // Reductions

    pub unsafe fn reduce(this: *mut Self, node: *mut Node) -> Reduction {
        if V8_FLAGS.trace_turbo_load_elimination.to_bool() {
            // TODO(manoskouk): Add some tracing.
        }
        match Node::opcode(node) {
            IrOpcodeValue::WasmStructGet => Self::reduce_wasm_struct_get(this, node),
            IrOpcodeValue::WasmStructSet => Self::reduce_wasm_struct_set(this, node),
            IrOpcodeValue::WasmArrayLength => Self::reduce_wasm_array_length(this, node),
            IrOpcodeValue::WasmArrayInitializeLength => Self::reduce_wasm_array_initialize_length(this, node),
            IrOpcodeValue::StringPrepareForGetCodeunit => Self::reduce_string_prepare_for_get_codeunit(this, node),
            IrOpcodeValue::StringAsWtf16 => Self::reduce_string_as_wtf16(this, node),
            IrOpcodeValue::WasmAnyConvertExtern => Self::reduce_any_convert_extern(this, node),
            IrOpcodeValue::EffectPhi => Self::reduce_effect_phi(this, node),
            IrOpcodeValue::Dead => Reducer::no_change(),
            IrOpcodeValue::Start => Self::reduce_start(this, node),
            _ => Self::reduce_other_node(this, node),
        }
    }

    pub unsafe fn reduce_wasm_struct_get(this: *mut Self, node: *mut Node) -> Reduction {
        let input_struct = NodeProperties::get_value_input(node, 0);
        let object = resolve_aliases(input_struct);
        let effect = NodeProperties::get_effect_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        if matches!(Node::opcode(object), IrOpcodeValue::Dead) {
            return Reducer::no_change();
        }
        let state = NodeAuxData::<*const WasmLoadEliminationAbstractState>::get(&raw const (*this).node_states, effect);
        if state.is_null() {
            return Reducer::no_change();
        }
        let field_info = op_parameter::<WasmFieldInfo, OpEqualTo<WasmFieldInfo>, OpHash<WasmFieldInfo>>(Node::op(node));
        let is_mutable =
            StructTypeBase::mutability((*field_info).type_ as *const StructTypeBase, (*field_info).field_index as u32);
        if !NodeProperties::is_typed(input_struct) || !NodeProperties::get_type(input_struct).is_wasm() {
            // The input should always be typed.  https://crbug.com/1507106 reported
            // that we can end up with Type None here instead of a wasm type.
            // In the worst case this only means that we miss a potential optimization,
            // still the assumption is that all inputs into struct_get should be typed.
            return Reducer::no_change();
        }
        // Skip reduction if the input type is nullref. in this case, the struct get
        // will always trap.
        let struct_type = Type::as_wasm(&NodeProperties::get_type(input_struct)).type_;
        if WASM_NULL_REF.base.eq(struct_type) || WASM_SHARED_NULL_REF.base.eq(struct_type) {
            return Reducer::no_change();
        }
        // The node is in unreachable code if its input is uninhabitable (bottom or
        // ref none type). It can also be treated as unreachable if the field index is
        // in the wrong half state. This can happen if an object gets cast to two
        // unrelated types subsequently (as the state only tracks the field index)
        // independent of the underlying type.
        if struct_type.base.is_uninhabited()
            || !WasmLoadEliminationHalfState::lookup_field(
                if is_mutable { &raw const (*state).immutable_state } else { &raw const (*state).mutable_state },
                (*field_info).field_index,
                object,
            )
            .is_empty()
        {
            AdvancedReducer::replace_with_value(
                this as *mut AdvancedReducer,
                node,
                Self::dead(this),
                Self::dead(this),
                Self::dead(this),
            );
            AdvancedReducer::merge_control_to_end(
                this as *mut AdvancedReducer,
                Self::graph(this),
                Self::common(this),
                TFGraph::new_node_node_operator_node(
                    Self::graph(this),
                    CommonOperatorBuilder::throw(Self::common(this)),
                    effect,
                    control,
                ),
            );
            Node::kill(node);
            return AdvancedReducer::replace(Self::dead(this));
        }
        // If the input type is not (ref null? none) or bottom and we don't have type
        // inconsistencies, then the result type must be valid.
        let mut half_state: *const WasmLoadEliminationHalfState =
            if is_mutable { &raw const (*state).mutable_state } else { &raw const (*state).immutable_state };
        let lookup_result = WasmLoadEliminationHalfState::lookup_field(half_state, (*field_info).field_index, object);
        if !lookup_result.is_empty() && !Node::is_dead(lookup_result.value) {
            let mut replacement = Self::truncate_and_extend_or_type(
                this,
                lookup_result.value,
                effect,
                control,
                StructType::field((*field_info).type_, (*field_info).field_index as u32),
                (*field_info).is_signed,
            );
            if *get_mut_node_0(&raw mut replacement) == Self::dead(this) {
                // If the value is dead (unreachable), this whole code path is unreachable
                // and we can mark this control flow path as dead.
                AdvancedReducer::replace_with_value(
                    this as *mut AdvancedReducer,
                    node,
                    Self::dead(this),
                    Self::dead(this),
                    Self::dead(this),
                );
                AdvancedReducer::merge_control_to_end(
                    this as *mut AdvancedReducer,
                    Self::graph(this),
                    Self::common(this),
                    TFGraph::new_node_node_operator_node(
                        Self::graph(this),
                        CommonOperatorBuilder::throw(Self::common(this)),
                        effect,
                        control,
                    ),
                );
                Node::kill(node);
                return AdvancedReducer::replace(Self::dead(this));
            }
            if !(*get_mut_node_0(&raw mut replacement)).is_null() {
                AdvancedReducer::replace_with_value(
                    this as *mut AdvancedReducer,
                    node,
                    *get_mut_node_0(&raw mut replacement),
                    *get_mut_node_1(&raw mut replacement),
                    control,
                );
                Node::kill(node);
                return AdvancedReducer::replace(*get_mut_node_0(&raw mut replacement));
            }
        }
        half_state = WasmLoadEliminationHalfState::add_field(half_state, (*field_info).field_index, object, node);
        let new_state = if is_mutable {
            Zone::make_abstract_state::<WasmLoadEliminationHalfState, WasmLoadEliminationAbstractState>(
                Self::zone(this),
                *half_state,
                (*state).immutable_state,
            )
        } else {
            Zone::make_abstract_state::<WasmLoadEliminationHalfState, WasmLoadEliminationAbstractState>(
                Self::zone(this),
                (*state).mutable_state,
                *half_state,
            )
        } as *const WasmLoadEliminationAbstractState;
        Self::update_state(this, node, new_state)
    }

    pub unsafe fn reduce_wasm_struct_set(this: *mut Self, node: *mut Node) -> Reduction {
        let input_struct = NodeProperties::get_value_input(node, 0);
        let object = resolve_aliases(input_struct);
        let value = NodeProperties::get_value_input(node, 1);
        let effect = NodeProperties::get_effect_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        if matches!(Node::opcode(object), IrOpcodeValue::Dead) {
            return Reducer::no_change();
        }
        let state = NodeAuxData::<*const WasmLoadEliminationAbstractState>::get(&raw const (*this).node_states, effect);
        if state.is_null() {
            return Reducer::no_change();
        }
        if !NodeProperties::is_typed(input_struct) || !NodeProperties::get_type(input_struct).is_wasm() {
            // Also see the same pattern in reduce_wasm_struct_get. Note that this is
            // reached for cases where the struct_set has a value input that is
            // DeadValue(). Above we check for `object->opcode() == IrOpcode::Dead.
            // As an alternative that check could be extended to also check for
            // ... || object->opcode() == IrOpcode::DeadValue.
            // It seems that the DeadValue may be caused by
            // DeadCodeElimination::reduce_pure_node. If that finds any input that is a
            // Dead() node, it will replace that input with a DeadValue().
            return Reducer::no_change();
        }
        // Skip reduction if the input type is nullref. in this case, the struct get
        // will always trap.
        let struct_type = Type::as_wasm(&NodeProperties::get_type(input_struct)).type_;
        if WASM_NULL_REF.base.eq(struct_type) || WASM_SHARED_NULL_REF.base.eq(struct_type) {
            return Reducer::no_change();
        }
        let field_info = op_parameter::<WasmFieldInfo, OpEqualTo<WasmFieldInfo>, OpHash<WasmFieldInfo>>(Node::op(node));
        let is_mutable =
            StructTypeBase::mutability((*field_info).type_ as *const StructTypeBase, (*field_info).field_index as u32);
        // The struct.set is unreachable if its input struct is an uninhabitable type.
        // It can also be treated as unreachable if the field index is in the wrong
        // half state. This can happen if an object gets cast to two unrelated types
        // subsequently (as the state only tracks the field index) independent of the
        // underlying type.
        if struct_type.base.is_uninhabited()
            || !WasmLoadEliminationHalfState::lookup_field(
                if is_mutable { &raw const (*state).immutable_state } else { &raw const (*state).mutable_state },
                (*field_info).field_index,
                object,
            )
            .is_empty()
        {
            AdvancedReducer::replace_with_value(
                this as *mut AdvancedReducer,
                node,
                Self::dead(this),
                Self::dead(this),
                Self::dead(this),
            );
            AdvancedReducer::merge_control_to_end(
                this as *mut AdvancedReducer,
                Self::graph(this),
                Self::common(this),
                TFGraph::new_node_node_operator_node(
                    Self::graph(this),
                    CommonOperatorBuilder::throw(Self::common(this)),
                    effect,
                    control,
                ),
            );
            Node::kill(node);
            return AdvancedReducer::replace(Self::dead(this));
        }
        if is_mutable {
            let mut mutable_state = WasmLoadEliminationHalfState::kill_field(
                &raw const (*state).mutable_state,
                (*field_info).field_index,
                object,
            );
            mutable_state =
                WasmLoadEliminationHalfState::add_field(mutable_state, (*field_info).field_index, object, value);
            let new_state = Zone::make_abstract_state::<WasmLoadEliminationHalfState, WasmLoadEliminationAbstractState>(
                Self::zone(this),
                *mutable_state,
                (*state).immutable_state,
            ) as *const WasmLoadEliminationAbstractState;
            Self::update_state(this, node, new_state)
        } else {
            // We should not initialize the same immutable field twice.
            let immutable_state = WasmLoadEliminationHalfState::add_field(
                &raw const (*state).immutable_state,
                (*field_info).field_index,
                object,
                value,
            );
            let new_state = Zone::make_abstract_state::<WasmLoadEliminationHalfState, WasmLoadEliminationAbstractState>(
                Self::zone(this),
                (*state).mutable_state,
                *immutable_state,
            ) as *const WasmLoadEliminationAbstractState;
            Self::update_state(this, node, new_state)
        }
    }

    /// Reduce an operation that could be treated as a load from an immutable
    /// object.
    pub unsafe fn reduce_load_like_from_immutable(this: *mut Self, node: *mut Node, index: i32) -> Reduction {
        // The index must be negative as it is not a real load, to not confuse it with
        // actual loads.
        let object = resolve_aliases(NodeProperties::get_value_input(node, 0));
        let effect = NodeProperties::get_effect_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        if matches!(Node::opcode(object), IrOpcodeValue::Dead) {
            return Reducer::no_change();
        }
        let state = NodeAuxData::<*const WasmLoadEliminationAbstractState>::get(&raw const (*this).node_states, effect);
        if state.is_null() {
            return Reducer::no_change();
        }
        let mut immutable_state = &raw const (*state).immutable_state;
        let lookup_result = WasmLoadEliminationHalfState::lookup_field(immutable_state, index, object);
        if !lookup_result.is_empty() && !Node::is_dead(lookup_result.value) {
            AdvancedReducer::replace_with_value(
                this as *mut AdvancedReducer,
                node,
                lookup_result.value,
                effect,
                control,
            );
            Node::kill(node);
            return AdvancedReducer::replace(lookup_result.value);
        }
        immutable_state = WasmLoadEliminationHalfState::add_field(immutable_state, index, object, node);
        let new_state = Zone::make_abstract_state::<WasmLoadEliminationHalfState, WasmLoadEliminationAbstractState>(
            Self::zone(this),
            (*state).mutable_state,
            *immutable_state,
        ) as *const WasmLoadEliminationAbstractState;
        Self::update_state(this, node, new_state)
    }

    pub unsafe fn reduce_wasm_array_length(this: *mut Self, node: *mut Node) -> Reduction {
        Self::reduce_load_like_from_immutable(this, node, ARRAY_LENGTH_FIELD_INDEX)
    }

    pub unsafe fn reduce_wasm_array_initialize_length(this: *mut Self, node: *mut Node) -> Reduction {
        let object = resolve_aliases(NodeProperties::get_value_input(node, 0));
        let value = NodeProperties::get_value_input(node, 1);
        let effect = NodeProperties::get_effect_input(node, 0);
        if matches!(Node::opcode(object), IrOpcodeValue::Dead) {
            return Reducer::no_change();
        }
        let state = NodeAuxData::<*const WasmLoadEliminationAbstractState>::get(&raw const (*this).node_states, effect);
        if state.is_null() {
            return Reducer::no_change();
        }
        // We should not initialize the length twice.
        let immutable_state = WasmLoadEliminationHalfState::add_field(
            &raw const (*state).immutable_state,
            ARRAY_LENGTH_FIELD_INDEX,
            object,
            value,
        );
        let new_state = Zone::make_abstract_state::<WasmLoadEliminationHalfState, WasmLoadEliminationAbstractState>(
            Self::zone(this),
            (*state).mutable_state,
            *immutable_state,
        ) as *const WasmLoadEliminationAbstractState;
        Self::update_state(this, node, new_state)
    }

    pub unsafe fn reduce_string_prepare_for_get_codeunit(this: *mut Self, node: *mut Node) -> Reduction {
        let object = resolve_aliases(NodeProperties::get_value_input(node, 0));
        let effect = NodeProperties::get_effect_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        if matches!(Node::opcode(object), IrOpcodeValue::Dead) {
            return Reducer::no_change();
        }
        let state = NodeAuxData::<*const WasmLoadEliminationAbstractState>::get(&raw const (*this).node_states, effect);
        if state.is_null() {
            return Reducer::no_change();
        }
        let mut mutable_state = &raw const (*state).mutable_state;
        let lookup_result =
            WasmLoadEliminationHalfState::lookup_field(mutable_state, STRING_PREPARE_FOR_GET_CODEUNIT_INDEX, object);
        if !lookup_result.is_empty() && !Node::is_dead(lookup_result.value) {
            {
                let mut t = rt::room!([i32; 3]);
                *(&raw mut t as *mut i32) = 0;
                *(&raw mut t as *mut i32).add(1) = 1;
                *(&raw mut t as *mut i32).add(2) = 2;
                let range = initializer_list::<i32>::of(&raw mut t);
                for at_1 in rt::each(range.begin(), range.end()) {
                    let i = *at_1 as usize;
                    let proj_to_replace = NodeProperties::find_projection(node, i);
                    AdvancedReducer::replace_with_value(
                        this as *mut AdvancedReducer,
                        proj_to_replace,
                        NodeProperties::find_projection(lookup_result.value, i),
                        std::ptr::null_mut::<Node>(),
                        std::ptr::null_mut::<Node>(),
                    );
                    Node::kill(proj_to_replace);
                }
            }
            AdvancedReducer::replace_with_value(
                this as *mut AdvancedReducer,
                node,
                lookup_result.value,
                effect,
                control,
            );
            Node::kill(node);
            return AdvancedReducer::replace(lookup_result.value);
        }
        mutable_state =
            WasmLoadEliminationHalfState::add_field(mutable_state, STRING_PREPARE_FOR_GET_CODEUNIT_INDEX, object, node);
        let new_state = Zone::make_abstract_state::<WasmLoadEliminationHalfState, WasmLoadEliminationAbstractState>(
            Self::zone(this),
            *mutable_state,
            (*state).immutable_state,
        ) as *const WasmLoadEliminationAbstractState;
        Self::update_state(this, node, new_state)
    }

    pub unsafe fn reduce_string_as_wtf16(this: *mut Self, node: *mut Node) -> Reduction {
        Self::reduce_load_like_from_immutable(this, node, STRING_AS_WTF16_INDEX)
    }

    pub unsafe fn reduce_any_convert_extern(this: *mut Self, node: *mut Node) -> Reduction {
        // An externref is not immutable meaning it could change. However, the values
        // relevant for any.convert_extern (null, HeapNumber, Smi) are immutable, so
        // we can treat the externref as immutable.
        Self::reduce_load_like_from_immutable(this, node, ANY_CONVERT_EXTERN_INDEX)
    }

    pub unsafe fn reduce_other_node(this: *mut Self, node: *mut Node) -> Reduction {
        if Operator::effect_output_count(Node::op(node)) == 0 {
            return Reducer::no_change();
        }
        let effect = NodeProperties::get_effect_input(node, 0);
        let state = NodeAuxData::<*const WasmLoadEliminationAbstractState>::get(&raw const (*this).node_states, effect);
        // If we do not know anything about the predecessor, do not propagate just
        // yet because we will have to recompute anyway once we compute the
        // predecessor.
        if state.is_null() {
            return Reducer::no_change();
        }
        // If this {node} has some uncontrolled side effects (i.e. it is a call
        // without {NoWrite}), set its state to the immutable half-state of its
        // input state, otherwise to its input state.
        // Any cached string_prepare_for_get_code_unit nodes must be killed at any point
        // that can cause internalization or externalization of strings (i.e. that
        // can turn sequential strings into thin strings, or move characters
        // off-heap). Currently, that can only happen in JS, so from Wasm's point
        // of view only in calls.
        Self::update_state(
            this,
            node,
            if !Operator::has_property(Node::op(node), OperatorProperty::NoWrite) {
                Zone::make_abstract_state::<WasmLoadEliminationHalfState, WasmLoadEliminationAbstractState>(
                    Self::zone(this),
                    WasmLoadEliminationHalfState::new(Self::zone(this)),
                    (*state).immutable_state,
                )
            } else {
                state
            },
        )
    }

    pub unsafe fn reduce_start(this: *mut Self, node: *mut Node) -> Reduction {
        Self::update_state(this, node, Self::empty_state(this))
    }

    pub unsafe fn reduce_effect_phi(this: *mut Self, node: *mut Node) -> Reduction {
        let effect0 = NodeProperties::get_effect_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        let state0 =
            NodeAuxData::<*const WasmLoadEliminationAbstractState>::get(&raw const (*this).node_states, effect0);
        if state0.is_null() {
            return Reducer::no_change();
        }
        if matches!(Node::opcode(control), IrOpcodeValue::Loop) {
            // Here we rely on having only reducible loops:
            // The loop entry edge always dominates the header, so we can just take
            // the state from the first input, and compute the loop state based on it.
            let state = Self::compute_loop_state(this, node, state0);
            return Self::update_state(this, node, state);
        }
        // Shortcut for the case when we do not know anything about some input.
        let input_count = Operator::effect_input_count(Node::op(node));
        for i in 1..input_count {
            let effect = NodeProperties::get_effect_input(node, i);
            if NodeAuxData::<*const WasmLoadEliminationAbstractState>::get(&raw const (*this).node_states, effect)
                .is_null()
            {
                return Reducer::no_change();
            }
        }
        // Make a copy of the first input's state and intersect it with the state
        // from other inputs.
        // TODO(manoskouk): Consider computing phis for at least a subset of the
        // state.
        let state = Zone::make_with_args::<WasmLoadEliminationAbstractState>(Self::zone(this), state0);
        for i in 1..input_count {
            let input = NodeProperties::get_effect_input(node, i);
            WasmLoadEliminationAbstractState::intersect_with(
                state,
                NodeAuxData::<*const WasmLoadEliminationAbstractState>::get(&raw const (*this).node_states, input),
            );
        }
        Self::update_state(this, node, state)
    }
}

impl WasmLoadEliminationHalfState {
    // AbstractState implementation

    pub unsafe fn lookup_field(this: *const Self, field_index: i32, object: *mut Node) -> FieldOrElementValue {
        *PersistentMap::<*mut Node, FieldOrElementValue>::get(
            PersistentMap::<i32, PersistentMap<*mut Node, FieldOrElementValue>>::get(
                &raw const (*this).fields,
                &raw const field_index,
            ),
            &raw const object,
        )
    }

    pub unsafe fn add_field(this: *const Self, field_index: i32, object: *mut Node, value: *mut Node) -> *const Self {
        let new_state = Zone::make::<Self>((*this).zone, *this);
        Self::update(&raw mut (*new_state).fields, field_index, object, FieldOrElementValue::with_value(value));
        new_state
    }

    pub unsafe fn kill_field(this: *const Self, field_index: i32, object: *mut Node) -> *const Self {
        let same_index_map = PersistentMap::<i32, PersistentMap<*mut Node, FieldOrElementValue>>::get(
            &raw const (*this).fields,
            &raw const field_index,
        );
        let mut new_map = *same_index_map;
        let mut begin = PersistentMap::<*mut Node, FieldOrElementValue>::begin::<()>(same_index_map);
        let end = PersistentMap::<*mut Node, FieldOrElementValue>::end(same_index_map);
        while <PersistentMapIterator<*mut Node, FieldOrElementValue>>::ne(&raw const begin, &raw const end) {
            let pair = <PersistentMapIterator<*mut Node, FieldOrElementValue>>::deref_2(&raw const begin);
            if may_alias(pair.first, object) {
                PersistentMap::<*mut Node, FieldOrElementValue>::set(
                    &raw mut new_map,
                    pair.first,
                    FieldOrElementValue::new(),
                );
            }
            <PersistentMapIterator<*mut Node, FieldOrElementValue>>::inc(&raw mut begin);
        }
        let result = Zone::make::<Self>((*this).zone, *this);
        PersistentMap::<i32, PersistentMap<*mut Node, FieldOrElementValue>>::set(
            &raw mut (*result).fields,
            field_index,
            new_map,
        );
        result
    }
}

impl WasmLoadElimination {
    pub unsafe fn compute_loop_state(
        this: *const Self,
        node: *mut Node,
        mut state: *const WasmLoadEliminationAbstractState,
    ) -> *const WasmLoadEliminationAbstractState {
        if WasmLoadEliminationHalfState::is_empty(&raw const (*state).mutable_state) {
            return state;
        }
        rt::scoped!(queue<*mut Node, deque<*mut Node>>, queue = queue::<*mut Node, deque<*mut Node>>::new());
        rt::object!(temp_set_zone = Zone::construct(Zone::allocator(Self::zone(this)), c"ComputeLoopState".as_ptr()));
        rt::object!(visited = ZoneUnorderedSetNode::construct(temp_set_zone, 0));
        UnorderedSetNodeZoneAllocator::insert_copy(visited as *mut UnorderedSetNodeZoneAllocator, &raw const node);
        let mut i: i32 = 1;
        while i < Node::input_count(node).wrapping_sub(1) {
            queue::<*mut Node, deque<*mut Node>>::push_move::<64>(&raw mut queue, &mut Node::input_at(node, i));
            i += 1;
        }
        while !queue::<*mut Node, deque<*mut Node>>::empty(&raw const queue) {
            let current = *queue::<*mut Node, deque<*mut Node>>::front::<64>(&raw mut queue);
            queue::<*mut Node, deque<*mut Node>>::pop_2::<64>(&raw mut queue);
            if UnorderedSetNodeZoneAllocator::insert_copy(
                visited as *mut UnorderedSetNodeZoneAllocator,
                &raw const current,
            )
            .second
            {
                if matches!(Node::opcode(current), IrOpcodeValue::WasmStructSet) {
                    let object = NodeProperties::get_value_input(current, 0);
                    if matches!(Node::opcode(object), IrOpcodeValue::Dead)
                        || matches!(Node::opcode(object), IrOpcodeValue::DeadValue)
                    {
                        // We are in dead code. Bail out with no mutable state.
                        return Zone::make_abstract_state::<
                            WasmLoadEliminationHalfState,
                            WasmLoadEliminationAbstractState,
                        >(
                            Self::zone(this),
                            WasmLoadEliminationHalfState::new(Self::zone(this)),
                            (*state).immutable_state,
                        );
                    }
                    let field_info = *op_parameter::<WasmFieldInfo, OpEqualTo<WasmFieldInfo>, OpHash<WasmFieldInfo>>(
                        Node::op(current),
                    );
                    let is_mutable = StructTypeBase::mutability(
                        field_info.type_ as *const StructTypeBase,
                        field_info.field_index as u32,
                    );
                    if is_mutable {
                        let new_mutable_state = WasmLoadEliminationHalfState::kill_field(
                            &raw const (*state).mutable_state,
                            field_info.field_index,
                            object,
                        );
                        state = Zone::make_abstract_state::<
                            WasmLoadEliminationHalfState,
                            WasmLoadEliminationAbstractState,
                        >(
                            Self::zone(this), *new_mutable_state, (*state).immutable_state
                        );
                    } else {
                        // TODO(manoskouk): DCHECK
                    }
                } else if !Operator::has_property(Node::op(current), OperatorProperty::NoWrite) {
                    return Zone::make_abstract_state::<WasmLoadEliminationHalfState, WasmLoadEliminationAbstractState>(
                        Self::zone(this),
                        WasmLoadEliminationHalfState::new(Self::zone(this)),
                        (*state).immutable_state,
                    );
                }
                let mut i: i32 = 0;
                while i < Operator::effect_input_count(Node::op(current)) {
                    queue::<*mut Node, deque<*mut Node>>::push_move::<64>(
                        &raw mut queue,
                        &mut NodeProperties::get_effect_input(current, i),
                    );
                    i += 1;
                }
            }
        }
        state
    }
}

impl WasmLoadEliminationHalfState {
    pub unsafe fn intersect_with(this: *mut Self, that: *const Self) {
        let empty = FieldOrElementValue::new();
        let mut begin = PersistentMap::<i32, PersistentMap<*mut Node, FieldOrElementValue>>::begin::<
            PersistentMap<i32, PersistentMap<*mut Node, FieldOrElementValue>>,
        >(&raw const (*this).fields);
        let end = PersistentMap::<i32, PersistentMap<*mut Node, FieldOrElementValue>>::end(&raw const (*this).fields);
        while <PersistentMapIterator<i32, PersistentMap<*mut Node, FieldOrElementValue>>>::ne(
            &raw const begin,
            &raw const end,
        ) {
            let to_map =
                <PersistentMapIterator<i32, PersistentMap<*mut Node, FieldOrElementValue>>>::deref(&raw const begin);
            let mut to_map_copy = to_map.second;
            let key = to_map.first;
            let current_map = PersistentMap::<i32, PersistentMap<*mut Node, FieldOrElementValue>>::get(
                &raw const (*that).fields,
                &raw const key,
            );
            let mut begin_2 = PersistentMap::<*mut Node, FieldOrElementValue>::begin::<()>(&raw const to_map.second);
            let end_2 = PersistentMap::<*mut Node, FieldOrElementValue>::end(&raw const to_map.second);
            while <PersistentMapIterator<*mut Node, FieldOrElementValue>>::ne(&raw const begin_2, &raw const end_2) {
                let value = <PersistentMapIterator<*mut Node, FieldOrElementValue>>::deref_2(&raw const begin_2);
                if (*PersistentMap::<*mut Node, FieldOrElementValue>::get(current_map, &raw const value.first))
                    .ne(value.second)
                {
                    PersistentMap::<*mut Node, FieldOrElementValue>::set(&raw mut to_map_copy, value.first, empty);
                }
                <PersistentMapIterator<*mut Node, FieldOrElementValue>>::inc(&raw mut begin_2);
            }
            PersistentMap::<i32, PersistentMap<*mut Node, FieldOrElementValue>>::set(
                &raw mut (*this).fields,
                key,
                to_map_copy,
            );
            <PersistentMapIterator<i32, PersistentMap<*mut Node, FieldOrElementValue>>>::inc::<
                PersistentMap<i32, PersistentMap<*mut Node, FieldOrElementValue>>,
            >(&raw mut begin);
        }
    }
}

impl WasmLoadElimination {
    /// Constructor/ trivial accessors
    pub unsafe fn construct(
        this: *mut Self,
        editor: *mut AdvancedReducerEditor,
        jsgraph: *mut JSGraph,
        zone: *mut Zone,
    ) {
        *(this as *mut AdvancedReducer) = AdvancedReducer::new(editor);
        (*this).base.base.vptr = rt::table!(WASM_LOAD_ELIMINATION_VTABLE);
        WasmLoadEliminationAbstractState::construct(&raw mut (*this).empty_state, zone);
        (*this).node_states = NodeAuxData::<*const WasmLoadEliminationAbstractState>::with_initial_size(
            TFGraph::node_count(MachineGraph::graph(jsgraph as *const MachineGraph)),
            zone,
        );
        (*this).jsgraph = jsgraph;
        (*this).dead = MachineGraph::dead(jsgraph as *mut MachineGraph);
        (*this).zone = zone;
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
