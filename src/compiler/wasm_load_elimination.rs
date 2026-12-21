// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/wasm-load-elimination.cc, src/compiler/wasm-load-elimination.h

use std::ptr;
use crate::lib::deque::deque;
use crate::lib::initializer_list::initializer_list;
use crate::lib::queue::queue;
use crate::lib::tuple::{get_mut_ptr_0_ptr, get_mut_ptr_1_ptr, tuple_2};
use crate::lib::unordered_set::UnorderedSetNodeZoneAllocator;
use crate::src::compiler::common_operator::CommonOperatorBuilder;
use crate::src::compiler::graph_reducer::{AdvancedReducer, AdvancedReducerEditor, Reducer, Reduction};
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::machine_operator::MachineOperatorBuilder;
use crate::src::compiler::node::Node;
use crate::src::compiler::node_aux_data::NodeAuxData;
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::operator::{OpEqualTo, OpHash, OperatorProperty, op_parameter};
use crate::src::compiler::persistent_map::{PersistentMap, PersistentMapNode};
use crate::src::compiler::simplified_operator::WasmFieldInfo;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turbofan_types::Type;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::wasm::value_type::{ValueType, WASM_I16, WASM_I8, WASM_NULL_REF, WASM_SHARED_NULL_REF};
use crate::src::wasm::wasm_module::WasmModule;
use crate::src::wasm::wasm_subtyping::{TypeInModule, is_subtype_of_value_type};
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneUnorderedSetNode;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::wasm::value_type::WASM_I32};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmLoadElimination {
    pub base: AdvancedReducer,
    pub empty_state: WasmLoadEliminationAbstractState,
    pub node_states: NodeAuxData<Ptr<WasmLoadEliminationAbstractState>>,
    pub jsgraph: Ptr<JSGraph>,
    pub dead: Ptr<Node>,
    pub zone: Ptr<Zone>,
}

rt::derives!(WasmLoadElimination, base: AdvancedReducer);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldOrElementValue {
    pub value: Ptr<Node>,
}

impl FieldOrElementValue {
    #[inline]
    pub unsafe fn new() -> Self { Self { value: Ptr::null() } }

    #[inline]
    pub unsafe fn with_value(value: Ptr<Node>) -> Self { Self { value } }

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
    pub zone: Ptr<Zone>,
    pub fields: PersistentMap<i32, PersistentMap<Ptr<Node>, FieldOrElementValue>>,
    pub elements: PersistentMapNode,
}

impl WasmLoadEliminationHalfState {
    #[inline]
    pub unsafe fn new(zone: Ptr<Zone>) -> Self {
        Self {
            zone,
            fields: PersistentMap::new(
                zone,
                PersistentMap::<Ptr<Node>, FieldOrElementValue>::new(zone, FieldOrElementValue::new()),
            ),
            elements: PersistentMapNode::new(zone, PersistentMap::new(zone, FieldOrElementValue::new())),
        }
    }

    #[inline]
    pub unsafe fn equals(&self, that: Ptr<Self>) -> bool {
        self.fields.eq(that.fields.p()) && self.elements.eq(that.elements.p())
    }

    #[inline]
    pub unsafe fn is_empty(&self) -> bool {
        self.fields
            .begin::<PersistentMap<i32, PersistentMap<Ptr<Node>, FieldOrElementValue>>>()
            .eq(Ptr::to(&mut self.fields.end()))
            && self.elements.begin().eq(Ptr::to(&mut self.elements.end()))
    }

