// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/csa-load-elimination.cc, src/compiler/csa-load-elimination.h

use crate::lib::deque::deque;
use crate::lib::queue::queue;
use crate::lib::unordered_set::UnorderedSetNodeAllocator;
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::machine_type::{
    MAXIMUM_REPR_SIZE_IN_BYTES, MachineRepresentation, MachineType, element_size_in_bytes, is_any_tagged, is_integral,
    machine_repr_to_string,
};
use crate::src::compiler::common_operator::CommonOperatorBuilder;
use crate::src::compiler::graph_reducer::{AdvancedReducer, AdvancedReducerEditor, Reducer, Reduction};
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::machine_graph::MachineGraph;
use crate::src::compiler::machine_operator::MachineOperatorBuilder;
use crate::src::compiler::node::Node;
use crate::src::compiler::node_aux_data::NodeAuxData;
use crate::src::compiler::node_matchers::{ExternalReferenceMatcher, Int64Matcher, ValueMatcher};
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::operator::{Operator, OperatorProperty};
use crate::src::compiler::persistent_map::{PersistentMap, PersistentMapIterator};
use crate::src::compiler::simplified_operator::{ObjectAccess, object_access_of};
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::utils::utils::print_f;
use crate::src::zone::zone::{ConstructWithMutableState, ConstructWithZone, Zone};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CsaLoadElimination {
    pub base: AdvancedReducer,
    pub empty_state: CsaLoadEliminationAbstractState,
    pub node_states: NodeAuxData<*const CsaLoadEliminationAbstractState>,
    pub jsgraph: *mut JSGraph,
    pub zone: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CsaLoadEliminationFieldInfo {
    pub value: *mut Node,
    pub representation: MachineRepresentation,
}

impl CsaLoadEliminationFieldInfo {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { value: std::ptr::null_mut::<Node>(), representation: MachineRepresentation::None }
    }

    #[inline]
    pub unsafe fn with_value(value: *mut Node, representation: MachineRepresentation) -> Self {
        Self { value, representation }
    }

    #[inline]
    pub unsafe fn eq(self, other: Self) -> bool {
        self.value == other.value && self.representation == other.representation
    }

    #[inline]
    pub unsafe fn ne(self, other: Self) -> bool { !self.eq(other) }

    #[inline]
    pub unsafe fn is_empty(self) -> bool { self.value.is_null() }
}

/// Design doc: https://bit.ly/36MfD6Y
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CsaLoadEliminationHalfState {
    pub zone: *mut Zone,
    pub fresh_entries: PersistentMap<u32, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>,
    pub constant_entries: PersistentMap<u32, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>,
    pub arbitrary_entries: PersistentMap<u32, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>,
    pub fresh_unknown_entries: PersistentMap<*mut Node, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>,
    pub constant_unknown_entries: PersistentMap<*mut Node, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>,
    pub arbitrary_unknown_entries: PersistentMap<*mut Node, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>,
}

impl CsaLoadEliminationHalfState {
    #[inline]
    pub unsafe fn construct(this: *mut Self, zone: *mut Zone) {
        (*this).zone = zone;
        (*this).fresh_entries = PersistentMap::<u32, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>::new(
            zone,
            PersistentMap::<*mut Node, CsaLoadEliminationFieldInfo>::new(zone, CsaLoadEliminationFieldInfo::new()),
        );
        (*this).constant_entries = PersistentMap::<u32, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>::new(
            zone,
            PersistentMap::<*mut Node, CsaLoadEliminationFieldInfo>::new(zone, CsaLoadEliminationFieldInfo::new()),
        );
        (*this).arbitrary_entries = PersistentMap::<u32, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>::new(
            zone,
            PersistentMap::<*mut Node, CsaLoadEliminationFieldInfo>::new(zone, CsaLoadEliminationFieldInfo::new()),
        );
        (*this).fresh_unknown_entries =
            PersistentMap::<*mut Node, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>::new(
                zone,
                PersistentMap::<*mut Node, CsaLoadEliminationFieldInfo>::new(zone, CsaLoadEliminationFieldInfo::new()),
            );
        (*this).constant_unknown_entries =
            PersistentMap::<*mut Node, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>::new(
                zone,
                PersistentMap::<*mut Node, CsaLoadEliminationFieldInfo>::new(zone, CsaLoadEliminationFieldInfo::new()),
            );
        (*this).arbitrary_unknown_entries =
            PersistentMap::<*mut Node, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>::new(
                zone,
                PersistentMap::<*mut Node, CsaLoadEliminationFieldInfo>::new(zone, CsaLoadEliminationFieldInfo::new()),
            );
    }

    #[inline]
    pub unsafe fn equals(this: *const Self, that: *const Self) -> bool {
        PersistentMap::<u32, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>::eq(
            &raw const (*this).fresh_entries,
            &raw const (*that).fresh_entries,
        ) && PersistentMap::<u32, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>::eq(
            &raw const (*this).constant_entries,
            &raw const (*that).constant_entries,
        ) && PersistentMap::<u32, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>::eq(
            &raw const (*this).arbitrary_entries,
            &raw const (*that).arbitrary_entries,
        ) && PersistentMap::<*mut Node, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>::eq(
            &raw const (*this).fresh_unknown_entries,
            &raw const (*that).fresh_unknown_entries,
        ) && PersistentMap::<*mut Node, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>::eq(
            &raw const (*this).constant_unknown_entries,
            &raw const (*that).constant_unknown_entries,
        ) && PersistentMap::<*mut Node, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>::eq(
            &raw const (*this).arbitrary_unknown_entries,
            &raw const (*that).arbitrary_unknown_entries,
        )
    }

    /// Update {map} so that {map.Get(outer_key).Get(inner_key)} returns {info}.
    #[inline]
    pub unsafe fn update_u32(
        map: *mut PersistentMap<u32, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>,
        outer_key: u32,
        inner_key: *mut Node,
        info: CsaLoadEliminationFieldInfo,
    ) {
        let mut map_copy = *PersistentMap::<u32, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>::get_2(
            map,
            &raw const outer_key,
        );
        PersistentMap::<*mut Node, CsaLoadEliminationFieldInfo>::set(&raw mut map_copy, inner_key, info);
        PersistentMap::<u32, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>::set(map, outer_key, map_copy);
    }

    #[inline]
    pub unsafe fn update_node(
        map: *mut PersistentMap<*mut Node, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>,
        outer_key: *mut Node,
        inner_key: *mut Node,
        info: CsaLoadEliminationFieldInfo,
    ) {
        let mut map_copy = *PersistentMap::<*mut Node, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>::get(
            map,
            &raw const outer_key,
        );
        PersistentMap::<*mut Node, CsaLoadEliminationFieldInfo>::set(&raw mut map_copy, inner_key, info);
        PersistentMap::<*mut Node, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>::set(
            map, outer_key, map_copy,
        );
    }
}

