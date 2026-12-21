// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/csa-load-elimination.cc, src/compiler/csa-load-elimination.h

use std::ptr;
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
use crate::src::compiler::machine_operator::MachineOperatorBuilder;
use crate::src::compiler::node::Node;
use crate::src::compiler::node_aux_data::NodeAuxData;
use crate::src::compiler::node_matchers::{ExternalReferenceMatcher, Int64Matcher, ValueMatcher};
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::operator::OperatorProperty;
use crate::src::compiler::persistent_map::PersistentMap;
use crate::src::compiler::simplified_operator::{ObjectAccess, object_access_of};
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::utils::utils::printf;
use crate::src::zone::zone::Zone;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::codegen::machine_type::MachineSemantic};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CsaLoadElimination {
    pub base: AdvancedReducer,
    pub empty_state: CsaLoadEliminationAbstractState,
    pub node_states: NodeAuxData<Ptr<CsaLoadEliminationAbstractState>>,
    pub jsgraph: Ptr<JSGraph>,
    pub zone: Ptr<Zone>,
}

rt::derives!(CsaLoadElimination, base: AdvancedReducer);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CsaLoadEliminationFieldInfo {
    pub value: Ptr<Node>,
    pub representation: MachineRepresentation,
}

impl CsaLoadEliminationFieldInfo {
    #[inline]
    pub unsafe fn new() -> Self { Self { value: Ptr::null(), representation: MachineRepresentation::None } }

    #[inline]
    pub unsafe fn with_value(value: Ptr<Node>, representation: MachineRepresentation) -> Self {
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
    pub zone: Ptr<Zone>,
    pub fresh_entries: PersistentMap<u32, PersistentMap<Ptr<Node>, CsaLoadEliminationFieldInfo>>,
    pub constant_entries: PersistentMap<u32, PersistentMap<Ptr<Node>, CsaLoadEliminationFieldInfo>>,
    pub arbitrary_entries: PersistentMap<u32, PersistentMap<Ptr<Node>, CsaLoadEliminationFieldInfo>>,
    pub fresh_unknown_entries: PersistentMap<Ptr<Node>, PersistentMap<Ptr<Node>, CsaLoadEliminationFieldInfo>>,
    pub constant_unknown_entries: PersistentMap<Ptr<Node>, PersistentMap<Ptr<Node>, CsaLoadEliminationFieldInfo>>,
    pub arbitrary_unknown_entries: PersistentMap<Ptr<Node>, PersistentMap<Ptr<Node>, CsaLoadEliminationFieldInfo>>,
}

impl CsaLoadEliminationHalfState {
    #[inline]
    pub unsafe fn construct(&self, zone: Ptr<Zone>) {
        self.m().zone = zone;
        self.m().fresh_entries = PersistentMap::<u32, PersistentMap<Ptr<Node>, CsaLoadEliminationFieldInfo>>::new(
            zone,
            PersistentMap::<Ptr<Node>, CsaLoadEliminationFieldInfo>::new(zone, CsaLoadEliminationFieldInfo::new()),
        );
        self.m().constant_entries = PersistentMap::<u32, PersistentMap<Ptr<Node>, CsaLoadEliminationFieldInfo>>::new(
            zone,
            PersistentMap::<Ptr<Node>, CsaLoadEliminationFieldInfo>::new(zone, CsaLoadEliminationFieldInfo::new()),
        );
        self.m().arbitrary_entries = PersistentMap::<u32, PersistentMap<Ptr<Node>, CsaLoadEliminationFieldInfo>>::new(
            zone,
            PersistentMap::<Ptr<Node>, CsaLoadEliminationFieldInfo>::new(zone, CsaLoadEliminationFieldInfo::new()),
        );
        self.m().fresh_unknown_entries =
            PersistentMap::<Ptr<Node>, PersistentMap<Ptr<Node>, CsaLoadEliminationFieldInfo>>::new(
                zone,
                PersistentMap::<Ptr<Node>, CsaLoadEliminationFieldInfo>::new(zone, CsaLoadEliminationFieldInfo::new()),
            );
        self.m().constant_unknown_entries =
            PersistentMap::<Ptr<Node>, PersistentMap<Ptr<Node>, CsaLoadEliminationFieldInfo>>::new(
                zone,
                PersistentMap::<Ptr<Node>, CsaLoadEliminationFieldInfo>::new(zone, CsaLoadEliminationFieldInfo::new()),
            );
        self.m().arbitrary_unknown_entries =
            PersistentMap::<Ptr<Node>, PersistentMap<Ptr<Node>, CsaLoadEliminationFieldInfo>>::new(
                zone,
                PersistentMap::<Ptr<Node>, CsaLoadEliminationFieldInfo>::new(zone, CsaLoadEliminationFieldInfo::new()),
            );
    }