    /// Update {map} so that {map.Get(outer_key).Get(inner_key)} returns {info}.
    #[inline]
    pub unsafe fn update(
        map: Ptr<PersistentMap<i32, PersistentMap<Ptr<Node>, FieldOrElementValue>>>,
        outer_key: i32,
        inner_key: Ptr<Node>,
        info: FieldOrElementValue,
    ) {
        let map_copy = *map.get(outer_key.p());
        map_copy.set(inner_key, info);
        map.set(outer_key, map_copy);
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
    pub unsafe fn construct(&self, zone: Ptr<Zone>) {
        self.m().mutable_state = WasmLoadEliminationHalfState::new(zone);
        self.m().immutable_state = WasmLoadEliminationHalfState::new(zone);
    }

    #[inline]
    pub unsafe fn construct_with_mutable_state(
        &self,
        mutable_state: WasmLoadEliminationHalfState,
        immutable_state: WasmLoadEliminationHalfState,
    ) {
        self.m().mutable_state = mutable_state;
        self.m().immutable_state = immutable_state;
    }

    #[inline]
    pub unsafe fn equals(&self, that: Ptr<Self>) -> bool {
        self.immutable_state.equals(that.immutable_state.p()) && self.mutable_state.equals(that.mutable_state.p())
    }

    #[inline]
    pub unsafe fn intersect_with(&self, that: Ptr<Self>) {
        self.mutable_state.intersect_with(that.mutable_state.p());
        self.immutable_state.intersect_with(that.immutable_state.p());
    }
}

impl WasmLoadElimination {
    #[inline]
    pub unsafe fn destroy(&self) { AdvancedReducer::destroy(self); }

    #[inline]
    pub unsafe fn reducer_name(&self) -> Ptr<i8> { c"WasmLoadElimination".p() }

    #[inline]
    pub unsafe fn jsgraph(&self) -> Ptr<JSGraph> { self.jsgraph }

    #[inline]
    pub unsafe fn dead(&self) -> Ptr<Node> { self.dead }

    #[inline]
    pub unsafe fn zone(&self) -> Ptr<Zone> { self.zone }