/// An {AbstractState} consists of two {HalfState}s, representing the mutable
/// and immutable sets of known fields, respectively. These sets correspond to
/// LoadFromObject/StoreToObject and LoadImmutableFromObject/
/// initialize_immutable_in_object respectively. The two half-states should not
/// overlap.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CsaLoadEliminationAbstractState {
    pub _empty: [u8; 8],
    pub mutable_state: CsaLoadEliminationHalfState,
    pub immutable_state: CsaLoadEliminationHalfState,
}

impl CsaLoadEliminationAbstractState {
    #[inline]
    pub unsafe fn construct(this: *mut Self, zone: *mut Zone) {
        CsaLoadEliminationHalfState::construct(&raw mut (*this).mutable_state, zone);
        CsaLoadEliminationHalfState::construct(&raw mut (*this).immutable_state, zone);
    }

    #[inline]
    pub unsafe fn construct_with_mutable_state(
        this: *mut Self,
        mutable_state: CsaLoadEliminationHalfState,
        immutable_state: CsaLoadEliminationHalfState,
    ) {
        (*this).mutable_state = mutable_state;
        (*this).immutable_state = immutable_state;
    }

    #[inline]
    pub unsafe fn equals(this: *const Self, that: *const Self) -> bool {
        CsaLoadEliminationHalfState::equals(&raw const (*this).immutable_state, &raw const (*that).immutable_state)
            && CsaLoadEliminationHalfState::equals(&raw const (*this).mutable_state, &raw const (*that).mutable_state)
    }

    #[inline]
    pub unsafe fn intersect_with(this: *mut Self, that: *const Self) {
        CsaLoadEliminationHalfState::intersect_with(&raw mut (*this).mutable_state, &raw const (*that).mutable_state);
        CsaLoadEliminationHalfState::intersect_with(
            &raw mut (*this).immutable_state,
            &raw const (*that).immutable_state,
        );
    }
}

impl CsaLoadElimination {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        editor: *mut AdvancedReducerEditor,
        jsgraph: *mut JSGraph,
        zone: *mut Zone,
    ) {
        *(this as *mut AdvancedReducer) = AdvancedReducer::new(editor);
        (*this).base.base.vptr = rt::table!(CSA_LOAD_ELIMINATION_VTABLE);
        CsaLoadEliminationAbstractState::construct(&raw mut (*this).empty_state, zone);
        (*this).node_states = NodeAuxData::<*const CsaLoadEliminationAbstractState>::with_initial_size(
            TFGraph::node_count(MachineGraph::graph(jsgraph as *const MachineGraph)),
            zone,
        );
        (*this).jsgraph = jsgraph;
        (*this).zone = zone;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { AdvancedReducer::destroy(this as *mut AdvancedReducer); }

    #[inline]
    pub unsafe fn reducer_name(this: *const Self) -> *const i8 { c"CsaLoadElimination".as_ptr() }
}

impl CsaLoadEliminationFieldInfo {
    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        (*this).value = (*other).value;
        (*this).representation = (*other).representation;
        this
    }
}

impl CsaLoadElimination {
    #[inline]
    pub unsafe fn jsgraph(this: *const Self) -> *mut JSGraph { (*this).jsgraph }

    #[inline]
    pub unsafe fn zone(this: *const Self) -> *mut Zone { (*this).zone }