    #[inline]
    pub unsafe fn equals(&self, that: Ptr<Self>) -> bool {
        self.fresh_entries.eq(that.fresh_entries.p())
            && self.constant_entries.eq(that.constant_entries.p())
            && self.arbitrary_entries.eq(that.arbitrary_entries.p())
            && self.fresh_unknown_entries.eq(that.fresh_unknown_entries.p())
            && self.constant_unknown_entries.eq(that.constant_unknown_entries.p())
            && self.arbitrary_unknown_entries.eq(that.arbitrary_unknown_entries.p())
    }

    /// Update {map} so that {map.Get(outer_key).Get(inner_key)} returns {info}.
    #[inline]
    pub unsafe fn update_u32(
        map: Ptr<PersistentMap<u32, PersistentMap<Ptr<Node>, CsaLoadEliminationFieldInfo>>>,
        outer_key: u32,
        inner_key: Ptr<Node>,
        info: CsaLoadEliminationFieldInfo,
    ) {
        let map_copy = *map.get_2(outer_key.p());
        map_copy.set_2(inner_key, info);
        map.set(outer_key, map_copy);
    }

    #[inline]
    pub unsafe fn update_node(
        map: Ptr<PersistentMap<Ptr<Node>, PersistentMap<Ptr<Node>, CsaLoadEliminationFieldInfo>>>,
        outer_key: Ptr<Node>,
        inner_key: Ptr<Node>,
        info: CsaLoadEliminationFieldInfo,
    ) {
        let map_copy = *map.get(outer_key.p());
        map_copy.set_2(inner_key, info);
        map.set(outer_key, map_copy);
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
    pub unsafe fn construct(&self, zone: Ptr<Zone>) {
        self.mutable_state.construct(zone);
        self.immutable_state.construct(zone);
    }

    #[inline]
    pub unsafe fn construct_with_mutable_state(
        &self,
        mutable_state: CsaLoadEliminationHalfState,
        immutable_state: CsaLoadEliminationHalfState,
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

impl CsaLoadElimination {
    #[inline]
    pub unsafe fn construct(&self, editor: Ptr<AdvancedReducerEditor>, jsgraph: Ptr<JSGraph>, zone: Ptr<Zone>) {
        *self.p().cast::<AdvancedReducer>().m() = AdvancedReducer::new(editor);
        self.m().vptr = Ptr::new(rt::table!(CSA_LOAD_ELIMINATION_VTABLE));
        self.empty_state.construct(zone);
        self.m().node_states =
            NodeAuxData::<Ptr<CsaLoadEliminationAbstractState>>::with_initial_size(jsgraph.graph().node_count(), zone);
        self.m().jsgraph = jsgraph;
        self.m().zone = zone;
    }

    #[inline]
    pub unsafe fn destroy(&self) { AdvancedReducer::destroy(self); }

    #[inline]
    pub unsafe fn reducer_name(&self) -> Ptr<i8> { c"CsaLoadElimination".p() }
}

impl CsaLoadEliminationFieldInfo {
    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.m().value = other.value;
        self.m().representation = other.representation;
        self.p()
    }
}

impl CsaLoadElimination {
    #[inline]
    pub unsafe fn jsgraph(&self) -> Ptr<JSGraph> { self.jsgraph }

    #[inline]
    pub unsafe fn zone(&self) -> Ptr<Zone> { self.zone }

    #[inline]
    pub unsafe fn empty_state(&self) -> Ptr<CsaLoadEliminationAbstractState> { self.empty_state.p() }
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
    unsafe fn destroy(this: *mut CsaLoadElimination) { CsaLoadElimination::destroy(&*this) }
}

pub static CSA_LOAD_ELIMINATION_VTABLE: rt::Const<(rt::VTable<CsaLoadEliminationVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: CsaLoadEliminationVtable {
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

impl CsaLoadElimination {
    pub unsafe fn reduce(&self, node: Ptr<Node>) -> Reduction {
        if V8_FLAGS.trace_turbo_load_elimination.to_value() {
            if node.op().effect_input_count() > 0 {
                printf(c" visit #%d:%s".p(), rt::va!(node.id(), node.op().mnemonic()));
                if node.op().value_input_count() > 0 {
                    printf(c"(".p(), rt::va!());
                    let mut i: i32 = 0;
                    while i < node.op().value_input_count() {
                        if i > 0 {
                            printf(c", ".p(), rt::va!());
                        }
                        let value = NodeProperties::get_value_input(node, i);
                        printf(c"#%d:%s".p(), rt::va!(value.id(), value.op().mnemonic()));
                        i += 1;
                    }
                    printf(c")".p(), rt::va!());
                }
                printf(c"\n".p(), rt::va!());
                let mut i: i32 = 0;
                while i < node.op().effect_input_count() {
                    let effect = NodeProperties::get_effect_input(node, i);
                    let state = self.node_states.get(effect);
                    if !state.is_null() {
                        printf(c"  state[%i]: #%d:%s\n".p(), rt::va!(i, effect.id(), effect.op().mnemonic()));
                        state.mutable_state.print();
                        state.immutable_state.print();
                    } else {
                        printf(c"  no state[%i]: #%d:%s\n".p(), rt::va!(i, effect.id(), effect.op().mnemonic()));
                    }
                    i += 1;
                }
            }
        }
        match node.opcode() {
            IrOpcodeValue::LoadFromObject | IrOpcodeValue::LoadImmutableFromObject => {
                self.reduce_load_from_object(node, object_access_of(node.op()))
            }
            IrOpcodeValue::StoreToObject | IrOpcodeValue::InitializeImmutableInObject => {
                self.reduce_store_to_object(node, object_access_of(node.op()))
            }
            IrOpcodeValue::DebugBreak | IrOpcodeValue::AbortCSADcheck => {
                // Avoid changing optimizations in the presence of debug instructions.
                self.propagate_input_state(node)
            }
            IrOpcodeValue::Call => self.reduce_call(node),
            IrOpcodeValue::EffectPhi => self.reduce_effect_phi(node),
            IrOpcodeValue::Dead => Reducer::no_change(),
            IrOpcodeValue::Start => self.reduce_start(node),
            _ => self.reduce_other_node(node),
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

pub unsafe fn is_constant_object(object: Ptr<Node>) -> bool {
    matches!(object.opcode(), IrOpcodeValue::Parameter)
        || matches!(object.opcode(), IrOpcodeValue::LoadImmutable)
        || NodeProperties::is_constant(object)
}

pub unsafe fn is_fresh_object(object: Ptr<Node>) -> bool {
    matches!(object.opcode(), IrOpcodeValue::Allocate) || matches!(object.opcode(), IrOpcodeValue::AllocateRaw)
}

impl CsaLoadEliminationHalfState {
    pub unsafe fn intersect_with_persistent_map_u32(
        to: Ptr<PersistentMap<u32, PersistentMap<Ptr<Node>, CsaLoadEliminationFieldInfo>>>,
        from: Ptr<PersistentMap<u32, PersistentMap<Ptr<Node>, CsaLoadEliminationFieldInfo>>>,
    ) {
        let empty_info = CsaLoadEliminationFieldInfo::new();
        let begin = to.begin::<PersistentMap<u32, PersistentMap<Ptr<Node>, CsaLoadEliminationFieldInfo>>>();
        let end = to.end();
        while begin.ne(end.p()) {
            let to_map = begin.deref_2();
            let to_map_copy = to_map.second;
            let key = to_map.first;
            let current_map = *from.get_2(key.p());
            let begin_2 = to_map.second.begin::<()>();
            let end_2 = to_map.second.end();
            while begin_2.ne(end_2.p()) {
                let info = begin_2.deref_2();
                if (*current_map.get(info.first.p())).ne(info.second) {
                    to_map_copy.set_2(info.first, empty_info);
                }
                begin_2.inc();
            }
            to.set(key, to_map_copy);
            begin.inc::<PersistentMap<u32, PersistentMap<Ptr<Node>, CsaLoadEliminationFieldInfo>>>();
        }
    }

    pub unsafe fn intersect_with_persistent_map_node(
        to: Ptr<PersistentMap<Ptr<Node>, PersistentMap<Ptr<Node>, CsaLoadEliminationFieldInfo>>>,
        from: Ptr<PersistentMap<Ptr<Node>, PersistentMap<Ptr<Node>, CsaLoadEliminationFieldInfo>>>,
    ) {
        let empty_info = CsaLoadEliminationFieldInfo::new();
        let begin = to.begin::<PersistentMap<Ptr<Node>, PersistentMap<Ptr<Node>, CsaLoadEliminationFieldInfo>>>();
        let end = to.end();
        while begin.ne(end.p()) {
            let to_map = begin.deref_2();
            let to_map_copy = to_map.second;
            let key = to_map.first;
            let current_map = *from.get(key.p());
            let begin_2 = to_map.second.begin::<()>();
            let end_2 = to_map.second.end();
            while begin_2.ne(end_2.p()) {
                let info = begin_2.deref_2();
                if (*current_map.get(info.first.p())).ne(info.second) {
                    to_map_copy.set_2(info.first, empty_info);
                }
                begin_2.inc();
            }
            to.set(key, to_map_copy);
            begin.inc::<PersistentMap<Ptr<Node>, PersistentMap<Ptr<Node>, CsaLoadEliminationFieldInfo>>>();
        }
    }

    pub unsafe fn intersect_with(&self, that: Ptr<Self>) {
        Self::intersect_with_persistent_map_u32(self.fresh_entries.p(), that.fresh_entries.p());
        Self::intersect_with_persistent_map_u32(self.constant_entries.p(), that.constant_entries.p());
        Self::intersect_with_persistent_map_u32(self.arbitrary_entries.p(), that.arbitrary_entries.p());
        Self::intersect_with_persistent_map_node(self.fresh_unknown_entries.p(), that.fresh_unknown_entries.p());
        Self::intersect_with_persistent_map_node(self.constant_unknown_entries.p(), that.constant_unknown_entries.p());
        Self::intersect_with_persistent_map_node(
            self.arbitrary_unknown_entries.p(),
            that.arbitrary_unknown_entries.p(),
        );
    }

    pub unsafe fn kill_field(&self, object: Ptr<Node>, offset: Ptr<Node>, repr: MachineRepresentation) -> Ptr<Self> {
        let result = self.zone.make_with_args(self.p());
        let empty_unknown = PersistentMap::<Ptr<Node>, PersistentMap<Ptr<Node>, CsaLoadEliminationFieldInfo>>::new(
            self.zone,
            PersistentMap::<Ptr<Node>, CsaLoadEliminationFieldInfo>::new(self.zone, CsaLoadEliminationFieldInfo::new()),
        );
        let m = Int64Matcher::new(offset);
        if ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(&m) {
            let num_offset = *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(&m) as u32;
            if is_fresh_object(object) {
                // May alias with:
                // - The same object/offset
                // - Arbitrary objects with the same offset
                // - The same object, unkwown offset
                // - Arbitrary objects with unkwown offset
                result.kill_offset_in_fresh(object, num_offset, repr);
                Self::kill_offset(result.arbitrary_entries.p(), num_offset, repr, self.zone);
                result.fresh_unknown_entries.set(
                    object,
                    PersistentMap::<Ptr<Node>, CsaLoadEliminationFieldInfo>::new(
                        self.zone,
                        CsaLoadEliminationFieldInfo::new(),
                    ),
                );
                result.m().arbitrary_unknown_entries = empty_unknown;
            } else if is_constant_object(object) {
                // May alias with:
                // - Constant/arbitrary objects with the same offset
                // - Constant/arbitrary objects with unkwown offset
                Self::kill_offset(result.constant_entries.p(), num_offset, repr, self.zone);
                Self::kill_offset(result.arbitrary_entries.p(), num_offset, repr, self.zone);
                result.m().constant_unknown_entries = empty_unknown;
                result.m().arbitrary_unknown_entries = empty_unknown;
            } else {
                // May alias with:
                // - Any object with the same or unknown offset
                Self::kill_offset(result.fresh_entries.p(), num_offset, repr, self.zone);
                Self::kill_offset(result.constant_entries.p(), num_offset, repr, self.zone);
                Self::kill_offset(result.arbitrary_entries.p(), num_offset, repr, self.zone);
                result.m().fresh_unknown_entries = empty_unknown;
                result.m().constant_unknown_entries = empty_unknown;
                result.m().arbitrary_unknown_entries = empty_unknown;
            }
        } else {
            let empty_constant = PersistentMap::<u32, PersistentMap<Ptr<Node>, CsaLoadEliminationFieldInfo>>::new(
                self.zone,
                PersistentMap::<Ptr<Node>, CsaLoadEliminationFieldInfo>::new(
                    self.zone,
                    CsaLoadEliminationFieldInfo::new(),
                ),
            );
            if is_fresh_object(object) {
                // May alias with:
                // - The same object with any known/unknown offset
                // - Arbitrary objects with any known/unknown offset
                let begin = result
                    .fresh_entries
                    .begin::<PersistentMap<u32, PersistentMap<Ptr<Node>, CsaLoadEliminationFieldInfo>>>();
                let end = result.fresh_entries.end();
                while begin.ne(end.p()) {
                    let map = begin.deref_2();
                    // TODO(manoskouk): Consider adding a map from fresh objects to offsets
                    // to implement this efficiently.
                    let map_copy = map.second;
                    map_copy.set_2(object, CsaLoadEliminationFieldInfo::new());
                    result.fresh_entries.set(map.first, map_copy);
                    begin.inc::<PersistentMap<u32, PersistentMap<Ptr<Node>, CsaLoadEliminationFieldInfo>>>();
                }
                result.fresh_unknown_entries.set(
                    object,
                    PersistentMap::<Ptr<Node>, CsaLoadEliminationFieldInfo>::new(
                        self.zone,
                        CsaLoadEliminationFieldInfo::new(),
                    ),
                );
                result.m().arbitrary_entries = empty_constant;
                result.m().arbitrary_unknown_entries = empty_unknown;
            } else if is_constant_object(object) {
                // May alias with:
                // - Constant/arbitrary objects with the any known/unknown offset
                result.m().constant_entries = empty_constant;
                result.m().constant_unknown_entries = empty_unknown;
                result.m().arbitrary_entries = empty_constant;
                result.m().arbitrary_unknown_entries = empty_unknown;
            } else {
                // May alias with anything. Clear the state.
                return self.zone.make_half_state(self.zone);
            }
        }
        result
    }

    pub unsafe fn add_field(
        &self,
        object: Ptr<Node>,
        offset: Ptr<Node>,
        value: Ptr<Node>,
        repr: MachineRepresentation,
    ) -> Ptr<Self> {
        let new_state = self.zone.make_with_args(self.p());
        let m = Int64Matcher::new(offset);
        if ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(&m) {
            let offset_num = *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(&m) as u32;
            let infos: Ptr<PersistentMap<u32, PersistentMap<Ptr<Node>, CsaLoadEliminationFieldInfo>>> =
                if is_fresh_object(object) {
                    new_state.fresh_entries.p()
                } else if is_constant_object(object) {
                    new_state.constant_entries.p()
                } else {
                    new_state.arbitrary_entries.p()
                };
            Self::update_u32(infos, offset_num, object, CsaLoadEliminationFieldInfo::with_value(value, repr));
        } else {
            let infos: Ptr<PersistentMap<Ptr<Node>, PersistentMap<Ptr<Node>, CsaLoadEliminationFieldInfo>>> =
                if is_fresh_object(object) {
                    new_state.fresh_unknown_entries.p()
                } else if is_constant_object(object) {
                    new_state.constant_unknown_entries.p()
                } else {
                    new_state.arbitrary_unknown_entries.p()
                };
            Self::update_node(infos, object, offset, CsaLoadEliminationFieldInfo::with_value(value, repr));
        }
        new_state
    }

    pub unsafe fn lookup(&self, object: Ptr<Node>, offset: Ptr<Node>) -> CsaLoadEliminationFieldInfo {
        let m = Int64Matcher::new(offset);
        if ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::has_resolved_value(&m) {
            let num_offset = *ValueMatcher::<isize, { IrOpcodeValue::Int64Constant as u32 }>::resolved_value(&m) as u32;
            let infos: Ptr<PersistentMap<u32, PersistentMap<Ptr<Node>, CsaLoadEliminationFieldInfo>>> =
                if is_fresh_object(object) {
                    self.fresh_entries.p()
                } else if is_constant_object(object) {
                    self.constant_entries.p()
                } else {
                    self.arbitrary_entries.p()
                };
            *infos.get_2(num_offset.p()).get(object.p())
        } else {
            let infos: Ptr<PersistentMap<Ptr<Node>, PersistentMap<Ptr<Node>, CsaLoadEliminationFieldInfo>>> =
                if is_fresh_object(object) {
                    self.fresh_unknown_entries.p()
                } else if is_constant_object(object) {
                    self.constant_unknown_entries.p()
                } else {
                    self.arbitrary_unknown_entries.p()
                };
            *infos.get(object.p()).get(offset.p())
        }
    }

    /// Kill all elements in {infos} which may alias with offset.
    /// Kill all elements in {infos} that overlap with an element with {offset} and
    /// size {element_size_in_bytes(repr)}.
    pub unsafe fn kill_offset(
        infos: Ptr<PersistentMap<u32, PersistentMap<Ptr<Node>, CsaLoadEliminationFieldInfo>>>,
        offset: u32,
        repr: MachineRepresentation,
        zone: Ptr<Zone>,
    ) {
        // All elements in the range [{offset}, {offset + element_size_in_bytes(repr)})
        // are in the killed range. We do not need to traverse the inner maps, we can
        // just clear them.
        let mut i: i32 = 0;
        while i < element_size_in_bytes(repr) {
            infos.set(
                offset.wrapping_add(i as u32),
                PersistentMap::<Ptr<Node>, CsaLoadEliminationFieldInfo>::new(zone, CsaLoadEliminationFieldInfo::new()),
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
            let map_copy = *infos.get_2(i.p());
            let range = infos.get_2(i.p());
            let begin = range.begin::<()>();
            let end = range.end();
            while begin.ne(end.p()) {
                let info = begin.deref_2();
                if !matches!(info.second.representation, MachineRepresentation::None)
                    && element_size_in_bytes(info.second.representation) > offset.wrapping_sub(i) as i32
                {
                    map_copy.set_2(info.first, CsaLoadEliminationFieldInfo::new());
                }
                begin.inc();
            }
            infos.set(i, map_copy);
            i = i.wrapping_add(1);
        }
    }

    pub unsafe fn kill_offset_in_fresh(&self, object: Ptr<Node>, offset: u32, repr: MachineRepresentation) {
        let mut i: i32 = 0;
        while i < element_size_in_bytes(repr) {
            Self::update_u32(
                self.fresh_entries.p(),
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
            let info = self.fresh_entries.get_2(i.p()).get(object.p());
            if !matches!(info.representation, MachineRepresentation::None)
                && element_size_in_bytes(info.representation) > offset.wrapping_sub(i) as i32
            {
                Self::update_u32(self.fresh_entries.p(), i, object, CsaLoadEliminationFieldInfo::new());
            }
            i = i.wrapping_add(1);
        }
    }

    pub unsafe fn print_with_infos(
        infos: Ptr<PersistentMap<u32, PersistentMap<Ptr<Node>, CsaLoadEliminationFieldInfo>>>,
    ) {
        let begin = infos.begin::<PersistentMap<u32, PersistentMap<Ptr<Node>, CsaLoadEliminationFieldInfo>>>();
        let end = infos.end();
        while begin.ne(end.p()) {
            let outer_entry = begin.deref_2();
            let begin_2 = outer_entry.second.begin::<()>();
            let end_2 = outer_entry.second.end();
            while begin_2.ne(end_2.p()) {
                let inner_entry = begin_2.deref_2();
                let object = inner_entry.first;
                let offset = outer_entry.first;
                let info = inner_entry.second;
                printf(
                    c"    #%d:%s+(%d) -> #%d:%s [repr=%s]\n".p(),
                    rt::va!(
                        object.id(),
                        object.op().mnemonic(),
                        offset,
                        info.value.id(),
                        info.value.op().mnemonic(),
                        machine_repr_to_string(info.representation)
                    ),
                );
                begin_2.inc();
            }
            begin.inc::<PersistentMap<u32, PersistentMap<Ptr<Node>, CsaLoadEliminationFieldInfo>>>();
        }
    }

    pub unsafe fn print_with_infos_node(
        infos: Ptr<PersistentMap<Ptr<Node>, PersistentMap<Ptr<Node>, CsaLoadEliminationFieldInfo>>>,
    ) {
        let begin = infos.begin::<PersistentMap<Ptr<Node>, PersistentMap<Ptr<Node>, CsaLoadEliminationFieldInfo>>>();
        let end = infos.end();
        while begin.ne(end.p()) {
            let outer_entry = begin.deref_2();
            let begin_2 = outer_entry.second.begin::<()>();
            let end_2 = outer_entry.second.end();
            while begin_2.ne(end_2.p()) {
                let inner_entry = begin_2.deref_2();
                let object = outer_entry.first;
                let offset = inner_entry.first;
                let info = inner_entry.second;
                printf(
                    c"    #%d:%s+#%d:%s -> #%d:%s [repr=%s]\n".p(),
                    rt::va!(
                        object.id(),
                        object.op().mnemonic(),
                        offset.id(),
                        offset.op().mnemonic(),
                        info.value.id(),
                        info.value.op().mnemonic(),
                        machine_repr_to_string(info.representation)
                    ),
                );
                begin_2.inc();
            }
            begin.inc::<PersistentMap<Ptr<Node>, PersistentMap<Ptr<Node>, CsaLoadEliminationFieldInfo>>>();
        }
    }

    pub unsafe fn print(&self) {
        Self::print_with_infos(self.fresh_entries.p());
        Self::print_with_infos(self.constant_entries.p());
        Self::print_with_infos(self.arbitrary_entries.p());
        Self::print_with_infos_node(self.fresh_unknown_entries.p());
        Self::print_with_infos_node(self.constant_unknown_entries.p());
        Self::print_with_infos_node(self.arbitrary_unknown_entries.p());
    }
}

impl CsaLoadElimination {
    /// We may encounter a mutable/immutable inconsistency if the same field offset
    /// is loaded/stored from the same object both as mutable and immutable. This can
    /// only happen in code where the object has been cast to two different
    /// incompatible types, i.e. in unreachable code. For safety, we introduce an
    /// Unreachable node before the load/store.
    pub unsafe fn assert_unreachable(&self, node: Ptr<Node>) -> Reduction {
        let effect = NodeProperties::get_effect_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        let unreachable = self.graph().new_node_with_2_nodes(self.jsgraph().common().unreachable(), effect, control);
        AdvancedReducer::replace(unreachable)
    }

    pub unsafe fn reduce_load_from_object(&self, node: Ptr<Node>, access: Ptr<ObjectAccess>) -> Reduction {
        rt::dcheck!(
            matches!(node.opcode(), IrOpcodeValue::LoadFromObject)
                || matches!(node.opcode(), IrOpcodeValue::LoadImmutableFromObject)
        );
        let object = NodeProperties::get_value_input(node, 0);
        let offset = NodeProperties::get_value_input(node, 1);
        let effect = NodeProperties::get_effect_input(node, 0);
        let state = self.node_states.get(effect);
        if state.is_null() {
            return Reducer::no_change();
        }
        let is_mutable = matches!(node.opcode(), IrOpcodeValue::LoadFromObject);
        // We can only find the field in the wrong half-state in unreachable code.
        if !(if is_mutable { state.immutable_state.p() } else { state.mutable_state.p() })
            .lookup(object, offset)
            .is_empty()
        {
            let control = NodeProperties::get_control_input(node, 0);
            let unreachable =
                self.graph().new_node_with_2_nodes(self.jsgraph().common().unreachable(), effect, control);
            let rep = object_access_of(node.op()).machine_type.representation();
            let dead_value = self.graph().new_node_with_node(self.jsgraph().common().dead_value(rep, 1), unreachable);
            self.replace_with_value(node, dead_value, unreachable, control);
            node.kill();
            return AdvancedReducer::replace(dead_value);
        }
        let mut half_state: Ptr<CsaLoadEliminationHalfState> =
            if is_mutable { state.mutable_state.p() } else { state.immutable_state.p() };
        let representation = access.machine_type.representation();
        let lookup_result = half_state.lookup(object, offset);
        if !lookup_result.is_empty() {
            // Make sure we don't reuse values that were recorded with a different
            // representation or resurrect dead {replacement} nodes.
            let from = lookup_result.representation;
            if subsumes(from, representation) && !lookup_result.value.is_dead() {
                let replacement = self.truncate_and_extend(lookup_result.value, from, access.machine_type);
                self.replace_with_value(node, replacement, effect, Ptr::null());
                // This might have opened an opportunity for escape analysis to eliminate
                // the object altogether.
                self.revisit(object);
                return AdvancedReducer::replace(replacement);
            }
        }
        half_state = half_state.add_field(object, offset, node, representation);
        let new_state: Ptr<CsaLoadEliminationAbstractState> = if is_mutable {
            self.zone().make_abstract_state_half_state(*half_state, state.immutable_state)
        } else {
            self.zone().make_abstract_state_half_state(state.mutable_state, *half_state)
        };
        self.update_state(node, new_state)
    }

    pub unsafe fn reduce_store_to_object(&self, node: Ptr<Node>, access: Ptr<ObjectAccess>) -> Reduction {
        rt::dcheck!(
            matches!(node.opcode(), IrOpcodeValue::StoreToObject)
                || matches!(node.opcode(), IrOpcodeValue::InitializeImmutableInObject)
        );
        let object = NodeProperties::get_value_input(node, 0);
        let offset = NodeProperties::get_value_input(node, 1);
        let value = NodeProperties::get_value_input(node, 2);
        let effect = NodeProperties::get_effect_input(node, 0);
        let state = self.node_states.get(effect);
        if state.is_null() {
            return Reducer::no_change();
        }
        let repr = access.machine_type.representation();
        if matches!(node.opcode(), IrOpcodeValue::StoreToObject) {
            // We can only find the field in the wrong half-state in unreachable code.
            if !state.immutable_state.lookup(object, offset).is_empty() {
                return self.assert_unreachable(node);
            }
            let mut mutable_state = state.mutable_state.kill_field(object, offset, repr);
            mutable_state = mutable_state.add_field(object, offset, value, repr);
            let new_state = self.zone().make_abstract_state_half_state(*mutable_state, state.immutable_state);
            self.update_state(node, new_state)
        } else {
            // We can only find the field in the wrong half-state in unreachable code.
            if !state.mutable_state.lookup(object, offset).is_empty() {
                return self.assert_unreachable(node);
            }
            // We should not initialize the same immutable field twice.
            rt::dcheck!(state.immutable_state.lookup(object, offset).is_empty());
            let immutable_state = state.immutable_state.add_field(object, offset, value, repr);
            let new_state = self.zone().make_abstract_state_half_state(state.mutable_state, *immutable_state);
            self.update_state(node, new_state)
        }
    }

    pub unsafe fn reduce_effect_phi(&self, node: Ptr<Node>) -> Reduction {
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

    pub unsafe fn reduce_start(&self, node: Ptr<Node>) -> Reduction { self.update_state(node, self.empty_state()) }

    pub unsafe fn reduce_call(&self, node: Ptr<Node>) -> Reduction {
        let value = NodeProperties::get_value_input(node, 0);
        let m = ExternalReferenceMatcher::new(value);
        if m.is(Ptr::to(&mut ExternalReference::check_object_type())) {
            return self.propagate_input_state(node);
        }
        self.reduce_other_node(node)
    }

    pub unsafe fn reduce_other_node(&self, node: Ptr<Node>) -> Reduction {
        if node.op().effect_input_count() == 1 && node.op().effect_output_count() == 1 {
            let effect = NodeProperties::get_effect_input(node, 0);
            let state = self.node_states.get(effect);
            // If we do not know anything about the predecessor, do not propagate just
            // yet because we will have to recompute anyway once we compute the
            // predecessor.
            if state.is_null() {
                return Reducer::no_change();
            }
            // If this {node} has some uncontrolled side effects, set its state to
            // the immutable half-state of its input state, otherwise to its input
            // state.
            return self.update_state(
                node,
                if node.op().has_property(OperatorProperty::NoWrite) {
                    state
                } else {
                    self.zone().make_abstract_state_half_state(
                        {
                            rt::local!(v = CsaLoadEliminationHalfState::construct(self.zone()));
                            *v
                        },
                        state.immutable_state,
                    )
                },
            );
        }
        rt::dcheck!(0 == node.op().effect_output_count());
        Reducer::no_change()
    }

    pub unsafe fn update_state(&self, node: Ptr<Node>, state: Ptr<CsaLoadEliminationAbstractState>) -> Reduction {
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

    pub unsafe fn propagate_input_state(&self, node: Ptr<Node>) -> Reduction {
        let effect = NodeProperties::get_effect_input(node, 0);
        let state = self.node_states.get(effect);
        if state.is_null() {
            return Reducer::no_change();
        }
        self.update_state(node, state)
    }

    pub unsafe fn compute_loop_state(
        &self,
        node: Ptr<Node>,
        mut state: Ptr<CsaLoadEliminationAbstractState>,
    ) -> Ptr<CsaLoadEliminationAbstractState> {
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::EffectPhi));
        rt::scoped!(queue<Ptr<Node>, deque<Ptr<Node>>>, queue = queue::<Ptr<Node>, deque<Ptr<Node>>>::new());
        rt::scoped!(UnorderedSetNodeAllocator, visited = UnorderedSetNodeAllocator::new());
        visited.insert_copy(node.p());
        let mut i: i32 = 1;
        while i < node.input_count().wrapping_sub(1) {
            queue.push_move::<64>(Ptr::to(&mut node.input_at(i)));
            i += 1;
        }
        while !queue.empty() {
            let current = *queue.front::<64>();
            queue.pop_2::<64>();
            if visited.insert_copy(current.p()).second {
                if matches!(current.opcode(), IrOpcodeValue::StoreToObject) {
                    let object = NodeProperties::get_value_input(current, 0);
                    let offset = NodeProperties::get_value_input(current, 1);
                    let repr = object_access_of(current.op()).machine_type.representation();
                    let new_mutable_state = state.mutable_state.kill_field(object, offset, repr);
                    state = self.zone().make_abstract_state_half_state(*new_mutable_state, state.immutable_state);
                } else if !matches!(current.opcode(), IrOpcodeValue::InitializeImmutableInObject) {
                    if !current.op().has_property(OperatorProperty::NoWrite) {
                        return self.zone().make_abstract_state_half_state(
                            {
                                rt::local!(v = CsaLoadEliminationHalfState::construct(self.zone()));
                                *v
                            },
                            state.immutable_state,
                        );
                    }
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

    pub unsafe fn truncate_and_extend(
        &self,
        mut node: Ptr<Node>,
        from: MachineRepresentation,
        to: MachineType,
    ) -> Ptr<Node> {
        rt::dcheck!(subsumes(from, to.representation()));
        rt::dcheck!(element_size_in_bytes(from) >= element_size_in_bytes(to.representation()));
        if to.eq(MachineType::Int8()) || to.eq(MachineType::Int16()) {
            // 1st case: We want to eliminate a signed 8/16-bit load using the value
            // from a previous subsuming load or store. Since that value might be
            // outside 8/16-bit range, we first truncate it accordingly. Then we
            // sign-extend the result to 32-bit.
            rt::dcheck!(matches!(to.semantic(), MachineSemantic::Int32));
            if matches!(from, MachineRepresentation::Word64) {
                node = self.graph().new_node_with_node(self.machine().truncate_int64_to_int32(), node);
            }
            let shift: i32 = 32i32.wrapping_sub(8i32.wrapping_mul(element_size_in_bytes(to.representation())));
            self.graph().new_node_with_2_nodes(
                self.machine().word32_sar(),
                self.graph().new_node_with_2_nodes(
                    self.machine().word32_shl(),
                    node,
                    self.jsgraph().int32_constant(shift),
                ),
                self.jsgraph().int32_constant(shift),
            )
        } else if to.eq(MachineType::Uint8()) || to.eq(MachineType::Uint16()) {
            // 2nd case: We want to eliminate an unsigned 8/16-bit load using the value
            // from a previous subsuming load or store. Since that value might be
            // outside 8/16-bit range, we first truncate it accordingly.
            if matches!(from, MachineRepresentation::Word64) {
                node = self.graph().new_node_with_node(self.machine().truncate_int64_to_int32(), node);
            }
            let mask: i32 =
                1i32.wrapping_shl(8i32.wrapping_mul(element_size_in_bytes(to.representation())) as u32).wrapping_sub(1);
            self.graph().new_node_with_2_nodes(self.machine().word32_and(), node, self.jsgraph().int32_constant(mask))
        } else if matches!(from, MachineRepresentation::Word64)
            && matches!(to.representation(), MachineRepresentation::Word32)
        {
            // 3rd case: Truncate 64-bits into 32-bits.
            self.graph().new_node_with_node(self.machine().truncate_int64_to_int32(), node)
        } else {
            // 4th case: No need for truncation.
            rt::dcheck!(
                (from == to.representation()
                    && (matches!(from, MachineRepresentation::Word32 | MachineRepresentation::Word64)
                        || !is_integral(from)))
                    || (is_any_tagged(from) && is_any_tagged(to.representation()))
            );
            node
        }
    }

    pub unsafe fn common(&self) -> Ptr<CommonOperatorBuilder> { self.jsgraph().common() }

    pub unsafe fn machine(&self) -> Ptr<MachineOperatorBuilder> { self.jsgraph().machine() }

    pub unsafe fn graph(&self) -> Ptr<TFGraph> { self.jsgraph().graph() }

    pub unsafe fn isolate(&self) -> Ptr<Isolate> { self.jsgraph().isolate() }
}