    #[inline]
    pub unsafe fn empty_state(&self) -> Ptr<WasmLoadEliminationAbstractState> { self.empty_state.p() }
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
    unsafe fn destroy(this: *mut WasmLoadElimination) { WasmLoadElimination::destroy(&*this) }
}

pub static WASM_LOAD_ELIMINATION_VTABLE: rt::Const<(rt::VTable<WasmLoadEliminationVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: WasmLoadEliminationVtable {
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

// Helpers

pub unsafe fn types_unrelated_value_type(type1: ValueType, type2: ValueType, module: Ptr<WasmModule>) -> bool {
    !is_subtype_of_value_type(type1, type2, module) && !is_subtype_of_value_type(type2, type1, module)
}

pub unsafe fn types_unrelated(lhs: Ptr<Node>, rhs: Ptr<Node>) -> bool {
    let type1 = NodeProperties::get_type(lhs).as_wasm();
    let type2 = NodeProperties::get_type(rhs).as_wasm();
    rt::dcheck!(type1.module == type2.module);
    types_unrelated_value_type(type1.type_, type2.type_, type1.module)
}

pub unsafe fn is_fresh(node: Ptr<Node>) -> bool {
    matches!(node.opcode(), IrOpcodeValue::Allocate) || matches!(node.opcode(), IrOpcodeValue::AllocateRaw)
}

pub unsafe fn is_constant(node: Ptr<Node>) -> bool {
    matches!(node.opcode(), IrOpcodeValue::Parameter) || matches!(node.opcode(), IrOpcodeValue::HeapConstant)
}

pub unsafe fn may_alias(lhs: Ptr<Node>, rhs: Ptr<Node>) -> bool {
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

pub unsafe fn resolve_aliases(mut node: Ptr<Node>) -> Ptr<Node> {
    while matches!(node.opcode(), IrOpcodeValue::WasmTypeCast)
        || matches!(node.opcode(), IrOpcodeValue::WasmTypeCastAbstract)
        || matches!(node.opcode(), IrOpcodeValue::AssertNotNull)
        || matches!(node.opcode(), IrOpcodeValue::TypeGuard)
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
    pub unsafe fn update_state(&self, node: Ptr<Node>, state: Ptr<WasmLoadEliminationAbstractState>) -> Reduction {
        let original = self.node_states.get(node);
        // Only signal that the {node} has Changed, if the information about {state}
        // has changed wrt. the {original}.
        if state != original {
            if original.is_null() || !state.equals(original) {
                self.node_states.set(node, state.p());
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
        &self,
        value: Ptr<Node>,
        effect: Ptr<Node>,
        control: Ptr<Node>,
        field_type: ValueType,
        is_signed: bool,
    ) -> tuple_2<Ptr<Node>, Ptr<Node>> {
        if matches!(value.opcode(), IrOpcodeValue::Dead) || matches!(value.opcode(), IrOpcodeValue::DeadValue) {
            return tuple_2::new_0(self.dead(), self.dead());
        }
        // The value might be untyped or have a non-Wasm type (e.g. Type::None() from
        // DeadCodeElimination, or a JS node in case of Wasm inlined into JS). Without
        // a concrete Wasm type we cannot verify representation compatibility.
        if !NodeProperties::is_typed(value) {
            return tuple_2::<Ptr<Node>, Ptr<Node>>::new_0_ptrrtcvoid(
                Ptr::to(&mut Ptr::null()),
                Ptr::to(&mut Ptr::null()),
            );
        }
        let value_type = NodeProperties::get_type(value);
        if !value_type.is_wasm() {
            return tuple_2::<Ptr<Node>, Ptr<Node>>::new_0_ptrrtcvoid(
                Ptr::to(&mut Ptr::null()),
                Ptr::to(&mut Ptr::null()),
            );
        }
        let node_type = value_type.as_wasm();
        if node_type.type_.is_top() {
            return tuple_2::<Ptr<Node>, Ptr<Node>>::new_0_ptrrtcvoid(
                Ptr::to(&mut Ptr::null()),
                Ptr::to(&mut Ptr::null()),
            );
        }
        let unpacked_field_type = field_type.unpacked();
        if node_type.type_.is_uninhabited()
            || types_unrelated_value_type(node_type.type_, unpacked_field_type, node_type.module)
        {
            // Uninhabited or unrelated types can occur as a result of unreachable code.
            // Example: Storing a value x of type A in a struct, then casting the struct
            // to a different struct type to then load type B from the same offset
            // results in trying to replace the load with value x.
            return tuple_2::new_0(self.dead(), self.dead());
        }
        if WASM_I8.eq(field_type) || WASM_I16.eq(field_type) {
            rt::dcheck!(WASM_I32.eq(node_type.type_));
            let ret_: Ptr<Node> = if is_signed {
                let shift: i32 = 32 - 8 * field_type.value_kind_size() as i32;
                self.graph().new_node_with_2_nodes(
                    self.machine().word32_sar(),
                    self.graph().new_node_with_2_nodes(
                        self.machine().word32_shl(),
                        value,
                        self.jsgraph().int32_constant(shift),
                    ),
                    self.jsgraph().int32_constant(shift),
                )
            } else {
                let mask: i32 = 1i32.wrapping_shl((8 * field_type.value_kind_size() as i32) as u32).wrapping_sub(1);
                self.graph().new_node_with_2_nodes(
                    self.machine().word32_and(),
                    value,
                    self.jsgraph().int32_constant(mask),
                )
            };
            NodeProperties::set_type(ret_, value_type);
            return tuple_2::new_0(ret_, effect);
        }
        if !is_subtype_of_value_type(node_type.type_, field_type, node_type.module) {
            let type_ = Type::wasm(TypeInModule::with_type(field_type, node_type.module), self.graph().zone());
            let ret_ = self.graph().new_node_with_3_nodes(self.common().type_guard(type_), value, effect, control);
            NodeProperties::set_type(ret_, type_);
            return tuple_2::new_0(ret_, ret_);
        }
        tuple_2::new_0(value, effect)
    }

    // Reductions

    pub unsafe fn reduce(&self, node: Ptr<Node>) -> Reduction {
        if V8_FLAGS.trace_turbo_load_elimination.to_value() {
            // TODO(manoskouk): Add some tracing.
        }
        match node.opcode() {
            IrOpcodeValue::WasmStructGet => self.reduce_wasm_struct_get(node),
            IrOpcodeValue::WasmStructSet => self.reduce_wasm_struct_set(node),
            IrOpcodeValue::WasmArrayLength => self.reduce_wasm_array_length(node),
            IrOpcodeValue::WasmArrayInitializeLength => self.reduce_wasm_array_initialize_length(node),
            IrOpcodeValue::StringPrepareForGetCodeunit => self.reduce_string_prepare_for_get_codeunit(node),
            IrOpcodeValue::StringAsWtf16 => self.reduce_string_as_wtf16(node),
            IrOpcodeValue::WasmAnyConvertExtern => self.reduce_any_convert_extern(node),
            IrOpcodeValue::EffectPhi => self.reduce_effect_phi(node),
            IrOpcodeValue::Dead => Reducer::no_change(),
            IrOpcodeValue::Start => self.reduce_start(node),
            _ => self.reduce_other_node(node),
        }
    }

    pub unsafe fn reduce_wasm_struct_get(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::WasmStructGet));
        let input_struct = NodeProperties::get_value_input(node, 0);
        let object = resolve_aliases(input_struct);
        let effect = NodeProperties::get_effect_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        if matches!(object.opcode(), IrOpcodeValue::Dead) {
            return Reducer::no_change();
        }
        let state = self.node_states.get(effect);
        if state.is_null() {
            return Reducer::no_change();
        }
        let field_info = op_parameter::<WasmFieldInfo, OpEqualTo<WasmFieldInfo>, OpHash<WasmFieldInfo>>(node.op());
        let is_mutable = field_info.type_.mutability(field_info.field_index as u32);
        if !NodeProperties::is_typed(input_struct) || !NodeProperties::get_type(input_struct).is_wasm() {
            // The input should always be typed.  https://crbug.com/1507106 reported
            // that we can end up with Type None here instead of a wasm type.
            // In the worst case this only means that we miss a potential optimization,
            // still the assumption is that all inputs into struct_get should be typed.
            return Reducer::no_change();
        }
        // Skip reduction if the input type is nullref. in this case, the struct get
        // will always trap.
        let struct_type = NodeProperties::get_type(input_struct).as_wasm().type_;
        if WASM_NULL_REF.eq(struct_type) || WASM_SHARED_NULL_REF.eq(struct_type) {
            return Reducer::no_change();
        }
        // The node is in unreachable code if its input is uninhabitable (bottom or
        // ref none type). It can also be treated as unreachable if the field index is
        // in the wrong half state. This can happen if an object gets cast to two
        // unrelated types subsequently (as the state only tracks the field index)
        // independent of the underlying type.
        if struct_type.is_uninhabited()
            || !(if is_mutable { state.immutable_state.p() } else { state.mutable_state.p() })
                .lookup_field(field_info.field_index, object)
                .is_empty()
        {
            self.replace_with_value(node, self.dead(), self.dead(), self.dead());
            self.merge_control_to_end(
                self.graph(),
                self.common(),
                self.graph().new_node_with_2_nodes(self.common().throw(), effect, control),
            );
            node.kill();
            return AdvancedReducer::replace(self.dead());
        }
        // If the input type is not (ref null? none) or bottom and we don't have type
        // inconsistencies, then the result type must be valid.
        rt::dcheck!(!NodeProperties::get_type(node).as_wasm().type_.base.is_bottom());
        let mut half_state: Ptr<WasmLoadEliminationHalfState> =
            if is_mutable { state.mutable_state.p() } else { state.immutable_state.p() };
        let lookup_result = half_state.lookup_field(field_info.field_index, object);
        if !lookup_result.is_empty() && !lookup_result.value.is_dead() {
            let mut replacement = self.truncate_and_extend_or_type(
                lookup_result.value,
                effect,
                control,
                field_info.type_.field(field_info.field_index as u32),
                field_info.is_signed,
            );
            if *get_mut_ptr_0_ptr(replacement.p()) == self.dead() {
                // If the value is dead (unreachable), this whole code path is unreachable
                // and we can mark this control flow path as dead.
                self.replace_with_value(node, self.dead(), self.dead(), self.dead());
                self.merge_control_to_end(
                    self.graph(),
                    self.common(),
                    self.graph().new_node_with_2_nodes(self.common().throw(), effect, control),
                );
                node.kill();
                return AdvancedReducer::replace(self.dead());
            }
            if !(*get_mut_ptr_0_ptr(replacement.p())).is_null() {
                self.replace_with_value(
                    node,
                    *get_mut_ptr_0_ptr(replacement.p()),
                    *get_mut_ptr_1_ptr(replacement.p()),
                    control,
                );
                node.kill();
                return AdvancedReducer::replace(*get_mut_ptr_0_ptr(replacement.p()));
            }
        }
        half_state = half_state.add_field(field_info.field_index, object, node);
        let new_state: Ptr<WasmLoadEliminationAbstractState> = if is_mutable {
            self.zone().make_abstract_state_half_state_2(*half_state, state.immutable_state)
        } else {
            self.zone().make_abstract_state_half_state_2(state.mutable_state, *half_state)
        };
        self.update_state(node, new_state)
    }

    pub unsafe fn reduce_wasm_struct_set(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::WasmStructSet));
        let input_struct = NodeProperties::get_value_input(node, 0);
        let object = resolve_aliases(input_struct);
        let value = NodeProperties::get_value_input(node, 1);
        let effect = NodeProperties::get_effect_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        if matches!(object.opcode(), IrOpcodeValue::Dead) {
            return Reducer::no_change();
        }
        let state = self.node_states.get(effect);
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
        let struct_type = NodeProperties::get_type(input_struct).as_wasm().type_;
        if WASM_NULL_REF.eq(struct_type) || WASM_SHARED_NULL_REF.eq(struct_type) {
            return Reducer::no_change();
        }
        let field_info = op_parameter::<WasmFieldInfo, OpEqualTo<WasmFieldInfo>, OpHash<WasmFieldInfo>>(node.op());
        let is_mutable = field_info.type_.mutability(field_info.field_index as u32);
        // The struct.set is unreachable if its input struct is an uninhabitable type.
        // It can also be treated as unreachable if the field index is in the wrong
        // half state. This can happen if an object gets cast to two unrelated types
        // subsequently (as the state only tracks the field index) independent of the
        // underlying type.
        if struct_type.is_uninhabited()
            || !(if is_mutable { state.immutable_state.p() } else { state.mutable_state.p() })
                .lookup_field(field_info.field_index, object)
                .is_empty()
        {
            self.replace_with_value(node, self.dead(), self.dead(), self.dead());
            self.merge_control_to_end(
                self.graph(),
                self.common(),
                self.graph().new_node_with_2_nodes(self.common().throw(), effect, control),
            );
            node.kill();
            return AdvancedReducer::replace(self.dead());
        }
        if is_mutable {
            let mut mutable_state = state.mutable_state.kill_field(field_info.field_index, object);
            mutable_state = mutable_state.add_field(field_info.field_index, object, value);
            let new_state = self.zone().make_abstract_state_half_state_2(*mutable_state, state.immutable_state);
            self.update_state(node, new_state)
        } else {
            // We should not initialize the same immutable field twice.
            rt::dcheck!(state.immutable_state.lookup_field(field_info.field_index, object).is_empty());
            let immutable_state = state.immutable_state.add_field(field_info.field_index, object, value);
            let new_state = self.zone().make_abstract_state_half_state_2(state.mutable_state, *immutable_state);
            self.update_state(node, new_state)
        }
    }

    /// Reduce an operation that could be treated as a load from an immutable
    /// object.
    pub unsafe fn reduce_load_like_from_immutable(&self, node: Ptr<Node>, index: i32) -> Reduction {
        // The index must be negative as it is not a real load, to not confuse it with
        // actual loads.
        rt::dcheck!(index < 0);
        let object = resolve_aliases(NodeProperties::get_value_input(node, 0));
        let effect = NodeProperties::get_effect_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        if matches!(object.opcode(), IrOpcodeValue::Dead) {
            return Reducer::no_change();
        }
        let state = self.node_states.get(effect);
        if state.is_null() {
            return Reducer::no_change();
        }
        let mut immutable_state = state.immutable_state.p();
        let lookup_result = immutable_state.lookup_field(index, object);
        if !lookup_result.is_empty() && !lookup_result.value.is_dead() {
            self.replace_with_value(node, lookup_result.value, effect, control);
            node.kill();
            return AdvancedReducer::replace(lookup_result.value);
        }
        immutable_state = immutable_state.add_field(index, object, node);
        let new_state = self.zone().make_abstract_state_half_state_2(state.mutable_state, *immutable_state);
        self.update_state(node, new_state)
    }

    // DCHECK_EQ(node->opcode(), IrOpcode::WasmArrayLength);
    pub unsafe fn reduce_wasm_array_length(&self, node: Ptr<Node>) -> Reduction {
        self.reduce_load_like_from_immutable(node, ARRAY_LENGTH_FIELD_INDEX)
    }

    pub unsafe fn reduce_wasm_array_initialize_length(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::WasmArrayInitializeLength));
        let object = resolve_aliases(NodeProperties::get_value_input(node, 0));
        let value = NodeProperties::get_value_input(node, 1);
        let effect = NodeProperties::get_effect_input(node, 0);
        if matches!(object.opcode(), IrOpcodeValue::Dead) {
            return Reducer::no_change();
        }
        let state = self.node_states.get(effect);
        if state.is_null() {
            return Reducer::no_change();
        }
        // We should not initialize the length twice.
        rt::dcheck!(state.immutable_state.lookup_field(ARRAY_LENGTH_FIELD_INDEX, object).is_empty());
        let immutable_state = state.immutable_state.add_field(ARRAY_LENGTH_FIELD_INDEX, object, value);
        let new_state = self.zone().make_abstract_state_half_state_2(state.mutable_state, *immutable_state);
        self.update_state(node, new_state)
    }