    #[inline]
    pub unsafe fn empty_state(this: *const Self) -> *const CsaLoadEliminationAbstractState {
        &raw const (*this).empty_state
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CsaLoadEliminationVtable {
    pub destroy: unsafe fn(*mut CsaLoadElimination),
    pub delete: unsafe fn(*mut CsaLoadElimination),
    pub reducer_name: unsafe fn(*const CsaLoadElimination) -> *const i8,
    pub finalize: unsafe fn(*mut CsaLoadElimination),
    pub reduce: unsafe fn(*mut CsaLoadElimination, *mut Node) -> Reduction,
}

impl rt::Destroy for CsaLoadElimination {
    #[inline(always)]
    unsafe fn destroy(this: *mut CsaLoadElimination) { CsaLoadElimination::destroy(this) }
}

pub static CSA_LOAD_ELIMINATION_VTABLE: rt::Const<(rt::VTable<CsaLoadEliminationVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CsaLoadEliminationVtable {
            destroy: CsaLoadElimination::destroy,
            delete: |p0| unsafe {
                CsaLoadElimination::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            reducer_name: CsaLoadElimination::reducer_name,
            finalize: |p0| unsafe { Reducer::finalize(p0 as *mut Reducer) },
            reduce: CsaLoadElimination::reduce,
        },
    },));

rt::forward!(CsaLoadEliminationHalfState as ConstructWithZone: construct(this: *mut Self, zone: *mut Zone) = Self::construct);
rt::forward!(CsaLoadEliminationAbstractState as ConstructWithMutableState<CsaLoadEliminationHalfState>: construct(this: *mut Self, mutable_state: CsaLoadEliminationHalfState, immutable_state: CsaLoadEliminationHalfState) = Self::construct_with_mutable_state);

impl CsaLoadElimination {
    pub unsafe fn reduce(this: *mut Self, node: *mut Node) -> Reduction {
        if V8_FLAGS.trace_turbo_load_elimination.to_bool() {
            if Operator::effect_input_count(Node::op(node)) > 0 {
                print_f(c" visit #%d:%s".as_ptr(), rt::va!(Node::id(node), Operator::mnemonic(Node::op(node))));
                if Operator::value_input_count(Node::op(node)) > 0 {
                    print_f(c"(".as_ptr(), rt::va!());
                    let mut i: i32 = 0;
                    while i < Operator::value_input_count(Node::op(node)) {
                        if i > 0 {
                            print_f(c", ".as_ptr(), rt::va!());
                        }
                        let value = NodeProperties::get_value_input(node, i);
                        print_f(c"#%d:%s".as_ptr(), rt::va!(Node::id(value), Operator::mnemonic(Node::op(value))));
                        i += 1;
                    }
                    print_f(c")".as_ptr(), rt::va!());
                }
                print_f(c"\n".as_ptr(), rt::va!());
                let mut i: i32 = 0;
                while i < Operator::effect_input_count(Node::op(node)) {
                    let effect = NodeProperties::get_effect_input(node, i);
                    let state = NodeAuxData::<*const CsaLoadEliminationAbstractState>::get(
                        &raw const (*this).node_states,
                        effect,
                    );
                    if !state.is_null() {
                        print_f(
                            c"  state[%i]: #%d:%s\n".as_ptr(),
                            rt::va!(i, Node::id(effect), Operator::mnemonic(Node::op(effect))),
                        );
                        CsaLoadEliminationHalfState::print(&raw const (*state).mutable_state);
                        CsaLoadEliminationHalfState::print(&raw const (*state).immutable_state);
                    } else {
                        print_f(
                            c"  no state[%i]: #%d:%s\n".as_ptr(),
                            rt::va!(i, Node::id(effect), Operator::mnemonic(Node::op(effect))),
                        );
                    }
                    i += 1;
                }
            }
        }
        match Node::opcode(node) {
            IrOpcodeValue::LoadFromObject | IrOpcodeValue::LoadImmutableFromObject => {
                Self::reduce_load_from_object(this, node, object_access_of(Node::op(node)))
            }
            IrOpcodeValue::StoreToObject | IrOpcodeValue::InitializeImmutableInObject => {
                Self::reduce_store_to_object(this, node, object_access_of(Node::op(node)))
            }
            IrOpcodeValue::DebugBreak | IrOpcodeValue::AbortCSADcheck => {
                // Avoid changing optimizations in the presence of debug instructions.
                Self::propagate_input_state(this, node)
            }
            IrOpcodeValue::Call => Self::reduce_call(this, node),
            IrOpcodeValue::EffectPhi => Self::reduce_effect_phi(this, node),
            IrOpcodeValue::Dead => Reducer::no_change(),
            IrOpcodeValue::Start => Self::reduce_start(this, node),
            _ => Self::reduce_other_node(this, node),
        }
    }
}

pub unsafe fn subsumes(from: MachineRepresentation, to: MachineRepresentation) -> bool {
    if from == to {
        return true;
    }
    if is_any_tagged(from) {
        return is_any_tagged(to);
    }
    if is_integral(from) {
        return is_integral(to) && element_size_in_bytes(from) >= element_size_in_bytes(to);
    }
    false
}

pub unsafe fn is_constant_object(object: *mut Node) -> bool {
    matches!(Node::opcode(object), IrOpcodeValue::Parameter)
        || matches!(Node::opcode(object), IrOpcodeValue::LoadImmutable)
        || NodeProperties::is_constant(object)
}

pub unsafe fn is_fresh_object(object: *mut Node) -> bool {
    matches!(Node::opcode(object), IrOpcodeValue::Allocate)
        || matches!(Node::opcode(object), IrOpcodeValue::AllocateRaw)
}

impl CsaLoadEliminationHalfState {
    pub unsafe fn intersect_with_persistent_map_u32(
        to: *mut PersistentMap<u32, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>,
        from: *const PersistentMap<u32, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>,
    ) {
        let empty_info = CsaLoadEliminationFieldInfo::new();
        let mut begin = PersistentMap::<u32, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>::begin::<
            PersistentMap<u32, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>,
        >(to);
        let end = PersistentMap::<u32, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>::end(to);
        while <PersistentMapIterator<u32, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>>::ne(
            &raw const begin,
            &raw const end,
        ) {
            let to_map = <PersistentMapIterator<u32, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>>::deref(
                &raw const begin,
            );
            let mut to_map_copy = to_map.second;
            let key = to_map.first;
            let current_map = *PersistentMap::<u32, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>::get_2(
                from,
                &raw const key,
            );
            let mut begin_2 =
                PersistentMap::<*mut Node, CsaLoadEliminationFieldInfo>::begin::<()>(&raw const to_map.second);
            let end_2 = PersistentMap::<*mut Node, CsaLoadEliminationFieldInfo>::end(&raw const to_map.second);
            while <PersistentMapIterator<*mut Node, CsaLoadEliminationFieldInfo>>::ne(
                &raw const begin_2,
                &raw const end_2,
            ) {
                let info = <PersistentMapIterator<*mut Node, CsaLoadEliminationFieldInfo>>::deref(&raw const begin_2);
                if (*PersistentMap::<*mut Node, CsaLoadEliminationFieldInfo>::get(
                    &raw const current_map,
                    &raw const info.first,
                ))
                .ne(info.second)
                {
                    PersistentMap::<*mut Node, CsaLoadEliminationFieldInfo>::set(
                        &raw mut to_map_copy,
                        info.first,
                        empty_info,
                    );
                }
                <PersistentMapIterator<*mut Node, CsaLoadEliminationFieldInfo>>::inc(&raw mut begin_2);
            }
            PersistentMap::<u32, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>::set(to, key, to_map_copy);
            <PersistentMapIterator<u32, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>>::inc::<
                PersistentMap<u32, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>,
            >(&raw mut begin);
        }
    }

    pub unsafe fn intersect_with_persistent_map_node(
        to: *mut PersistentMap<*mut Node, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>,
        from: *const PersistentMap<*mut Node, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>,
    ) {
        let empty_info = CsaLoadEliminationFieldInfo::new();
        let mut begin = PersistentMap::<*mut Node, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>::begin::<
            PersistentMap<*mut Node, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>,
        >(to);
        let end = PersistentMap::<*mut Node, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>::end(to);
        while <PersistentMapIterator<*mut Node, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>>::ne(
            &raw const begin,
            &raw const end,
        ) {
            let to_map =
                <PersistentMapIterator<*mut Node, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>>::deref(
                    &raw const begin,
                );
            let mut to_map_copy = to_map.second;
            let key = to_map.first;
            let current_map = *PersistentMap::<*mut Node, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>::get(
                from,
                &raw const key,
            );
            let mut begin_2 =
                PersistentMap::<*mut Node, CsaLoadEliminationFieldInfo>::begin::<()>(&raw const to_map.second);
            let end_2 = PersistentMap::<*mut Node, CsaLoadEliminationFieldInfo>::end(&raw const to_map.second);
            while <PersistentMapIterator<*mut Node, CsaLoadEliminationFieldInfo>>::ne(
                &raw const begin_2,
                &raw const end_2,
            ) {
                let info = <PersistentMapIterator<*mut Node, CsaLoadEliminationFieldInfo>>::deref(&raw const begin_2);
                if (*PersistentMap::<*mut Node, CsaLoadEliminationFieldInfo>::get(
                    &raw const current_map,
                    &raw const info.first,
                ))
                .ne(info.second)
                {
                    PersistentMap::<*mut Node, CsaLoadEliminationFieldInfo>::set(
                        &raw mut to_map_copy,
                        info.first,
                        empty_info,
                    );
                }
                <PersistentMapIterator<*mut Node, CsaLoadEliminationFieldInfo>>::inc(&raw mut begin_2);
            }
            PersistentMap::<*mut Node, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>::set(
                to,
                key,
                to_map_copy,
            );
            <PersistentMapIterator<*mut Node, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>>::inc::<
                PersistentMap<*mut Node, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>,
            >(&raw mut begin);
        }
    }