    pub unsafe fn reduce_string_prepare_for_get_codeunit(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::StringPrepareForGetCodeunit));
        let object = resolve_aliases(NodeProperties::get_value_input(node, 0));
        let effect = NodeProperties::get_effect_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        if matches!(object.opcode(), IrOpcodeValue::Dead) {
            return Reducer::no_change();
        }
        let state = self.node_states.get(effect);
        if state.is_null() {
            return Reducer::no_change();
        }
        let mut mutable_state = state.mutable_state.p();
        let lookup_result = mutable_state.lookup_field(STRING_PREPARE_FOR_GET_CODEUNIT_INDEX, object);
        if !lookup_result.is_empty() && !lookup_result.value.is_dead() {
            {
                let mut t = rt::room!([i32; 3]);
                *t.p().cast::<i32>().m() = 0;
                *t.p().cast::<i32>().add(1).m() = 1;
                *t.p().cast::<i32>().add(2).m() = 2;
                let range = initializer_list::<i32>::of(t.p().raw());
                for at_1 in rt::each(range.begin(), range.end()) {
                    let i = *at_1 as usize;
                    let proj_to_replace = NodeProperties::find_projection(node, i);
                    self.replace_with_value(
                        proj_to_replace,
                        NodeProperties::find_projection(lookup_result.value, i),
                        Ptr::null(),
                        Ptr::null(),
                    );
                    proj_to_replace.kill();
                }
            }
            self.replace_with_value(node, lookup_result.value, effect, control);
            node.kill();
            return AdvancedReducer::replace(lookup_result.value);
        }
        mutable_state = mutable_state.add_field(STRING_PREPARE_FOR_GET_CODEUNIT_INDEX, object, node);
        let new_state = self.zone().make_abstract_state_half_state_2(*mutable_state, state.immutable_state);
        self.update_state(node, new_state)
    }

    // DCHECK_EQ(node->opcode(), IrOpcode::StringAsWtf16);
    pub unsafe fn reduce_string_as_wtf16(&self, node: Ptr<Node>) -> Reduction {
        self.reduce_load_like_from_immutable(node, STRING_AS_WTF16_INDEX)
    }

    pub unsafe fn reduce_any_convert_extern(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::WasmAnyConvertExtern));
        // An externref is not immutable meaning it could change. However, the values
        // relevant for any.convert_extern (null, HeapNumber, Smi) are immutable, so
        // we can treat the externref as immutable.
        self.reduce_load_like_from_immutable(node, ANY_CONVERT_EXTERN_INDEX)
    }

    pub unsafe fn reduce_other_node(&self, node: Ptr<Node>) -> Reduction {
        if node.op().effect_output_count() == 0 {
            return Reducer::no_change();
        }
        rt::dcheck!(node.op().effect_input_count() == 1);
        let effect = NodeProperties::get_effect_input(node, 0);
        let state = self.node_states.get(effect);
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
        self.update_state(
            node,
            if !node.op().has_property(OperatorProperty::NoWrite) {
                self.zone().make_abstract_state_half_state_2(
                    WasmLoadEliminationHalfState::new(self.zone()),
                    state.immutable_state,
                )
            } else {
                state
            },
        )
    }

    pub unsafe fn reduce_start(&self, node: Ptr<Node>) -> Reduction { self.update_state(node, self.empty_state()) }

    pub unsafe fn reduce_effect_phi(&self, node: Ptr<Node>) -> Reduction {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::EffectPhi));
        let effect0 = NodeProperties::get_effect_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        let state0 = self.node_states.get(effect0);
        if state0.is_null() {
            return Reducer::no_change();
        }
        if matches!(control.opcode(), IrOpcodeValue::Loop) {
            // Here we rely on having only reducible loops:
            // The loop entry edge always dominates the header, so we can just take
            // the state from the first input, and compute the loop state based on it.
            let state = self.compute_loop_state(node, state0);
            return self.update_state(node, state);
        }
        rt::dcheck!(matches!(control.opcode(), IrOpcodeValue::Merge));
        // Shortcut for the case when we do not know anything about some input.
        let input_count = node.op().effect_input_count();
        for i in 1..input_count {
            let effect = NodeProperties::get_effect_input(node, i);
            if self.node_states.get(effect).is_null() {
                return Reducer::no_change();
            }
        }
        // Make a copy of the first input's state and intersect it with the state
        // from other inputs.
        // TODO(manoskouk): Consider computing phis for at least a subset of the
        // state.
        let state = self.zone().make_with_args(state0);
        for i in 1..input_count {
            let input = NodeProperties::get_effect_input(node, i);
            state.intersect_with(self.node_states.get(input));
        }
        self.update_state(node, state)
    }
}