    pub unsafe fn intersect_with(this: *mut Self, that: *const Self) {
        Self::intersect_with_persistent_map_u32(&raw mut (*this).fresh_entries, &raw const (*that).fresh_entries);
        Self::intersect_with_persistent_map_u32(&raw mut (*this).constant_entries, &raw const (*that).constant_entries);
        Self::intersect_with_persistent_map_u32(
            &raw mut (*this).arbitrary_entries,
            &raw const (*that).arbitrary_entries,
        );
        Self::intersect_with_persistent_map_node(
            &raw mut (*this).fresh_unknown_entries,
            &raw const (*that).fresh_unknown_entries,
        );
        Self::intersect_with_persistent_map_node(
            &raw mut (*this).constant_unknown_entries,
            &raw const (*that).constant_unknown_entries,
        );
        Self::intersect_with_persistent_map_node(
            &raw mut (*this).arbitrary_unknown_entries,
            &raw const (*that).arbitrary_unknown_entries,
        );
    }

    pub unsafe fn kill_field(
        this: *const Self,
        object: *mut Node,
        offset: *mut Node,
        repr: MachineRepresentation,
    ) -> *const Self {
        let result = Zone::make_with_args::<Self>((*this).zone, this);
        let empty_unknown = PersistentMap::<*mut Node, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>::new(
            (*this).zone,
            PersistentMap::<*mut Node, CsaLoadEliminationFieldInfo>::new(
                (*this).zone,
                CsaLoadEliminationFieldInfo::new(),
            ),
        );
        let m = Int64Matcher::new(offset);
        if ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(&raw const m.base) {
            let num_offset =
                *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(&raw const m.base)
                    as u32;
            if is_fresh_object(object) {
                // May alias with:
                // - The same object/offset
                // - Arbitrary objects with the same offset
                // - The same object, unkwown offset
                // - Arbitrary objects with unkwown offset
                Self::kill_offset_in_fresh(result, object, num_offset, repr);
                Self::kill_offset(&raw mut (*result).arbitrary_entries, num_offset, repr, (*this).zone);
                PersistentMap::<*mut Node, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>::set(
                    &raw mut (*result).fresh_unknown_entries,
                    object,
                    PersistentMap::<*mut Node, CsaLoadEliminationFieldInfo>::new(
                        (*this).zone,
                        CsaLoadEliminationFieldInfo::new(),
                    ),
                );
                (*result).arbitrary_unknown_entries = empty_unknown;
            } else if is_constant_object(object) {
                // May alias with:
                // - Constant/arbitrary objects with the same offset
                // - Constant/arbitrary objects with unkwown offset
                Self::kill_offset(&raw mut (*result).constant_entries, num_offset, repr, (*this).zone);
                Self::kill_offset(&raw mut (*result).arbitrary_entries, num_offset, repr, (*this).zone);
                (*result).constant_unknown_entries = empty_unknown;
                (*result).arbitrary_unknown_entries = empty_unknown;
            } else {
                // May alias with:
                // - Any object with the same or unknown offset
                Self::kill_offset(&raw mut (*result).fresh_entries, num_offset, repr, (*this).zone);
                Self::kill_offset(&raw mut (*result).constant_entries, num_offset, repr, (*this).zone);
                Self::kill_offset(&raw mut (*result).arbitrary_entries, num_offset, repr, (*this).zone);
                (*result).fresh_unknown_entries = empty_unknown;
                (*result).constant_unknown_entries = empty_unknown;
                (*result).arbitrary_unknown_entries = empty_unknown;
            }
        } else {
            let empty_constant = PersistentMap::<u32, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>::new(
                (*this).zone,
                PersistentMap::<*mut Node, CsaLoadEliminationFieldInfo>::new(
                    (*this).zone,
                    CsaLoadEliminationFieldInfo::new(),
                ),
            );
            if is_fresh_object(object) {
                // May alias with:
                // - The same object with any known/unknown offset
                // - Arbitrary objects with any known/unknown offset
                let mut begin = PersistentMap::<u32, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>::begin::<
                    PersistentMap<u32, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>,
                >(&raw const (*result).fresh_entries);
                let end = PersistentMap::<u32, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>::end(
                    &raw const (*result).fresh_entries,
                );
                while <PersistentMapIterator<u32, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>>::ne(
                    &raw const begin,
                    &raw const end,
                ) {
                    let map =
                        <PersistentMapIterator<u32, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>>::deref(
                            &raw const begin,
                        );
                    // TODO(manoskouk): Consider adding a map from fresh objects to offsets
                    // to implement this efficiently.
                    let mut map_copy = map.second;
                    PersistentMap::<*mut Node, CsaLoadEliminationFieldInfo>::set(
                        &raw mut map_copy,
                        object,
                        CsaLoadEliminationFieldInfo::new(),
                    );
                    PersistentMap::<u32, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>::set(
                        &raw mut (*result).fresh_entries,
                        map.first,
                        map_copy,
                    );
                    <PersistentMapIterator<u32, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>>::inc::<
                        PersistentMap<u32, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>,
                    >(&raw mut begin);
                }
                PersistentMap::<*mut Node, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>::set(
                    &raw mut (*result).fresh_unknown_entries,
                    object,
                    PersistentMap::<*mut Node, CsaLoadEliminationFieldInfo>::new(
                        (*this).zone,
                        CsaLoadEliminationFieldInfo::new(),
                    ),
                );
                (*result).arbitrary_entries = empty_constant;
                (*result).arbitrary_unknown_entries = empty_unknown;
            } else if is_constant_object(object) {
                // May alias with:
                // - Constant/arbitrary objects with the any known/unknown offset
                (*result).constant_entries = empty_constant;
                (*result).constant_unknown_entries = empty_unknown;
                (*result).arbitrary_entries = empty_constant;
                (*result).arbitrary_unknown_entries = empty_unknown;
            } else {
                // May alias with anything. Clear the state.
                return Zone::make_zone::<Self>((*this).zone, (*this).zone);
            }
        }
        result
    }

    pub unsafe fn add_field(
        this: *const Self,
        object: *mut Node,
        offset: *mut Node,
        value: *mut Node,
        repr: MachineRepresentation,
    ) -> *const Self {
        let new_state = Zone::make_with_args::<Self>((*this).zone, this);
        let m = Int64Matcher::new(offset);
        if ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(&raw const m.base) {
            let offset_num =
                *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(&raw const m.base)
                    as u32;
            let infos: *mut PersistentMap<u32, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>> =
                if is_fresh_object(object) {
                    &raw mut (*new_state).fresh_entries
                } else if is_constant_object(object) {
                    &raw mut (*new_state).constant_entries
                } else {
                    &raw mut (*new_state).arbitrary_entries
                };
            Self::update_u32(infos, offset_num, object, CsaLoadEliminationFieldInfo::with_value(value, repr));
        } else {
            let infos: *mut PersistentMap<*mut Node, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>> =
                if is_fresh_object(object) {
                    &raw mut (*new_state).fresh_unknown_entries
                } else if is_constant_object(object) {
                    &raw mut (*new_state).constant_unknown_entries
                } else {
                    &raw mut (*new_state).arbitrary_unknown_entries
                };
            Self::update_node(infos, object, offset, CsaLoadEliminationFieldInfo::with_value(value, repr));
        }
        new_state
    }

    pub unsafe fn lookup(this: *const Self, object: *mut Node, offset: *mut Node) -> CsaLoadEliminationFieldInfo {
        let m = Int64Matcher::new(offset);
        if ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(&raw const m.base) {
            let num_offset =
                *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(&raw const m.base)
                    as u32;
            let infos: *const PersistentMap<u32, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>> =
                if is_fresh_object(object) {
                    &raw const (*this).fresh_entries
                } else if is_constant_object(object) {
                    &raw const (*this).constant_entries
                } else {
                    &raw const (*this).arbitrary_entries
                };
            *PersistentMap::<*mut Node, CsaLoadEliminationFieldInfo>::get(
                PersistentMap::<u32, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>::get_2(
                    infos,
                    &raw const num_offset,
                ),
                &raw const object,
            )
        } else {
            let infos: *const PersistentMap<*mut Node, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>> =
                if is_fresh_object(object) {
                    &raw const (*this).fresh_unknown_entries
                } else if is_constant_object(object) {
                    &raw const (*this).constant_unknown_entries
                } else {
                    &raw const (*this).arbitrary_unknown_entries
                };
            *PersistentMap::<*mut Node, CsaLoadEliminationFieldInfo>::get(
                PersistentMap::<*mut Node, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>::get(
                    infos,
                    &raw const object,
                ),
                &raw const offset,
            )
        }
    }

    /// Kill all elements in {infos} which may alias with offset.
    /// Kill all elements in {infos} that overlap with an element with {offset} and
    /// size {element_size_in_bytes(repr)}.
    pub unsafe fn kill_offset(
        infos: *mut PersistentMap<u32, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>,
        offset: u32,
        repr: MachineRepresentation,
        zone: *mut Zone,
    ) {
        // All elements in the range [{offset}, {offset + element_size_in_bytes(repr)})
        // are in the killed range. We do not need to traverse the inner maps, we can
        // just clear them.
        let mut i: i32 = 0;
        while i < element_size_in_bytes(repr) {
            PersistentMap::<u32, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>::set(
                infos,
                offset.wrapping_add(i as u32),
                PersistentMap::<*mut Node, CsaLoadEliminationFieldInfo>::new(zone, CsaLoadEliminationFieldInfo::new()),
            );
            i += 1;
        }
        // Now we have to remove all elements in earlier offsets that overlap with an
        // element in {offset}.
        // The earliest offset that may overlap with {offset} is
        // {MAXIMUM_REPR_SIZE_IN_BYTES - 1} before.
        let initial_offset: u32 = if offset >= (MAXIMUM_REPR_SIZE_IN_BYTES - 1) as u32 {
            offset - (MAXIMUM_REPR_SIZE_IN_BYTES - 1) as u32
        } else {
            0
        };
        // For all offsets from {initial_offset} to {offset}, we traverse the
        // respective inner map, and reset all elements that are large enough to
        // overlap with {offset}.
        let mut i = initial_offset;
        while i < offset {
            let mut map_copy = *PersistentMap::<u32, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>::get_2(
                infos,
                &raw const i,
            );
            let range =
                PersistentMap::<u32, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>::get_2(infos, &raw const i);
            let mut begin = PersistentMap::<*mut Node, CsaLoadEliminationFieldInfo>::begin::<()>(range);
            let end = PersistentMap::<*mut Node, CsaLoadEliminationFieldInfo>::end(range);
            while <PersistentMapIterator<*mut Node, CsaLoadEliminationFieldInfo>>::ne(&raw const begin, &raw const end)
            {
                let info = <PersistentMapIterator<*mut Node, CsaLoadEliminationFieldInfo>>::deref(&raw const begin);
                if !matches!(info.second.representation, MachineRepresentation::None)
                    && element_size_in_bytes(info.second.representation) > offset.wrapping_sub(i) as i32
                {
                    PersistentMap::<*mut Node, CsaLoadEliminationFieldInfo>::set(
                        &raw mut map_copy,
                        info.first,
                        CsaLoadEliminationFieldInfo::new(),
                    );
                }
                <PersistentMapIterator<*mut Node, CsaLoadEliminationFieldInfo>>::inc(&raw mut begin);
            }
            PersistentMap::<u32, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>::set(infos, i, map_copy);
            i = i.wrapping_add(1);
        }
    }

    pub unsafe fn kill_offset_in_fresh(this: *mut Self, object: *mut Node, offset: u32, repr: MachineRepresentation) {
        let mut i: i32 = 0;
        while i < element_size_in_bytes(repr) {
            Self::update_u32(
                &raw mut (*this).fresh_entries,
                offset.wrapping_add(i as u32),
                object,
                CsaLoadEliminationFieldInfo::new(),
            );
            i += 1;
        }
        let initial_offset: u32 = if offset >= (MAXIMUM_REPR_SIZE_IN_BYTES - 1) as u32 {
            offset - (MAXIMUM_REPR_SIZE_IN_BYTES - 1) as u32
        } else {
            0
        };
        let mut i = initial_offset;
        while i < offset {
            let info = PersistentMap::<*mut Node, CsaLoadEliminationFieldInfo>::get(
                PersistentMap::<u32, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>::get_2(
                    &raw const (*this).fresh_entries,
                    &raw const i,
                ),
                &raw const object,
            );
            if !matches!((*info).representation, MachineRepresentation::None)
                && element_size_in_bytes((*info).representation) > offset.wrapping_sub(i) as i32
            {
                Self::update_u32(&raw mut (*this).fresh_entries, i, object, CsaLoadEliminationFieldInfo::new());
            }
            i = i.wrapping_add(1);
        }
    }