impl WasmLoadEliminationHalfState {
    // AbstractState implementation

    pub unsafe fn lookup_field(&self, field_index: i32, object: Ptr<Node>) -> FieldOrElementValue {
        *self.fields.get(field_index.p()).get(object.p())
    }

    pub unsafe fn add_field(&self, field_index: i32, object: Ptr<Node>, value: Ptr<Node>) -> Ptr<Self> {
        let new_state = self.zone.make(*self);
        Self::update(new_state.fields.p(), field_index, object, FieldOrElementValue::with_value(value));
        new_state
    }

    pub unsafe fn kill_field(&self, field_index: i32, object: Ptr<Node>) -> Ptr<Self> {
        let same_index_map = self.fields.get(field_index.p());
        let new_map = *same_index_map;
        let begin = same_index_map.begin::<()>();
        let end = same_index_map.end();
        while begin.ne(end.p()) {
            let pair = begin.deref();
            if may_alias(pair.first, object) {
                new_map.set(pair.first, FieldOrElementValue::new());
            }
            begin.inc();
        }
        let result = self.zone.make(*self);
        result.fields.set(field_index, new_map);
        result
    }
}

impl WasmLoadElimination {
    pub unsafe fn compute_loop_state(
        &self,
        node: Ptr<Node>,
        mut state: Ptr<WasmLoadEliminationAbstractState>,
    ) -> Ptr<WasmLoadEliminationAbstractState> {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::EffectPhi));
        if state.mutable_state.is_empty() {
            return state;
        }
        rt::scoped!(queue<Ptr<Node>, deque<Ptr<Node>>>, queue = queue::<Ptr<Node>, deque<Ptr<Node>>>::new());
        rt::object!(temp_set_zone = Zone::construct(self.zone().allocator(), c"ComputeLoopState".p()));
        rt::object!(visited = ZoneUnorderedSetNode::construct(temp_set_zone, 0));
        UnorderedSetNodeZoneAllocator::insert_copy(&*visited, node.p());
        let mut i: i32 = 1;
        while i < node.input_count().wrapping_sub(1) {
            queue.push_move::<64>(Ptr::to(&mut node.input_at(i)));
            i += 1;
        }
        while !queue.empty() {
            let current = *queue.front::<64>();
            queue.pop_2::<64>();
            if UnorderedSetNodeZoneAllocator::insert_copy(&*visited, current.p()).second {
                if matches!(current.opcode(), IrOpcodeValue::WasmStructSet) {
                    let object = NodeProperties::get_value_input(current, 0);
                    if matches!(object.opcode(), IrOpcodeValue::Dead)
                        || matches!(object.opcode(), IrOpcodeValue::DeadValue)
                    {
                        // We are in dead code. Bail out with no mutable state.
                        return self.zone().make_abstract_state_half_state_2(
                            WasmLoadEliminationHalfState::new(self.zone()),
                            state.immutable_state,
                        );
                    }
                    let field_info =
                        *op_parameter::<WasmFieldInfo, OpEqualTo<WasmFieldInfo>, OpHash<WasmFieldInfo>>(current.op());
                    let is_mutable = field_info.type_.mutability(field_info.field_index as u32);
                    if is_mutable {
                        let new_mutable_state = state.mutable_state.kill_field(field_info.field_index, object);
                        state = self.zone().make_abstract_state_half_state_2(*new_mutable_state, state.immutable_state);
                    } else {
                        // TODO(manoskouk): DCHECK
                    }
                } else if !current.op().has_property(OperatorProperty::NoWrite) {
                    return self.zone().make_abstract_state_half_state_2(
                        WasmLoadEliminationHalfState::new(self.zone()),
                        state.immutable_state,
                    );
                }
                let mut i: i32 = 0;
                while i < current.op().effect_input_count() {
                    queue.push_move::<64>(Ptr::to(&mut NodeProperties::get_effect_input(current, i)));
                    i += 1;
                }
            }
        }
        state
    }
}