    pub unsafe fn print_with_infos(
        infos: *const PersistentMap<u32, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>,
    ) {
        let mut begin = PersistentMap::<u32, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>::begin::<
            PersistentMap<u32, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>,
        >(infos);
        let end = PersistentMap::<u32, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>::end(infos);
        while <PersistentMapIterator<u32, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>>::ne(
            &raw const begin,
            &raw const end,
        ) {
            let outer_entry =
                <PersistentMapIterator<u32, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>>::deref(
                    &raw const begin,
                );
            let mut begin_2 =
                PersistentMap::<*mut Node, CsaLoadEliminationFieldInfo>::begin::<()>(&raw const outer_entry.second);
            let end_2 = PersistentMap::<*mut Node, CsaLoadEliminationFieldInfo>::end(&raw const outer_entry.second);
            while <PersistentMapIterator<*mut Node, CsaLoadEliminationFieldInfo>>::ne(
                &raw const begin_2,
                &raw const end_2,
            ) {
                let inner_entry =
                    <PersistentMapIterator<*mut Node, CsaLoadEliminationFieldInfo>>::deref(&raw const begin_2);
                let object = inner_entry.first;
                let offset = outer_entry.first;
                let info = inner_entry.second;
                print_f(
                    c"    #%d:%s+(%d) -> #%d:%s [repr=%s]\n".as_ptr(),
                    rt::va!(
                        Node::id(object),
                        Operator::mnemonic(Node::op(object)),
                        offset,
                        Node::id(info.value),
                        Operator::mnemonic(Node::op(info.value)),
                        machine_repr_to_string(info.representation)
                    ),
                );
                <PersistentMapIterator<*mut Node, CsaLoadEliminationFieldInfo>>::inc(&raw mut begin_2);
            }
            <PersistentMapIterator<u32, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>>::inc::<
                PersistentMap<u32, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>,
            >(&raw mut begin);
        }
    }

    pub unsafe fn print_with_infos_node(
        infos: *const PersistentMap<*mut Node, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>,
    ) {
        let mut begin = PersistentMap::<*mut Node, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>::begin::<
            PersistentMap<*mut Node, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>,
        >(infos);
        let end = PersistentMap::<*mut Node, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>::end(infos);
        while <PersistentMapIterator<*mut Node, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>>::ne(
            &raw const begin,
            &raw const end,
        ) {
            let outer_entry =
                <PersistentMapIterator<*mut Node, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>>::deref(
                    &raw const begin,
                );
            let mut begin_2 =
                PersistentMap::<*mut Node, CsaLoadEliminationFieldInfo>::begin::<()>(&raw const outer_entry.second);
            let end_2 = PersistentMap::<*mut Node, CsaLoadEliminationFieldInfo>::end(&raw const outer_entry.second);
            while <PersistentMapIterator<*mut Node, CsaLoadEliminationFieldInfo>>::ne(
                &raw const begin_2,
                &raw const end_2,
            ) {
                let inner_entry =
                    <PersistentMapIterator<*mut Node, CsaLoadEliminationFieldInfo>>::deref(&raw const begin_2);
                let object = outer_entry.first;
                let offset = inner_entry.first;
                let info = inner_entry.second;
                print_f(
                    c"    #%d:%s+#%d:%s -> #%d:%s [repr=%s]\n".as_ptr(),
                    rt::va!(
                        Node::id(object),
                        Operator::mnemonic(Node::op(object)),
                        Node::id(offset),
                        Operator::mnemonic(Node::op(offset)),
                        Node::id(info.value),
                        Operator::mnemonic(Node::op(info.value)),
                        machine_repr_to_string(info.representation)
                    ),
                );
                <PersistentMapIterator<*mut Node, CsaLoadEliminationFieldInfo>>::inc(&raw mut begin_2);
            }
            <PersistentMapIterator<*mut Node, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>>::inc::<
                PersistentMap<*mut Node, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>,
            >(&raw mut begin);
        }
    }

    pub unsafe fn print(this: *const Self) {
        Self::print_with_infos(&raw const (*this).fresh_entries);
        Self::print_with_infos(&raw const (*this).constant_entries);
        Self::print_with_infos(&raw const (*this).arbitrary_entries);
        Self::print_with_infos_node(&raw const (*this).fresh_unknown_entries);
        Self::print_with_infos_node(&raw const (*this).constant_unknown_entries);
        Self::print_with_infos_node(&raw const (*this).arbitrary_unknown_entries);
    }
}

impl CsaLoadElimination {
    /// We may encounter a mutable/immutable inconsistency if the same field offset
    /// is loaded/stored from the same object both as mutable and immutable. This can
    /// only happen in code where the object has been cast to two different
    /// incompatible types, i.e. in unreachable code. For safety, we introduce an
    /// Unreachable node before the load/store.
    pub unsafe fn assert_unreachable(this: *mut Self, node: *mut Node) -> Reduction {
        let effect = NodeProperties::get_effect_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        let unreachable = TFGraph::new_node_node_operator_node(
            Self::graph(this),
            CommonOperatorBuilder::unreachable(MachineGraph::common(Self::jsgraph(this) as *const MachineGraph)),
            effect,
            control,
        );
        AdvancedReducer::replace(unreachable)
    }

    pub unsafe fn reduce_load_from_object(this: *mut Self, node: *mut Node, access: *const ObjectAccess) -> Reduction {
        let object = NodeProperties::get_value_input(node, 0);
        let offset = NodeProperties::get_value_input(node, 1);
        let effect = NodeProperties::get_effect_input(node, 0);
        let state = NodeAuxData::<*const CsaLoadEliminationAbstractState>::get(&raw const (*this).node_states, effect);
        if state.is_null() {
            return Reducer::no_change();
        }
        let is_mutable = matches!(Node::opcode(node), IrOpcodeValue::LoadFromObject);
        // We can only find the field in the wrong half-state in unreachable code.
        if !CsaLoadEliminationHalfState::lookup(
            if is_mutable { &raw const (*state).immutable_state } else { &raw const (*state).mutable_state },
            object,
            offset,
        )
        .is_empty()
        {
            let control = NodeProperties::get_control_input(node, 0);
            let unreachable = TFGraph::new_node_node_operator_node(
                Self::graph(this),
                CommonOperatorBuilder::unreachable(MachineGraph::common(Self::jsgraph(this) as *const MachineGraph)),
                effect,
                control,
            );
            let rep = (*object_access_of(Node::op(node))).machine_type.representation();
            let dead_value = TFGraph::new_node_operator_node(
                Self::graph(this),
                CommonOperatorBuilder::dead_value(
                    MachineGraph::common(Self::jsgraph(this) as *const MachineGraph),
                    rep,
                    1,
                ),
                unreachable,
            );
            AdvancedReducer::replace_with_value(this as *mut AdvancedReducer, node, dead_value, unreachable, control);
            Node::kill(node);
            return AdvancedReducer::replace(dead_value);
        }
        let mut half_state: *const CsaLoadEliminationHalfState =
            if is_mutable { &raw const (*state).mutable_state } else { &raw const (*state).immutable_state };
        let representation = (*access).machine_type.representation();
        let lookup_result = CsaLoadEliminationHalfState::lookup(half_state, object, offset);
        if !lookup_result.is_empty() {
            // Make sure we don't reuse values that were recorded with a different
            // representation or resurrect dead {replacement} nodes.
            let from = lookup_result.representation;
            if subsumes(from, representation) && !Node::is_dead(lookup_result.value) {
                let replacement = Self::truncate_and_extend(this, lookup_result.value, from, (*access).machine_type);
                AdvancedReducer::replace_with_value(
                    this as *mut AdvancedReducer,
                    node,
                    replacement,
                    effect,
                    std::ptr::null_mut::<Node>(),
                );
                // This might have opened an opportunity for escape analysis to eliminate
                // the object altogether.
                AdvancedReducer::revisit(this as *mut AdvancedReducer, object);
                return AdvancedReducer::replace(replacement);
            }
        }
        half_state = CsaLoadEliminationHalfState::add_field(half_state, object, offset, node, representation);
        let new_state = if is_mutable {
            Zone::make_abstract_state::<CsaLoadEliminationHalfState, CsaLoadEliminationAbstractState>(
                Self::zone(this),
                *half_state,
                (*state).immutable_state,
            )
        } else {
            Zone::make_abstract_state::<CsaLoadEliminationHalfState, CsaLoadEliminationAbstractState>(
                Self::zone(this),
                (*state).mutable_state,
                *half_state,
            )
        } as *const CsaLoadEliminationAbstractState;
        Self::update_state(this, node, new_state)
    }

    pub unsafe fn reduce_store_to_object(this: *mut Self, node: *mut Node, access: *const ObjectAccess) -> Reduction {
        let object = NodeProperties::get_value_input(node, 0);
        let offset = NodeProperties::get_value_input(node, 1);
        let value = NodeProperties::get_value_input(node, 2);
        let effect = NodeProperties::get_effect_input(node, 0);
        let state = NodeAuxData::<*const CsaLoadEliminationAbstractState>::get(&raw const (*this).node_states, effect);
        if state.is_null() {
            return Reducer::no_change();
        }
        let repr = (*access).machine_type.representation();
        if matches!(Node::opcode(node), IrOpcodeValue::StoreToObject) {
            // We can only find the field in the wrong half-state in unreachable code.
            if !CsaLoadEliminationHalfState::lookup(&raw const (*state).immutable_state, object, offset).is_empty() {
                return Self::assert_unreachable(this, node);
            }
            let mut mutable_state =
                CsaLoadEliminationHalfState::kill_field(&raw const (*state).mutable_state, object, offset, repr);
            mutable_state = CsaLoadEliminationHalfState::add_field(mutable_state, object, offset, value, repr);
            let new_state = Zone::make_abstract_state::<CsaLoadEliminationHalfState, CsaLoadEliminationAbstractState>(
                Self::zone(this),
                *mutable_state,
                (*state).immutable_state,
            ) as *const CsaLoadEliminationAbstractState;
            Self::update_state(this, node, new_state)
        } else {
            // We can only find the field in the wrong half-state in unreachable code.
            if !CsaLoadEliminationHalfState::lookup(&raw const (*state).mutable_state, object, offset).is_empty() {
                return Self::assert_unreachable(this, node);
            }
            // We should not initialize the same immutable field twice.
            let immutable_state = CsaLoadEliminationHalfState::add_field(
                &raw const (*state).immutable_state,
                object,
                offset,
                value,
                repr,
            );
            let new_state = Zone::make_abstract_state::<CsaLoadEliminationHalfState, CsaLoadEliminationAbstractState>(
                Self::zone(this),
                (*state).mutable_state,
                *immutable_state,
            ) as *const CsaLoadEliminationAbstractState;
            Self::update_state(this, node, new_state)
        }
    }

    pub unsafe fn reduce_effect_phi(this: *mut Self, node: *mut Node) -> Reduction {
        let effect0 = NodeProperties::get_effect_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        let state0 =
            NodeAuxData::<*const CsaLoadEliminationAbstractState>::get(&raw const (*this).node_states, effect0);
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
            if NodeAuxData::<*const CsaLoadEliminationAbstractState>::get(&raw const (*this).node_states, effect)
                .is_null()
            {
                return Reducer::no_change();
            }
        }
        // Make a copy of the first input's state and intersect it with the state
        // from other inputs.
        // TODO(manoskouk): Consider computing phis for at least a subset of the
        // state.
        let state = Zone::make_with_args::<CsaLoadEliminationAbstractState>(Self::zone(this), state0);
        for i in 1..input_count {
            let input = NodeProperties::get_effect_input(node, i);
            CsaLoadEliminationAbstractState::intersect_with(
                state,
                NodeAuxData::<*const CsaLoadEliminationAbstractState>::get(&raw const (*this).node_states, input),
            );
        }
        Self::update_state(this, node, state)
    }

    pub unsafe fn reduce_start(this: *mut Self, node: *mut Node) -> Reduction {
        Self::update_state(this, node, Self::empty_state(this))
    }

    pub unsafe fn reduce_call(this: *mut Self, node: *mut Node) -> Reduction {
        let value = NodeProperties::get_value_input(node, 0);
        let m = ExternalReferenceMatcher::new(value);
        if ExternalReferenceMatcher::is(&raw const m, &ExternalReference::check_object_type()) {
            return Self::propagate_input_state(this, node);
        }
        Self::reduce_other_node(this, node)
    }

    pub unsafe fn reduce_other_node(this: *mut Self, node: *mut Node) -> Reduction {
        if Operator::effect_input_count(Node::op(node)) == 1 && Operator::effect_output_count(Node::op(node)) == 1 {
            let effect = NodeProperties::get_effect_input(node, 0);
            let state =
                NodeAuxData::<*const CsaLoadEliminationAbstractState>::get(&raw const (*this).node_states, effect);
            // If we do not know anything about the predecessor, do not propagate just
            // yet because we will have to recompute anyway once we compute the
            // predecessor.
            if state.is_null() {
                return Reducer::no_change();
            }
            // If this {node} has some uncontrolled side effects, set its state to
            // the immutable half-state of its input state, otherwise to its input
            // state.
            return Self::update_state(
                this,
                node,
                if Operator::has_property(Node::op(node), OperatorProperty::NoWrite) {
                    state
                } else {
                    Zone::make_abstract_state::<CsaLoadEliminationHalfState, CsaLoadEliminationAbstractState>(
                        Self::zone(this),
                        {
                            rt::local!(v = CsaLoadEliminationHalfState::construct(Self::zone(this)));
                            *v
                        },
                        (*state).immutable_state,
                    )
                },
            );
        }
        Reducer::no_change()
    }