impl WasmLoadEliminationHalfState {
    pub unsafe fn intersect_with(&self, that: Ptr<Self>) {
        let empty = FieldOrElementValue::new();
        let begin = self.fields.begin::<PersistentMap<i32, PersistentMap<Ptr<Node>, FieldOrElementValue>>>();
        let end = self.fields.end();
        while begin.ne(end.p()) {
            let to_map = begin.deref_2();
            let to_map_copy = to_map.second;
            let key = to_map.first;
            let current_map = that.fields.get(key.p());
            let begin_2 = to_map.second.begin::<()>();
            let end_2 = to_map.second.end();
            while begin_2.ne(end_2.p()) {
                let value = begin_2.deref();
                if (*current_map.get(value.first.p())).ne(value.second) {
                    to_map_copy.set(value.first, empty);
                }
                begin_2.inc();
            }
            self.fields.set(key, to_map_copy);
            begin.inc::<PersistentMap<i32, PersistentMap<Ptr<Node>, FieldOrElementValue>>>();
        }
    }
}

impl WasmLoadElimination {
    /// Constructor/ trivial accessors
    pub unsafe fn construct(&self, editor: Ptr<AdvancedReducerEditor>, jsgraph: Ptr<JSGraph>, zone: Ptr<Zone>) {
        *self.p().cast::<AdvancedReducer>().m() = AdvancedReducer::new(editor);
        self.m().vptr = Ptr::new(rt::table!(WASM_LOAD_ELIMINATION_VTABLE));
        self.empty_state.construct(zone);
        self.m().node_states =
            NodeAuxData::<Ptr<WasmLoadEliminationAbstractState>>::with_initial_size(jsgraph.graph().node_count(), zone);
        self.m().jsgraph = jsgraph;
        self.m().dead = jsgraph.dead();
        self.m().zone = zone;
    }

    pub unsafe fn common(&self) -> Ptr<CommonOperatorBuilder> { self.jsgraph().common() }

    pub unsafe fn machine(&self) -> Ptr<MachineOperatorBuilder> { self.jsgraph().machine() }

    pub unsafe fn graph(&self) -> Ptr<TFGraph> { self.jsgraph().graph() }

    pub unsafe fn isolate(&self) -> Ptr<Isolate> { self.jsgraph().isolate() }
}