    pub unsafe fn update_state(
        this: *mut Self,
        node: *mut Node,
        state: *const CsaLoadEliminationAbstractState,
    ) -> Reduction {
        let original = NodeAuxData::<*const CsaLoadEliminationAbstractState>::get(&raw const (*this).node_states, node);
        // Only signal that the {node} has Changed, if the information about {state}
        // has changed wrt. the {original}.
        if state != original {
            if original.is_null() || !CsaLoadEliminationAbstractState::equals(state, original) {
                NodeAuxData::<*const CsaLoadEliminationAbstractState>::set(
                    &raw mut (*this).node_states,
                    node,
                    &raw const state,
                );
                return Reducer::changed(node);
            }
        }
        Reducer::no_change()
    }

    pub unsafe fn propagate_input_state(this: *mut Self, node: *mut Node) -> Reduction {
        let effect = NodeProperties::get_effect_input(node, 0);
        let state = NodeAuxData::<*const CsaLoadEliminationAbstractState>::get(&raw const (*this).node_states, effect);
        if state.is_null() {
            return Reducer::no_change();
        }
        Self::update_state(this, node, state)
    }

    pub unsafe fn compute_loop_state(
        this: *const Self,
        node: *mut Node,
        mut state: *const CsaLoadEliminationAbstractState,
    ) -> *const CsaLoadEliminationAbstractState {
        rt::scoped!(queue<*mut Node, deque<*mut Node>>, queue = queue::<*mut Node, deque<*mut Node>>::new());
        rt::scoped!(UnorderedSetNodeAllocator, visited = UnorderedSetNodeAllocator::new());
        UnorderedSetNodeAllocator::insert_copy(&raw mut visited, &raw const node);
        let mut i: i32 = 1;
        while i < Node::input_count(node).wrapping_sub(1) {
            queue::<*mut Node, deque<*mut Node>>::push_move::<64>(&raw mut queue, &mut Node::input_at(node, i));
            i += 1;
        }
        while !queue::<*mut Node, deque<*mut Node>>::empty(&raw const queue) {
            let current = *queue::<*mut Node, deque<*mut Node>>::front::<64>(&raw mut queue);
            queue::<*mut Node, deque<*mut Node>>::pop_2::<64>(&raw mut queue);
            if UnorderedSetNodeAllocator::insert_copy(&raw mut visited, &raw const current).second {
                if matches!(Node::opcode(current), IrOpcodeValue::StoreToObject) {
                    let object = NodeProperties::get_value_input(current, 0);
                    let offset = NodeProperties::get_value_input(current, 1);
                    let repr = (*object_access_of(Node::op(current))).machine_type.representation();
                    let new_mutable_state = CsaLoadEliminationHalfState::kill_field(
                        &raw const (*state).mutable_state,
                        object,
                        offset,
                        repr,
                    );
                    state = Zone::make_abstract_state::<CsaLoadEliminationHalfState, CsaLoadEliminationAbstractState>(
                        Self::zone(this),
                        *new_mutable_state,
                        (*state).immutable_state,
                    );
                } else if !matches!(Node::opcode(current), IrOpcodeValue::InitializeImmutableInObject) {
                    if !Operator::has_property(Node::op(current), OperatorProperty::NoWrite) {
                        return Zone::make_abstract_state::<CsaLoadEliminationHalfState, CsaLoadEliminationAbstractState>(
                            Self::zone(this),
                            {
                                rt::local!(v = CsaLoadEliminationHalfState::construct(Self::zone(this)));
                                *v
                            },
                            (*state).immutable_state,
                        );
                    }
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

    pub unsafe fn truncate_and_extend(
        this: *mut Self,
        mut node: *mut Node,
        from: MachineRepresentation,
        to: MachineType,
    ) -> *mut Node {
        if to.eq(MachineType::Int8()) || to.eq(MachineType::Int16()) {
            // 1st case: We want to eliminate a signed 8/16-bit load using the value
            // from a previous subsuming load or store. Since that value might be
            // outside 8/16-bit range, we first truncate it accordingly. Then we
            // sign-extend the result to 32-bit.
            if matches!(from, MachineRepresentation::Word64) {
                node = TFGraph::new_node_operator_node(
                    Self::graph(this),
                    MachineOperatorBuilder::truncate_int64_to_int32(Self::machine(this)),
                    node,
                );
            }
            let shift: i32 = 32i32.wrapping_sub(8i32.wrapping_mul(element_size_in_bytes(to.representation())));
            TFGraph::new_node_node_operator_node(
                Self::graph(this),
                MachineOperatorBuilder::word32_sar(Self::machine(this)),
                TFGraph::new_node_node_operator_node(
                    Self::graph(this),
                    MachineOperatorBuilder::word32_shl(Self::machine(this)),
                    node,
                    MachineGraph::int32_constant(Self::jsgraph(this) as *mut MachineGraph, shift),
                ),
                MachineGraph::int32_constant(Self::jsgraph(this) as *mut MachineGraph, shift),
            )
        } else if to.eq(MachineType::Uint8()) || to.eq(MachineType::Uint16()) {
            // 2nd case: We want to eliminate an unsigned 8/16-bit load using the value
            // from a previous subsuming load or store. Since that value might be
            // outside 8/16-bit range, we first truncate it accordingly.
            if matches!(from, MachineRepresentation::Word64) {
                node = TFGraph::new_node_operator_node(
                    Self::graph(this),
                    MachineOperatorBuilder::truncate_int64_to_int32(Self::machine(this)),
                    node,
                );
            }
            let mask: i32 =
                1i32.wrapping_shl(8i32.wrapping_mul(element_size_in_bytes(to.representation())) as u32).wrapping_sub(1);
            TFGraph::new_node_node_operator_node(
                Self::graph(this),
                MachineOperatorBuilder::word32_and(Self::machine(this)),
                node,
                MachineGraph::int32_constant(Self::jsgraph(this) as *mut MachineGraph, mask),
            )
        } else if matches!(from, MachineRepresentation::Word64)
            && matches!(to.representation(), MachineRepresentation::Word32)
        {
            // 3rd case: Truncate 64-bits into 32-bits.
            TFGraph::new_node_operator_node(
                Self::graph(this),
                MachineOperatorBuilder::truncate_int64_to_int32(Self::machine(this)),
                node,
            )
        } else {
            // 4th case: No need for truncation.
            node
        }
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
