// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/load-elimination.cc, src/compiler/load-elimination.h

use std::ptr;
use crate::imports::cout;
use crate::include::v8_maybe::New;
use crate::lib::tree;
use crate::lib::array::array;
use crate::lib::functional::less;
use crate::lib::initializer_list::initializer_list;
use crate::lib::map::{MapMapRefZoneCompactSet, eq_tree_const_iterator, ne_tree_const_iterator};
use crate::lib::optional::optional_2;
use crate::lib::ostream::print_str;
use crate::lib::set::SetNodeZoneAllocator;
use crate::lib::utility::{make_pair, pair};
use crate::src::base::flags::bitand_3;
use crate::src::base::logging::unreachable;
use crate::src::base::macros::arraysize;
use crate::src::codegen::machine_type::{
    MachineRepresentation, element_size_in_bytes, is_any_tagged, machine_repr_to_string,
};
use crate::src::common::globals::TAGGED_SIZE;
use crate::src::compiler::common_operator::CommonOperatorBuilder;
use crate::src::compiler::globals::BaseTaggedness;
use crate::src::compiler::graph_reducer::{AdvancedReducer, AdvancedReducerEditor, Reducer, Reduction};
use crate::src::compiler::heap_refs::{MapRef, ObjectData, ZoneCompactSetTraitsMapRef};
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::compiler::node::Node;
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::operator::OperatorProperty;
use crate::src::compiler::simplified_operator::{
    CheckMapsFlag, ConstFieldInfo, ElementsTransition, ElementsTransitionMode, FieldAccess, GrowFastElementsMode,
    bitor_check_maps_flag, check_maps_parameters_of, compare_maps_parameters_of, double_map_parameter_of,
    element_access_of, elements_transition_of, elements_transition_with_multiple_sources_of, eq, fast_map_parameter_of,
    field_access_of, grow_fast_elements_parameters_of, map_guard_maps_of,
};
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turbofan_types::Type;
use crate::src::copies::lib::map::{eq_field_info, eq_map_ref};
use crate::src::copies::lib::ostream::endl_plain;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::Handle_2;
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::heap::factory::Factory;
use crate::src::objects::elements_kind::is_simple_map_change_transition;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::name::Name;
use crate::src::objects::objects::{Brief, print_brief};
use crate::src::utils::ostreams::StdoutStream;
use crate::src::utils::utils::printf;
use crate::src::zone::zone_compact_set;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_compact_set::ZoneCompactSet;
use crate::src::zone::zone_containers::{NodeSet, ZoneMap, ZoneMapMapRefZoneCompactSet, ZoneQueue, ZoneVector};
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::copies::base::macros::is_aligned_i32_i32};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadElimination {
    pub base: AdvancedReducer,
    pub broker: Ptr<JSHeapBroker>,
    pub node_states: AbstractStateForEffectNodes,
    pub jsgraph: Ptr<JSGraph>,
}

rt::derives!(LoadElimination, base: AdvancedReducer);

/// Abstract state to approximate the current state of an element along the
/// effect paths through the graph.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AbstractElements {
    pub elements: [AbstractElementsElement; LoadElimination::MAX_TRACKED_ELEMENTS],
    pub next_index: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AbstractElementsElement {
    pub object: Ptr<Node>,
    pub index: Ptr<Node>,
    pub value: Ptr<Node>,
    pub representation: MachineRepresentation,
}

impl AbstractElementsElement {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            object: Ptr::null(),
            index: Ptr::null(),
            value: Ptr::null(),
            representation: MachineRepresentation::None,
        }
    }

    #[inline]
    pub unsafe fn with_object(
        object: Ptr<Node>,
        index: Ptr<Node>,
        value: Ptr<Node>,
        representation: MachineRepresentation,
    ) -> Self {
        Self { object, index, value, representation }
    }
}

impl AbstractElements {
    #[inline]
    pub unsafe fn construct(&self, zone: Ptr<Zone>) {
        rt::construct_array(self.elements.p().cast::<AbstractElementsElement>(), rt::len(self.elements.p()), |e_1| {
            *e_1.m() = AbstractElementsElement::new()
        });
        self.m().next_index = 0;
        let mut i: usize = 0;
        while i < arraysize!(self.elements) {
            *self.elements.p().cast::<AbstractElementsElement>().add(i).m() = AbstractElementsElement::new();
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn construct_with_object(
        &self,
        object: Ptr<Node>,
        index: Ptr<Node>,
        value: Ptr<Node>,
        representation: MachineRepresentation,
        zone: Ptr<Zone>,
    ) {
        self.construct(zone);
        *self
            .elements
            .p()
            .cast::<AbstractElementsElement>()
            .add({
                let v = self.next_index;
                self.m().next_index = v.wrapping_add(1);
                v
            })
            .m() = AbstractElementsElement::with_object(object, index, value, representation);
    }

    #[inline]
    pub unsafe fn extend(
        &self,
        object: Ptr<Node>,
        index: Ptr<Node>,
        value: Ptr<Node>,
        representation: MachineRepresentation,
        zone: Ptr<Zone>,
    ) -> Ptr<Self> {
        let that = zone.make_with_args(self.p());
        *that.elements.p().cast::<AbstractElementsElement>().add(that.next_index).m() =
            AbstractElementsElement::with_object(object, index, value, representation);
        that.m().next_index = that.next_index.wrapping_add(1) % arraysize!(self.elements);
        that
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadEliminationFieldInfo {
    pub value: Ptr<Node>,
    pub representation: MachineRepresentation,
    pub name: MaybeHandle<Name>,
    pub const_field_info: ConstFieldInfo,
}

impl LoadEliminationFieldInfo {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            value: Ptr::null(),
            representation: MachineRepresentation::None,
            name: MaybeHandle::new(),
            const_field_info: ConstFieldInfo::new(),
        }
    }

    #[inline]
    pub unsafe fn with_value(
        value: Ptr<Node>,
        representation: MachineRepresentation,
        name: MaybeHandle<Name>,
        const_field_info: ConstFieldInfo,
    ) -> Self {
        Self { value, representation, name, const_field_info }
    }

    #[inline]
    pub unsafe fn eq(&self, other: Ptr<Self>) -> bool {
        self.value == other.value
            && self.representation == other.representation
            && self.name.address() == other.name.address()
            && eq(self.const_field_info.p(), other.const_field_info.p())
    }

    #[inline]
    pub unsafe fn ne(&self, other: Ptr<Self>) -> bool { !self.eq(other) }
}

/// Abstract state to approximate the current state of a certain field along
/// the effect paths through the graph.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AbstractField {
    pub info_for_node: ZoneMap<Ptr<Node>, LoadEliminationFieldInfo, less<Ptr<Node>>>,
}

impl AbstractField {
    #[inline]
    pub unsafe fn construct(&self, zone: Ptr<Zone>) { self.info_for_node.construct(zone); }

    #[inline]
    pub unsafe fn construct_with_object(&self, object: Ptr<Node>, mut info: LoadEliminationFieldInfo, zone: Ptr<Zone>) {
        self.info_for_node.construct(zone);
        self.info_for_node.insert_pair(Ptr::to(&mut make_pair::<
            Ptr<Ptr<Node>>,
            Ptr<LoadEliminationFieldInfo>,
            _,
            _,
            Ptr<Node>,
            LoadEliminationFieldInfo,
        >(object, info.p())));
    }

    #[inline]
    pub unsafe fn extend(
        &self,
        object: Ptr<Node>,
        info: LoadEliminationFieldInfo,
        zone: Ptr<Zone>,
        current_field_count: i32,
    ) -> Ptr<Self> {
        let that = zone.make_abstract_field_abstract_field(self.p());
        if (current_field_count >= LoadElimination::MAX_TRACKED_FIELDS && that.info_for_node.size() > 0)
            || that.info_for_node.size() >= LoadElimination::MAX_TRACKED_OBJECTS
        {
            // We are tracking too many objects, which leads to bad performance.
            // Delete one to avoid the map from becoming bigger.
            that.info_for_node.erase(that.info_for_node.begin_mut());
            if V8_FLAGS.trace_turbo_bailouts.to_value() {
                print_str(
                    cout.p(),
                    c"Bailing out in Load Elimination because of kMaxTrackedFields or kMaxTrackedObjects\n".p(),
                );
            }
        }
        *that.info_for_node.index_copy(object.p()).m() = info;
        that
    }

    #[inline]
    pub unsafe fn equals(&self, that: Ptr<Self>) -> bool {
        self.p() == that || eq_field_info(self.info_for_node.base.p(), that.info_for_node.base.p())
    }

    #[inline]
    pub unsafe fn merge(&self, that: Ptr<Self>, zone: Ptr<Zone>, count: Ptr<i32>) -> Ptr<Self> {
        if self.equals(that) {
            return self.p();
        }
        let copy = zone.make_abstract_field_zone(zone);
        let begin = self.info_for_node.begin();
        let end = self.info_for_node.end();
        while ne_tree_const_iterator(begin, end) {
            'next: {
                let mut this_it = *begin.deref();
                let this_object = this_it.first;
                let this_second = this_it.second;
                if this_object.is_dead() {
                    break 'next;
                }
                let that_it = that.info_for_node.find(this_object.p());
                if ne_tree_const_iterator(that_it, that.info_for_node.end())
                    && that_it.arrow().second.eq(this_second.p())
                {
                    copy.info_for_node.insert_node(this_it.p());
                    *count.m() = (*count).wrapping_add(1);
                }
            }
            begin.inc();
        }
        copy
    }

    #[inline]
    pub unsafe fn count(&self) -> i32 { self.info_for_node.size() as i32 }
}

/// Abstract state to approximate the current map of an object along the
/// effect paths through the graph.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AbstractMaps {
    pub info_for_node: ZoneMapMapRefZoneCompactSet,
}

impl AbstractMaps {
    #[inline]
    pub unsafe fn equals(&self, that: Ptr<Self>) -> bool {
        self.p() == that || eq_map_ref(self.info_for_node.base.p(), that.info_for_node.base.p())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IndexRange {
    pub begin: i32,
    pub end: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IndexRangeIterator {
    pub i: i32,
}

impl IndexRangeIterator {
    #[inline]
    pub unsafe fn deref(&self) -> i32 { self.i }

    #[inline]
    pub unsafe fn inc(&self) { self.m().i = self.i.wrapping_add(1); }

    #[inline]
    pub unsafe fn ne(&self, other: Self) -> bool { self.i != other.i }
}

impl IndexRange {
    #[inline]
    pub unsafe fn with_begin(begin: i32, size: i32) -> Self {
        let mut this = Self { begin, end: begin.wrapping_add(size) };
        rt::dcheck!(0 <= begin);
        rt::dcheck!(1 <= size);
        if this.end > LoadElimination::MAX_TRACKED_FIELDS_PER_OBJECT as i32 {
            if V8_FLAGS.trace_turbo_bailouts.to_value() {
                print_str(cout.p(), c"Bailing out in Load Elimination because of kMaxTrackedFieldsPerObject\n".p());
            }
            this = Self::invalid();
        }
        this
    }

    #[inline]
    pub unsafe fn invalid() -> Self { Self::new() }

    #[inline]
    pub unsafe fn eq(self, other: Self) -> bool { self.begin == other.begin && self.end == other.end }

    #[inline]
    pub unsafe fn ne(self, other: Self) -> bool { !self.eq(other) }

    #[inline]
    pub unsafe fn begin(&self) -> IndexRangeIterator { IndexRangeIterator { i: self.begin } }

    #[inline]
    pub unsafe fn end(&self) -> IndexRangeIterator { IndexRangeIterator { i: self.end } }

    #[inline]
    pub unsafe fn new() -> Self { Self { begin: -1, end: -1 } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadEliminationAbstractState {
    pub elements: Ptr<AbstractElements>,
    pub fields: array<Ptr<AbstractField>, 32>,
    pub const_fields: array<Ptr<AbstractField>, 32>,
    pub maps: Ptr<AbstractMaps>,
    pub const_fields_count: i32,
    /// Note that fields_count includes both const_fields and non-const fields.
    /// To get the number of non-const fields, use `fields_count -
    /// const_fields_count`.
    pub fields_count: i32,
}

impl LoadEliminationAbstractState {
    #[inline]
    pub unsafe fn empty_state() -> Ptr<Self> { EMPTY_STATE.p() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AbstractStateForEffectNodes {
    pub info_for_node: ZoneVector<Ptr<LoadEliminationAbstractState>>,
}

impl AbstractStateForEffectNodes {
    #[inline]
    pub unsafe fn new(zone: Ptr<Zone>) -> Self { Self { info_for_node: ZoneVector::new(zone) } }

    #[inline]
    pub unsafe fn zone(&self) -> Ptr<Zone> { self.info_for_node.zone() }
}

impl LoadElimination {
    #[inline]
    pub unsafe fn new(
        editor: Ptr<AdvancedReducerEditor>,
        broker: Ptr<JSHeapBroker>,
        jsgraph: Ptr<JSGraph>,
        zone: Ptr<Zone>,
    ) -> Self {
        let mut this = Self {
            base: AdvancedReducer::new(editor),
            broker,
            node_states: AbstractStateForEffectNodes::new(zone),
            jsgraph,
        };
        this.vptr = Ptr::new(rt::table!(LOAD_ELIMINATION_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { AdvancedReducer::destroy(self); }

    #[inline]
    pub unsafe fn reducer_name(&self) -> Ptr<i8> { c"LoadElimination".p() }

    pub const MAX_TRACKED_ELEMENTS: usize = 8;
}

impl AbstractField {
    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) {
        self.info_for_node.construct_copy(other.info_for_node.p());
    }
}

impl LoadElimination {
    pub const MAX_TRACKED_FIELDS_PER_OBJECT: usize = 32;

    pub const MAX_TRACKED_OBJECTS: usize = 100;

    pub const MAX_TRACKED_FIELDS: i32 = 300;

    pub const MAX_MERGED_MAPS: usize = 8;
}

impl AbstractMaps {
    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) {
        self.info_for_node.construct_copy(other.info_for_node.p());
    }
}

impl LoadEliminationAbstractState {
    #[inline]
    pub unsafe fn construct(&self) {
        self.m().elements = Ptr::null();
        self.m().fields = array::<Ptr<AbstractField>, 32> { __elems: [Ptr::null(); 32] };
        self.m().const_fields = array::<Ptr<AbstractField>, 32> { __elems: [Ptr::null(); 32] };
        self.m().maps = Ptr::null();
        self.m().const_fields_count = 0;
        self.m().fields_count = 0;
    }
}

impl LoadElimination {
    #[inline]
    pub unsafe fn empty_state() -> Ptr<LoadEliminationAbstractState> { LoadEliminationAbstractState::empty_state() }

    #[inline]
    pub unsafe fn jsgraph(&self) -> Ptr<JSGraph> { self.jsgraph }

    #[inline]
    pub unsafe fn broker(&self) -> Ptr<JSHeapBroker> { self.broker }

    #[inline]
    pub unsafe fn zone(&self) -> Ptr<Zone> { self.node_states.zone() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadEliminationVtable {
    pub destroy: unsafe fn(*mut LoadElimination),
    pub delete: unsafe fn(*mut LoadElimination),
    pub reducer_name: unsafe fn(*const LoadElimination) -> *const i8,
    pub finalize: unsafe fn(*mut LoadElimination),
    pub reduce: unsafe fn(*mut LoadElimination, *mut Node) -> Reduction,
}

impl rt::Destroy for LoadElimination {
    #[inline(always)]
    unsafe fn destroy(this: *mut LoadElimination) { LoadElimination::destroy(&*this) }
}

pub static LOAD_ELIMINATION_VTABLE: rt::Const<(rt::VTable<LoadEliminationVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LoadEliminationVtable {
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

rt::forward!(LoadEliminationFieldInfo as New: new() -> Self = Self::new);

pub unsafe fn is_rename(node: Ptr<Node>) -> bool {
    match node.opcode() {
        IrOpcodeValue::CheckHeapObject | IrOpcodeValue::FinishRegion | IrOpcodeValue::TypeGuard => !node.is_dead(),
        _ => false,
    }
}

pub unsafe fn resolve_renames(mut node: Ptr<Node>) -> Ptr<Node> {
    while is_rename(node) {
        node = node.input_at(0);
    }
    node
}

pub unsafe fn may_alias(a: Ptr<Node>, b: Ptr<Node>) -> bool {
    if a == b {
        return true;
    }
    if !NodeProperties::get_type(a).maybe(NodeProperties::get_type(b)) {
        return false;
    } else if is_rename(b) {
        return may_alias(a, b.input_at(0));
    } else if is_rename(a) {
        return may_alias(a.input_at(0), b);
    } else if matches!(b.opcode(), IrOpcodeValue::Allocate) {
        match a.opcode() {
            IrOpcodeValue::Allocate | IrOpcodeValue::HeapConstant | IrOpcodeValue::Parameter => return false,
            _ => {}
        }
    } else if matches!(a.opcode(), IrOpcodeValue::Allocate) {
        match b.opcode() {
            IrOpcodeValue::HeapConstant | IrOpcodeValue::Parameter => return false,
            _ => {}
        }
    }
    true
}

pub unsafe fn must_alias(a: Ptr<Node>, b: Ptr<Node>) -> bool { resolve_renames(a) == resolve_renames(b) }

impl LoadElimination {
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
                        state.print();
                    } else {
                        printf(c"  no state[%i]: #%d:%s\n".p(), rt::va!(i, effect.id(), effect.op().mnemonic()));
                    }
                    i += 1;
                }
            }
        }
        match node.opcode() {
            IrOpcodeValue::MapGuard => return self.reduce_map_guard(node),
            IrOpcodeValue::CheckMaps => return self.reduce_check_maps(node),
            IrOpcodeValue::CompareMaps => return self.reduce_compare_maps(node),
            IrOpcodeValue::EnsureWritableFastElements => return self.reduce_ensure_writable_fast_elements(node),
            IrOpcodeValue::MaybeGrowFastElements => return self.reduce_maybe_grow_fast_elements(node),
            IrOpcodeValue::TransitionElementsKind => return self.reduce_transition_elements_kind(node),
            IrOpcodeValue::TransitionElementsKindOrCheckMap => {
                return self.reduce_transition_elements_kind_or_check_map(node);
            }
            IrOpcodeValue::LoadField => return self.reduce_load_field(node, field_access_of(node.op())),
            IrOpcodeValue::StoreField => return self.reduce_store_field(node, field_access_of(node.op())),
            IrOpcodeValue::LoadElement => return self.reduce_load_element(node),
            IrOpcodeValue::StoreElement => return self.reduce_store_element(node),
            IrOpcodeValue::TransitionAndStoreElement => return self.reduce_transition_and_store_element(node),
            IrOpcodeValue::StoreTypedElement => return self.reduce_store_typed_element(node),
            IrOpcodeValue::EffectPhi => return self.reduce_effect_phi(node),
            IrOpcodeValue::Dead => {}
            IrOpcodeValue::Start => return self.reduce_start(node),
            _ => return self.reduce_other_node(node),
        }
        Reducer::no_change()
    }
}

pub unsafe fn is_compatible(r1: MachineRepresentation, r2: MachineRepresentation) -> bool {
    if r1 == r2 {
        return true;
    }
    is_any_tagged(r1) && is_any_tagged(r2)
}

pub static EMPTY_STATE: rt::Const<LoadEliminationAbstractState> = rt::Const::new(rt::zeroed());

impl AbstractElements {
    pub unsafe fn lookup(
        &self,
        object: Ptr<Node>,
        index: Ptr<Node>,
        representation: MachineRepresentation,
    ) -> Ptr<Node> {
        for element in rt::values_in(self.elements.p()) {
            if element.object.is_null() {
                continue;
            }
            rt::dcheck!(!element.index.is_null());
            rt::dcheck!(!element.value.is_null());
            if must_alias(object, element.object)
                && must_alias(index, element.index)
                && is_compatible(representation, element.representation)
            {
                return element.value;
            }
        }
        Ptr::null()
    }

    pub unsafe fn kill(
        &self,
        object: Ptr<Node>,
        index: Ptr<Node>,
        representation: MachineRepresentation,
        zone: Ptr<Zone>,
    ) -> Ptr<Self> {
        for element in rt::values_in(self.elements.p()) {
            if element.object.is_null() {
                continue;
            }
            // Arrays of doubles and arrays of tagged values are different objects.
            if is_compatible(representation, element.representation) && may_alias(object, element.object) {
                let that = zone.make_abstract_elements_zone(zone);
                for element2 in rt::values_in(self.elements.p()) {
                    if element2.object.is_null() {
                        continue;
                    }
                    rt::dcheck!(!element2.index.is_null());
                    rt::dcheck!(!element2.value.is_null());
                    if !is_compatible(representation, element2.representation)
                        || !may_alias(object, element2.object)
                        || !NodeProperties::get_type(index).maybe(NodeProperties::get_type(element2.index))
                    {
                        let v = that.next_index;
                        that.m().next_index = v.wrapping_add(1);
                        *that.elements.p().cast::<AbstractElementsElement>().add(v).m() = element2;
                    }
                }
                that.m().next_index %= arraysize!(self.elements);
                return that;
            }
        }
        self.p()
    }

    pub unsafe fn equals(&self, that: Ptr<Self>) -> bool {
        if self.p() == that {
            return true;
        }
        for i in 0..arraysize!(self.elements) {
            let this_element = *self.elements.p().cast::<AbstractElementsElement>().add(i);
            if this_element.object.is_null() {
                continue;
            }
            let mut j: usize = 0;
            loop {
                if j == arraysize!(self.elements) {
                    return false;
                }
                let that_element = *that.elements.p().cast::<AbstractElementsElement>().add(j);
                if this_element.object == that_element.object
                    && this_element.index == that_element.index
                    && this_element.value == that_element.value
                {
                    break;
                }
                j = j.wrapping_add(1);
            }
        }
        for i in 0..arraysize!(self.elements) {
            let that_element = *that.elements.p().cast::<AbstractElementsElement>().add(i);
            if that_element.object.is_null() {
                continue;
            }
            let mut j: usize = 0;
            loop {
                if j == arraysize!(self.elements) {
                    return false;
                }
                let this_element = *self.elements.p().cast::<AbstractElementsElement>().add(j);
                if that_element.object == this_element.object
                    && that_element.index == this_element.index
                    && that_element.value == this_element.value
                {
                    break;
                }
                j = j.wrapping_add(1);
            }
        }
        true
    }

    pub unsafe fn merge(&self, that: Ptr<Self>, zone: Ptr<Zone>) -> Ptr<Self> {
        if self.equals(that) {
            return self.p();
        }
        let copy = zone.make_abstract_elements_zone(zone);
        for this_element in rt::values_in(self.elements.p()) {
            if this_element.object.is_null() {
                continue;
            }
            for that_element in rt::values_in(that.elements.p()) {
                if this_element.object == that_element.object
                    && this_element.index == that_element.index
                    && this_element.value == that_element.value
                {
                    let v = copy.next_index;
                    copy.m().next_index = v.wrapping_add(1);
                    *copy.elements.p().cast::<AbstractElementsElement>().add(v).m() = this_element;
                    break;
                }
            }
        }
        copy.m().next_index %= arraysize!(self.elements);
        copy
    }

    pub unsafe fn print(&self) {
        for element in rt::each_in(self.elements.p()) {
            if !element.object.is_null() {
                printf(
                    c"    #%d:%s @ #%d:%s -> #%d:%s\n".p(),
                    rt::va!(
                        element.object.id(),
                        element.object.op().mnemonic(),
                        element.index.id(),
                        element.index.op().mnemonic(),
                        element.value.id(),
                        element.value.op().mnemonic()
                    ),
                );
            }
        }
    }
}

impl AbstractField {
    pub unsafe fn lookup(&self, object: Ptr<Node>) -> Ptr<LoadEliminationFieldInfo> {
        let begin = self.info_for_node.begin();
        let end = self.info_for_node.end();
        while ne_tree_const_iterator(begin, end) {
            'next: {
                let pair = begin.deref();
                if pair.first.is_dead() {
                    break 'next;
                }
                if must_alias(object, pair.first) {
                    return pair.second.p();
                }
            }
            begin.inc();
        }
        Ptr::null()
    }
}

pub unsafe fn may_alias_name(x: MaybeHandle<Name>, y: MaybeHandle<Name>) -> bool {
    if x.address() == 0 {
        return true;
    }
    if y.address() == 0 {
        return true;
    }
    if x.address() != y.address() {
        return false;
    }
    true
}

/// Whether an object can leave this map for another one while the state still
/// says that it has it. A check that migrates an object with a deprecated map
/// only changes what the state says of the name that it checks. And strings
/// become thin strings, and flattened cons strings their first part, without an
/// effect in the graph.
pub unsafe fn can_change_unnoticed(map: MapRef) -> bool { map.is_deprecated() || map.is_string_map() }

/// Whether no object can have a map of {a} and a map of {b}.
pub unsafe fn are_disjoint(a: Ptr<ZoneCompactSet<MapRef>>, b: Ptr<ZoneCompactSet<MapRef>>) -> bool {
    let mut i: usize = 0;
    while i < a.size() {
        if can_change_unnoticed(a.at::<ZoneCompactSetTraitsMapRef, ObjectData>(i)) || {
            let a_2 = ZoneCompactSet::<MapRef>::with_handle(a.at::<ZoneCompactSetTraitsMapRef, ObjectData>(i));
            b.contains::<ObjectData>(a_2)
        } {
            return false;
        }
        i += 1;
    }
    let mut i: usize = 0;
    while i < b.size() {
        if can_change_unnoticed(b.at::<ZoneCompactSetTraitsMapRef, ObjectData>(i)) {
            return false;
        }
        i += 1;
    }
    true
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AliasStateInfo {
    pub state: Ptr<LoadEliminationAbstractState>,
    pub object: Ptr<Node>,
    /// The maps that {object} can have, if we know them.
    pub object_maps: ZoneCompactSet<MapRef>,
    pub has_maps: bool,
}

impl AliasStateInfo {
    /// For effects that only occur if {object} has this {map}.
    #[inline]
    pub unsafe fn new(state: Ptr<LoadEliminationAbstractState>, object: Ptr<Node>, map: MapRef) -> Self {
        Self { state, object, object_maps: ZoneCompactSet::<MapRef>::with_handle(map), has_maps: true }
    }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<LoadEliminationAbstractState>, object: Ptr<Node>) {
        self.m().state = state;
        self.m().object = object;
        self.m().object_maps = ZoneCompactSet::<MapRef>::new();
        self.m().has_maps = state.lookup_maps(object, self.object_maps.p());
    }
}

impl AbstractField {
    pub unsafe fn kill_const(&self, object: Ptr<Node>, zone: Ptr<Zone>) -> Ptr<Self> {
        let begin = self.info_for_node.begin();
        let end = self.info_for_node.end();
        while ne_tree_const_iterator(begin, end) {
            'next: {
                let info1 = *begin.deref();
                if info1.first.is_dead() {
                    break 'next;
                }
                // If we previously recorded information about a const store on the given
                // 'object', we might not have done it on the same node; e.g. we might now
                // identify the object by a finish_region node, whereas the initial const
                // store was performed on the Allocate node. We therefore remove information
                // on all nodes that must alias with 'object'.
                if must_alias(object, info1.first) {
                    let that = zone.make_abstract_field_zone(zone);
                    let begin_2 = self.info_for_node.begin();
                    let end_2 = self.info_for_node.end();
                    while ne_tree_const_iterator(begin_2, end_2) {
                        let mut info2 = *begin_2.deref();
                        if !must_alias(object, info2.first) {
                            that.info_for_node.insert_node(info2.p());
                        }
                        begin_2.inc();
                    }
                    return that;
                }
            }
            begin.inc();
        }
        self.p()
    }

    pub unsafe fn kill(&self, alias_info: Ptr<AliasStateInfo>, name: MaybeHandle<Name>, zone: Ptr<Zone>) -> Ptr<Self> {
        let begin = self.info_for_node.begin();
        let end = self.info_for_node.end();
        while ne_tree_const_iterator(begin, end) {
            'next: {
                let info1 = *begin.deref();
                if info1.first.is_dead() {
                    break 'next;
                }
                if alias_info.may_alias(info1.first) {
                    let that = zone.make_abstract_field_zone(zone);
                    let begin_2 = self.info_for_node.begin();
                    let end_2 = self.info_for_node.end();
                    while ne_tree_const_iterator(begin_2, end_2) {
                        let mut info2 = *begin_2.deref();
                        if !alias_info.may_alias(info2.first) || !may_alias_name(name, info2.second.name) {
                            that.info_for_node.insert_node(info2.p());
                        }
                        begin_2.inc();
                    }
                    return that;
                }
            }
            begin.inc();
        }
        self.p()
    }

    pub unsafe fn print(&self) {
        let begin = self.info_for_node.begin();
        let end = self.info_for_node.end();
        while ne_tree_const_iterator(begin, end) {
            let pair = *begin.deref();
            printf(
                c"    #%d:%s -> #%d:%s [repr=%s]\n".p(),
                rt::va!(
                    pair.first.id(),
                    pair.first.op().mnemonic(),
                    pair.second.value.id(),
                    pair.second.value.op().mnemonic(),
                    machine_repr_to_string(pair.second.representation)
                ),
            );
            begin.inc();
        }
    }
}

impl AbstractMaps {
    pub unsafe fn construct(&self, zone: Ptr<Zone>) { self.info_for_node.construct(zone); }

    pub unsafe fn construct_with_object(&self, mut object: Ptr<Node>, maps: ZoneCompactSet<MapRef>, zone: Ptr<Zone>) {
        self.info_for_node.construct(zone);
        object = resolve_renames(object);
        MapMapRefZoneCompactSet::insert(
            &self.info_for_node,
            Ptr::to(&mut make_pair::<
                Ptr<Ptr<Node>>,
                Ptr<ZoneCompactSet<MapRef>>,
                _,
                _,
                Ptr<Node>,
                ZoneCompactSet<MapRef>,
            >(object, maps)),
        );
    }

    pub unsafe fn lookup(&self, object: Ptr<Node>, object_maps: Ptr<ZoneCompactSet<MapRef>>) -> bool {
        let it = MapMapRefZoneCompactSet::find(&self.info_for_node, Ptr::to(&mut resolve_renames(object)));
        if eq_tree_const_iterator(it, MapMapRefZoneCompactSet::end(&self.info_for_node)) {
            return false;
        }
        *object_maps.m() = it.second;
        true
    }

    pub unsafe fn kill(&self, alias_info: Ptr<AliasStateInfo>, zone: Ptr<Zone>) -> Ptr<Self> {
        let begin = MapMapRefZoneCompactSet::begin(&self.info_for_node);
        let end = MapMapRefZoneCompactSet::end(&self.info_for_node);
        while ne_tree_const_iterator(begin, end) {
            let info1 = *begin.deref();
            if alias_info.may_alias(info1.first) {
                let that = zone.make_abstract_maps_zone(zone);
                let begin_2 = MapMapRefZoneCompactSet::begin(&self.info_for_node);
                let end_2 = MapMapRefZoneCompactSet::end(&self.info_for_node);
                while ne_tree_const_iterator(begin_2, end_2) {
                    let mut info2 = *begin_2.deref();
                    if !alias_info.may_alias(info2.first) {
                        MapMapRefZoneCompactSet::insert_2::<
                            Ptr<pair<Ptr<Node>, ZoneCompactSet<MapRef>>>,
                            ZoneCompactSet<MapRef>,
                        >(&that.info_for_node, info2.p());
                    }
                    begin_2.inc();
                }
                return that;
            }
            begin.inc();
        }
        self.p()
    }
}

impl LoadElimination {
    /// Adds the {other} maps to {maps}, or returns false if that are too many.
    pub unsafe fn merge_maps(
        maps: Ptr<ZoneCompactSet<MapRef>>,
        other: Ptr<ZoneCompactSet<MapRef>>,
        zone: Ptr<Zone>,
    ) -> bool {
        if zone_compact_set::eq(*maps, *other) {
            return true;
        }
        if maps.size().wrapping_add(other.size()) > Self::MAX_MERGED_MAPS {
            return false;
        }
        maps.union_(other, zone);
        true
    }
}

impl AbstractMaps {
    pub unsafe fn merge(&self, that: Ptr<Self>, zone: Ptr<Zone>) -> Ptr<Self> {
        if self.equals(that) {
            return self.p();
        }
        let copy = zone.make_abstract_maps_zone(zone);
        let begin = MapMapRefZoneCompactSet::begin(&self.info_for_node);
        let end = MapMapRefZoneCompactSet::end(&self.info_for_node);
        while ne_tree_const_iterator(begin, end) {
            let this_it = *begin.deref();
            let this_object = this_it.first;
            let mut this_maps = this_it.second;
            let that_it = MapMapRefZoneCompactSet::find(&that.info_for_node, this_object.p());
            if ne_tree_const_iterator(that_it, MapMapRefZoneCompactSet::end(&that.info_for_node))
                && LoadElimination::merge_maps(this_maps.p(), that_it.second.p(), zone)
            {
                MapMapRefZoneCompactSet::insert_pair_2(
                    &copy.info_for_node,
                    Ptr::to(&mut pair::with_u1(this_object, this_maps)),
                );
            }
            begin.inc();
        }
        copy
    }

    pub unsafe fn extend(&self, mut object: Ptr<Node>, maps: ZoneCompactSet<MapRef>, zone: Ptr<Zone>) -> Ptr<Self> {
        let that = zone.make_abstract_maps_abstract_maps(self.p());
        if MapMapRefZoneCompactSet::size(&that.info_for_node) >= LoadElimination::MAX_TRACKED_OBJECTS {
            // We are tracking too many objects, which leads to bad performance.
            // Delete one to avoid the map from becoming bigger.
            MapMapRefZoneCompactSet::erase(
                &that.info_for_node,
                MapMapRefZoneCompactSet::begin_mut(&that.info_for_node),
            );
            if V8_FLAGS.trace_turbo_bailouts.to_value() {
                print_str(cout.p(), c"Bailing out in Load Elimination because of kMaxTrackedObjects\n".p());
            }
        }
        object = resolve_renames(object);
        *MapMapRefZoneCompactSet::index_copy(&that.info_for_node, object.p()).m() = maps;
        that
    }

    pub unsafe fn print(&self) {
        rt::object!(os = StdoutStream::construct());
        let begin = MapMapRefZoneCompactSet::begin(&self.info_for_node);
        let end = MapMapRefZoneCompactSet::end(&self.info_for_node);
        while ne_tree_const_iterator(begin, end) {
            let pair = *begin.deref();
            print_str(
                print_str(print_str(os.cast(), c"    #".p()).shl_u32(pair.first.id()), c":".p()),
                pair.first.op().mnemonic(),
            )
            .shl(Some(endl_plain));
            let maps = pair.second.p();
            let mut i: usize = 0;
            while i < maps.size() {
                print_brief(
                    print_str(os.cast(), c"     - ".p()),
                    Ptr::to(&mut Brief::new(maps.index(i).object().deref().base.base)),
                )
                .shl(Some(endl_plain));
                i += 1;
            }
            begin.inc();
        }
    }
}

impl LoadEliminationAbstractState {
    pub unsafe fn fields_equals(
        &self,
        this_fields: Ptr<array<Ptr<AbstractField>, 32>>,
        that_fields: Ptr<array<Ptr<AbstractField>, 32>>,
    ) -> bool {
        let mut i: usize = 0;
        while i < this_fields.size_2() {
            let this_field = *this_fields.index(i);
            let that_field = *that_fields.index(i);
            if !this_field.is_null() {
                if that_field.is_null() || !that_field.equals(this_field) {
                    return false;
                }
            } else if !that_field.is_null() {
                return false;
            }
            i += 1;
        }
        true
    }

    pub unsafe fn equals(&self, that: Ptr<Self>) -> bool {
        if !self.elements.is_null() {
            if that.elements.is_null() || !that.elements.equals(self.elements) {
                return false;
            }
        } else if !that.elements.is_null() {
            return false;
        }
        if !self.fields_equals(self.fields.p(), that.fields.p())
            || !self.fields_equals(self.const_fields.p(), that.const_fields.p())
        {
            return false;
        }
        if !self.maps.is_null() {
            if that.maps.is_null() || !that.maps.equals(self.maps) {
                return false;
            }
        } else if !that.maps.is_null() {
            return false;
        }
        true
    }

    pub unsafe fn fields_merge(
        &self,
        this_fields: Ptr<array<Ptr<AbstractField>, 32>>,
        that_fields: Ptr<array<Ptr<AbstractField>, 32>>,
        zone: Ptr<Zone>,
    ) {
        let mut i: usize = 0;
        while i < this_fields.size_2() {
            let this_field = this_fields.index_mut(i);
            if !(*this_field).is_null() {
                if !(*that_fields.index(i)).is_null() {
                    *this_field.m() = (*this_field).merge(*that_fields.index(i), zone, self.fields_count.p());
                } else {
                    *this_field.m() = Ptr::null();
                }
            }
            i += 1;
        }
    }

    pub unsafe fn merge(&self, that: Ptr<Self>, zone: Ptr<Zone>) {
        // Merge the information we have about the elements.
        if !self.elements.is_null() {
            self.m().elements =
                if !that.elements.is_null() { that.elements.merge(self.elements, zone) } else { Ptr::null() };
        }
        // Merge the information we have about the fields.
        self.m().fields_count = 0;
        self.fields_merge(self.const_fields.p(), that.const_fields.p(), zone);
        self.m().const_fields_count = self.fields_count;
        self.fields_merge(self.fields.p(), that.fields.p(), zone);
        // Merge the information we have about the maps.
        if !self.maps.is_null() {
            self.m().maps = if !that.maps.is_null() { that.maps.merge(self.maps, zone) } else { Ptr::null() };
        }
    }

    pub unsafe fn lookup_maps(&self, object: Ptr<Node>, object_map: Ptr<ZoneCompactSet<MapRef>>) -> bool {
        !self.maps.is_null() && self.maps.lookup(object, object_map)
    }

    pub unsafe fn set_maps(&self, object: Ptr<Node>, maps: ZoneCompactSet<MapRef>, zone: Ptr<Zone>) -> Ptr<Self> {
        let that = zone.make_with_args(self.p());
        if !that.maps.is_null() {
            that.m().maps = that.maps.extend(object, maps, zone);
        } else {
            that.m().maps = zone.make_abstract_maps_node(object, maps, zone);
        }
        that
    }

    pub unsafe fn kill_maps(&self, alias_info: Ptr<AliasStateInfo>, zone: Ptr<Zone>) -> Ptr<Self> {
        if !self.maps.is_null() {
            let that_maps = self.maps.kill(alias_info, zone);
            if self.maps != that_maps {
                let that = zone.make_with_args(self.p());
                that.m().maps = that_maps;
                return that;
            }
        }
        self.p()
    }

    pub unsafe fn kill_maps_node(&self, object: Ptr<Node>, zone: Ptr<Zone>) -> Ptr<Self> {
        rt::local!(alias_info = AliasStateInfo::construct(self.p(), object));
        self.kill_maps(alias_info, zone)
    }

    pub unsafe fn lookup_element(
        &self,
        object: Ptr<Node>,
        index: Ptr<Node>,
        representation: MachineRepresentation,
    ) -> Ptr<Node> {
        if !self.elements.is_null() {
            return self.elements.lookup(object, index, representation);
        }
        Ptr::null()
    }

    pub unsafe fn add_element(
        &self,
        object: Ptr<Node>,
        index: Ptr<Node>,
        value: Ptr<Node>,
        representation: MachineRepresentation,
        zone: Ptr<Zone>,
    ) -> Ptr<Self> {
        let that = zone.make_with_args(self.p());
        if !that.elements.is_null() {
            that.m().elements = that.elements.extend(object, index, value, representation, zone);
        } else {
            that.m().elements = zone.make_abstract_elements_node(object, index, value, representation, zone);
        }
        that
    }

    pub unsafe fn kill_element(
        &self,
        object: Ptr<Node>,
        index: Ptr<Node>,
        representation: MachineRepresentation,
        zone: Ptr<Zone>,
    ) -> Ptr<Self> {
        if !self.elements.is_null() {
            let that_elements = self.elements.kill(object, index, representation, zone);
            if self.elements != that_elements {
                let that = zone.make_with_args(self.p());
                that.m().elements = that_elements;
                return that;
            }
        }
        self.p()
    }

    pub unsafe fn add_field(
        &self,
        object: Ptr<Node>,
        index_range: IndexRange,
        info: LoadEliminationFieldInfo,
        zone: Ptr<Zone>,
    ) -> Ptr<Self> {
        let that = zone.make_with_args(self.p());
        let is_const = info.const_field_info.is_const();
        let fields: Ptr<array<Ptr<AbstractField>, 32>> = if is_const { that.const_fields.p() } else { that.fields.p() };
        let begin = index_range.begin();
        let end = index_range.end();
        while begin.ne(end) {
            let index = begin.deref();
            let count_before: i32 = if !(*fields.index_mut(index as usize)).is_null() {
                (*fields.index_mut(index as usize)).count()
            } else {
                0
            };
            if !(*fields.index_mut(index as usize)).is_null() {
                *fields.index_mut(index as usize).m() =
                    (*fields.index_mut(index as usize)).extend(object, info, zone, that.fields_count);
            } else {
                *fields.index_mut(index as usize).m() = zone.make_abstract_field_node(object, info, zone);
            }
            let added = (*fields.index_mut(index as usize)).count().wrapping_sub(count_before);
            if is_const {
                that.m().const_fields_count = that.const_fields_count.wrapping_add(added);
            }
            that.m().fields_count = that.fields_count.wrapping_add(added);
            begin.inc();
        }
        that
    }

    pub unsafe fn kill_const_field(&self, object: Ptr<Node>, index_range: IndexRange, zone: Ptr<Zone>) -> Ptr<Self> {
        rt::local!(alias_info = AliasStateInfo::construct(self.p(), object));
        let mut that: Ptr<Self> = Ptr::null();
        let begin = index_range.begin();
        let end = index_range.end();
        while begin.ne(end) {
            let index = begin.deref();
            let mut this_field = *self.const_fields.index(index as usize);
            if !this_field.is_null() {
                this_field = this_field.kill_const(object, zone);
                if *self.const_fields.index(index as usize) != this_field {
                    if that.is_null() {
                        that = zone.make_with_args(self.p());
                    }
                    *that.const_fields.index_mut(index as usize).m() = this_field;
                    let removed = (*self.const_fields.index(index as usize))
                        .count()
                        .wrapping_sub((*that.const_fields.index_mut(index as usize)).count());
                    that.m().const_fields_count = that.const_fields_count.wrapping_sub(removed);
                    that.m().fields_count = that.fields_count.wrapping_sub(removed);
                }
            }
            begin.inc();
        }
        if !that.is_null() { that } else { self.p() }
    }

    pub unsafe fn kill_field(
        &self,
        object: Ptr<Node>,
        index_range: IndexRange,
        name: MaybeHandle<Name>,
        zone: Ptr<Zone>,
    ) -> Ptr<Self> {
        rt::local!(alias_info = AliasStateInfo::construct(self.p(), object));
        self.kill_field_alias_state_info(alias_info, index_range, name, zone)
    }

    pub unsafe fn kill_field_alias_state_info(
        &self,
        alias_info: Ptr<AliasStateInfo>,
        index_range: IndexRange,
        name: MaybeHandle<Name>,
        zone: Ptr<Zone>,
    ) -> Ptr<Self> {
        let mut that: Ptr<Self> = Ptr::null();
        let begin = index_range.begin();
        let end = index_range.end();
        while begin.ne(end) {
            let index = begin.deref();
            let mut this_field = *self.fields.index(index as usize);
            if !this_field.is_null() {
                this_field = this_field.kill(alias_info, name, zone);
                if *self.fields.index(index as usize) != this_field {
                    if that.is_null() {
                        that = zone.make_with_args(self.p());
                    }
                    *that.fields.index_mut(index as usize).m() = this_field;
                    let removed = (*self.fields.index(index as usize))
                        .count()
                        .wrapping_sub((*that.fields.index_mut(index as usize)).count());
                    that.m().fields_count = that.fields_count.wrapping_sub(removed);
                }
            }
            begin.inc();
        }
        if !that.is_null() { that } else { self.p() }
    }

    pub unsafe fn kill_fields(&self, object: Ptr<Node>, name: MaybeHandle<Name>, zone: Ptr<Zone>) -> Ptr<Self> {
        rt::local!(alias_info = AliasStateInfo::construct(self.p(), object));
        let mut i: usize = 0;
        loop {
            if i == self.fields.size_2() {
                return self.p();
            }
            let this_field = *self.fields.index(i);
            if !this_field.is_null() {
                let that_field = this_field.kill(alias_info, name, zone);
                if that_field != this_field {
                    let that = zone.make_with_args(self.p());
                    *that.fields.index_mut(i).m() = that_field;
                    while {
                        i = i.wrapping_add(1);
                        i
                    } < self.fields.size_2()
                    {
                        if !(*self.fields.index(i)).is_null() {
                            *that.fields.index_mut(i).m() = (*self.fields.index(i)).kill(alias_info, name, zone);
                            let removed =
                                (*self.fields.index(i)).count().wrapping_sub((*that.fields.index_mut(i)).count());
                            that.m().fields_count = that.fields_count.wrapping_sub(removed);
                        }
                    }
                    return that;
                }
            }
            i = i.wrapping_add(1);
        }
    }

    pub unsafe fn kill_all(&self, zone: Ptr<Zone>) -> Ptr<Self> {
        // Kill everything except for const fields
        let mut i: usize = 0;
        while i < self.const_fields.size_2() {
            if !(*self.const_fields.index(i)).is_null() {
                let that = zone.make_abstract_state();
                that.m().const_fields = self.const_fields;
                that.m().const_fields_count = self.const_fields_count;
                that.m().fields_count = self.const_fields_count;
                return that;
            }
            i += 1;
        }
        LoadElimination::empty_state()
    }

    pub unsafe fn lookup_field(
        &self,
        object: Ptr<Node>,
        index_range: IndexRange,
        const_field_info: ConstFieldInfo,
    ) -> Ptr<LoadEliminationFieldInfo> {
        // Check if all the indices in {index_range} contain identical information.
        // If not, a partially overlapping access has invalidated part of the value.
        let mut result = optional_2::<Ptr<LoadEliminationFieldInfo>>::new();
        let begin = index_range.begin();
        let end = index_range.end();
        while begin.ne(end) {
            let index = begin.deref();
            let mut info: Ptr<LoadEliminationFieldInfo> = Ptr::null();
            if const_field_info.is_const() {
                let this_field = *self.const_fields.index(index as usize);
                if !this_field.is_null() {
                    info = this_field.lookup(object);
                }
                if !(!info.is_null() && eq(info.const_field_info.p(), const_field_info.p())) {
                    return Ptr::null();
                }
            } else {
                let this_field = *self.fields.index(index as usize);
                if !this_field.is_null() {
                    info = this_field.lookup(object);
                }
                if info.is_null() {
                    return Ptr::null();
                }
            }
            if !result.has_value() {
                result = optional_2::from_value_2(info);
            } else if (**result.deref_mut()).ne(info) {
                // We detected inconsistent information for a field here.
                // This can happen when incomplete alias information makes an unrelated
                // write invalidate part of a field and then we re-combine this partial
                // information.
                // This is probably OK, but since it's rare, we better bail out here.
                return Ptr::null();
            }
            begin.inc();
        }
        *result.deref_mut()
    }
}

impl AliasStateInfo {
    pub unsafe fn may_alias(&self, other: Ptr<Node>) -> bool {
        // If {object} is being initialized right here (indicated by {object} being
        // an Allocate node instead of a finish_region node), we know that {other}
        // can only alias with {object} if they refer to exactly the same node.
        if matches!(self.object.opcode(), IrOpcodeValue::Allocate) {
            return self.object == other;
        }
        // Decide aliasing based on the node kinds.
        if !may_alias(self.object, other) {
            return false;
        }
        // Decide aliasing based on maps (if available). An object has one map at a
        // time.
        let mut other_maps = ZoneCompactSet::<MapRef>::new();
        !self.has_maps
            || !self.state.lookup_maps(other, other_maps.p())
            || !are_disjoint(self.object_maps.p(), other_maps.p())
    }
}

impl LoadEliminationAbstractState {
    pub unsafe fn print(&self) {
        if !self.maps.is_null() {
            printf(c"   maps:\n".p(), rt::va!());
            self.maps.print();
        }
        if !self.elements.is_null() {
            printf(c"   elements:\n".p(), rt::va!());
            self.elements.print();
        }
        let mut i: usize = 0;
        while i < self.fields.size_2() {
            let field = *self.fields.index(i);
            if !field.is_null() {
                printf(c"   field %zu:\n".p(), rt::va!(i));
                field.print();
            }
            i += 1;
        }
        let mut i: usize = 0;
        while i < self.const_fields.size_2() {
            let const_field = *self.const_fields.index(i);
            if !const_field.is_null() {
                printf(c"   const field %zu:\n".p(), rt::va!(i));
                const_field.print();
            }
            i += 1;
        }
    }
}

impl AbstractStateForEffectNodes {
    pub unsafe fn get(&self, node: Ptr<Node>) -> Ptr<LoadEliminationAbstractState> {
        let id = node.id() as usize;
        if id < self.info_for_node.size() {
            return *self.info_for_node.index(id);
        }
        Ptr::null()
    }

    pub unsafe fn set(&self, node: Ptr<Node>, state: Ptr<LoadEliminationAbstractState>) {
        let id = node.id() as usize;
        if id >= self.info_for_node.size() {
            self.info_for_node.resize_with_value(id + 1, Ptr::to(&mut Ptr::null()));
        }
        *self.info_for_node.index_mut(id).m() = state;
    }
}

impl LoadElimination {
    pub unsafe fn reduce_map_guard(&self, node: Ptr<Node>) -> Reduction {
        let maps = map_guard_maps_of(node.op());
        let object = NodeProperties::get_value_input(node, 0);
        let effect = NodeProperties::get_effect_input(node, 0);
        let mut state = self.node_states.get(effect);
        if state.is_null() {
            return Reducer::no_change();
        }
        let mut object_maps = ZoneCompactSet::<MapRef>::new();
        if state.lookup_maps(object, object_maps.p()) {
            if maps.contains::<ObjectData>(object_maps) {
                return AdvancedReducer::replace(effect);
            }
            // TODO(turbofan): Compute the intersection.
        }
        state = state.set_maps(object, *maps, self.zone());
        self.update_state(node, state)
    }

    pub unsafe fn reduce_check_maps(&self, node: Ptr<Node>) -> Reduction {
        let p = check_maps_parameters_of(node.op());
        let maps = p.maps();
        let object = NodeProperties::get_value_input(node, 0);
        let effect = NodeProperties::get_effect_input(node, 0);
        let mut state = self.node_states.get(effect);
        if state.is_null() {
            return Reducer::no_change();
        }
        let mut object_maps = ZoneCompactSet::<MapRef>::new();
        if state.lookup_maps(object, object_maps.p()) {
            if maps.contains::<ObjectData>(object_maps) {
                return AdvancedReducer::replace(effect);
            }
            // TODO(turbofan): Compute the intersection.
        }
        if bitand_3(
            p.flags(),
            bitor_check_maps_flag(CheckMapsFlag::TryMigrateInstance, CheckMapsFlag::TryMigrateInstanceAndDeopt),
        )
        .to_mask_type()
            != 0
        {
            state = state.kill_fields(object, MaybeHandle::new(), self.zone());
            state = state.kill_const_field(
                object,
                IndexRange::with_begin(0, Self::MAX_TRACKED_FIELDS_PER_OBJECT as i32),
                self.zone(),
            );
        }
        state = state.set_maps(object, *maps, self.zone());
        self.update_state(node, state)
    }

    pub unsafe fn reduce_compare_maps(&self, node: Ptr<Node>) -> Reduction {
        let maps = compare_maps_parameters_of(node.op());
        let object = NodeProperties::get_value_input(node, 0);
        let effect = NodeProperties::get_effect_input(node, 0);
        let state = self.node_states.get(effect);
        if state.is_null() {
            return Reducer::no_change();
        }
        let mut object_maps = ZoneCompactSet::<MapRef>::new();
        if state.lookup_maps(object, object_maps.p()) {
            if maps.contains::<ObjectData>(object_maps) {
                let value = self.jsgraph().true_constant().to_node_ptr();
                self.replace_with_value(node, value, effect, Ptr::null());
                return AdvancedReducer::replace(value);
            }
            if are_disjoint(maps, object_maps.p()) {
                let value = self.jsgraph().false_constant().to_node_ptr();
                self.replace_with_value(node, value, effect, Ptr::null());
                return AdvancedReducer::replace(value);
            }
            // TODO(turbofan): Compute the intersection.
        }
        self.update_state(node, state)
    }

    pub unsafe fn reduce_ensure_writable_fast_elements(&self, node: Ptr<Node>) -> Reduction {
        let object = NodeProperties::get_value_input(node, 0);
        let elements = NodeProperties::get_value_input(node, 1);
        let effect = NodeProperties::get_effect_input(node, 0);
        let mut state = self.node_states.get(effect);
        if state.is_null() {
            return Reducer::no_change();
        }
        // Check if the {elements} already have the fixed array map.
        let mut elements_maps = ZoneCompactSet::<MapRef>::new();
        let fixed_array_maps = ZoneCompactSet::<MapRef>::with_handle(self.broker().fixed_array_map());
        if state.lookup_maps(elements, elements_maps.p()) && fixed_array_maps.contains::<ObjectData>(elements_maps) {
            self.replace_with_value(node, elements, effect, Ptr::null());
            return AdvancedReducer::replace(elements);
        }
        // We know that the resulting elements have the fixed array map.
        state = state.set_maps(node, fixed_array_maps, self.zone());
        // Kill the previous elements on {object}.
        state = state.kill_field(
            object,
            Self::field_index_of_i32(offset_of!(JSObject, elements) as i32, TAGGED_SIZE),
            MaybeHandle::new(),
            self.zone(),
        );
        // Add the new elements on {object}.
        state = state.add_field(
            object,
            Self::field_index_of_i32(offset_of!(JSObject, elements) as i32, TAGGED_SIZE),
            LoadEliminationFieldInfo::with_value(
                node,
                MachineRepresentation::TaggedPointer,
                MaybeHandle::new(),
                ConstFieldInfo::none(),
            ),
            self.zone(),
        );
        self.update_state(node, state)
    }

    pub unsafe fn reduce_maybe_grow_fast_elements(&self, node: Ptr<Node>) -> Reduction {
        let params = *grow_fast_elements_parameters_of(node.op());
        let object = NodeProperties::get_value_input(node, 0);
        let effect = NodeProperties::get_effect_input(node, 0);
        let mut state = self.node_states.get(effect);
        if state.is_null() {
            return Reducer::no_change();
        }
        if matches!(params.mode(), GrowFastElementsMode::DoubleElements) {
            // We know that the resulting elements have the fixed double array map.
            state = state.set_maps(
                node,
                ZoneCompactSet::<MapRef>::with_handle(self.broker().fixed_double_array_map()),
                self.zone(),
            );
        } else {
            // We know that the resulting elements have the fixed array map or the COW
            // version thereof (if we didn't grow and it was already COW before).
            let fixed_array_maps = ZoneCompactSet::<MapRef>::with_handles(
                initializer_list::of(&[self.broker().fixed_array_map(), self.broker().fixed_cow_array_map()]),
                self.zone(),
            );
            state = state.set_maps(node, fixed_array_maps, self.zone());
        }
        // Kill the previous elements on {object}.
        state = state.kill_field(
            object,
            Self::field_index_of_i32(offset_of!(JSObject, elements) as i32, TAGGED_SIZE),
            MaybeHandle::new(),
            self.zone(),
        );
        // Add the new elements on {object}.
        state = state.add_field(
            object,
            Self::field_index_of_i32(offset_of!(JSObject, elements) as i32, TAGGED_SIZE),
            LoadEliminationFieldInfo::with_value(
                node,
                MachineRepresentation::TaggedPointer,
                MaybeHandle::new(),
                ConstFieldInfo::none(),
            ),
            self.zone(),
        );
        self.update_state(node, state)
    }

    pub unsafe fn reduce_transition_elements_kind(&self, node: Ptr<Node>) -> Reduction {
        let transition = *elements_transition_of(node.op());
        let object = NodeProperties::get_value_input(node, 0);
        let source_map = transition.source();
        let target_map = transition.target();
        let effect = NodeProperties::get_effect_input(node, 0);
        let mut state = self.node_states.get(effect);
        if state.is_null() {
            return Reducer::no_change();
        }
        match transition.mode() {
            ElementsTransitionMode::FastTransition => {}
            ElementsTransitionMode::SlowTransition => {
                // Kill the elements as well.
                let alias_info = AliasStateInfo::new(state, object, source_map);
                state = state.kill_field_alias_state_info(
                    alias_info.p(),
                    Self::field_index_of_i32(offset_of!(JSObject, elements) as i32, TAGGED_SIZE),
                    MaybeHandle::new(),
                    self.zone(),
                );
            }
        }
        let mut object_maps = ZoneCompactSet::<MapRef>::new();
        if state.lookup_maps(object, object_maps.p()) {
            if ZoneCompactSet::<MapRef>::with_handle(target_map).contains::<ObjectData>(object_maps) {
                // The {object} already has the {target_map}, so this TransitionElements
                // {node} is fully redundant (independent of what {source_map} is).
                return AdvancedReducer::replace(effect);
            }
            let a = ZoneCompactSet::<MapRef>::with_handle(source_map);
            if object_maps.contains::<ObjectData>(a) {
                object_maps.remove::<ZoneCompactSetTraitsMapRef, ObjectData>(source_map, self.zone());
                object_maps.insert::<ZoneCompactSetTraitsMapRef, ObjectData>(target_map, self.zone());
                let alias_info = AliasStateInfo::new(state, object, source_map);
                state = state.kill_maps(alias_info.p(), self.zone());
                state = state.set_maps(object, object_maps, self.zone());
            }
        } else {
            let alias_info = AliasStateInfo::new(state, object, source_map);
            state = state.kill_maps(alias_info.p(), self.zone());
        }
        self.update_state(node, state)
    }

    pub unsafe fn reduce_transition_elements_kind_or_check_map(&self, node: Ptr<Node>) -> Reduction {
        let transition = *elements_transition_with_multiple_sources_of(node.op());
        let object = NodeProperties::get_value_input(node, 0);
        let source_maps = transition.sources();
        let target_map = transition.target();
        let effect = NodeProperties::get_effect_input(node, 0);
        let mut state = self.node_states.get(effect);
        if state.is_null() {
            return Reducer::no_change();
        }
        let begin = source_maps.begin();
        let end = source_maps.end();
        while begin.ne(end) {
            let source_map = begin.deref();
            if !is_simple_map_change_transition(source_map.elements_kind(), target_map.elements_kind()) {
                // Kill the elements as well.
                let alias_info = AliasStateInfo::new(state, object, source_map);
                state = state.kill_field_alias_state_info(
                    alias_info.p(),
                    Self::field_index_of_i32(offset_of!(JSObject, elements) as i32, TAGGED_SIZE),
                    MaybeHandle::new(),
                    self.zone(),
                );
            }
            begin.inc();
        }
        let mut object_maps = ZoneCompactSet::<MapRef>::new();
        if state.lookup_maps(object, object_maps.p()) {
            if ZoneCompactSet::<MapRef>::with_handle(target_map).contains::<ObjectData>(object_maps) {
                // The {object} already has the {target_map}, so this TransitionElements
                // {node} is fully redundant (independent of what {source_map} is).
                return AdvancedReducer::replace(effect);
            }
            let begin_2 = source_maps.begin();
            let end_2 = source_maps.end();
            while begin_2.ne(end_2) {
                let source_map = begin_2.deref();
                let a = ZoneCompactSet::<MapRef>::with_handle(source_map);
                if object_maps.contains::<ObjectData>(a) {
                    object_maps.remove::<ZoneCompactSetTraitsMapRef, ObjectData>(source_map, self.zone());
                    object_maps.insert::<ZoneCompactSetTraitsMapRef, ObjectData>(target_map, self.zone());
                    let alias_info = AliasStateInfo::new(state, object, source_map);
                    state = state.kill_maps(alias_info.p(), self.zone());
                    state = state.set_maps(object, object_maps, self.zone());
                }
                begin_2.inc();
            }
        } else {
            let begin_2 = source_maps.begin();
            let end_2 = source_maps.end();
            while begin_2.ne(end_2) {
                let source_map = begin_2.deref();
                let alias_info = AliasStateInfo::new(state, object, source_map);
                state = state.kill_maps(alias_info.p(), self.zone());
                begin_2.inc();
            }
        }
        state = state.set_maps(object, ZoneCompactSet::<MapRef>::with_handle(target_map), self.zone());
        self.update_state(node, state)
    }

    pub unsafe fn reduce_transition_and_store_element(&self, node: Ptr<Node>) -> Reduction {
        let object = NodeProperties::get_value_input(node, 0);
        let double_map = double_map_parameter_of(node.op());
        let fast_map = fast_map_parameter_of(node.op());
        let effect = NodeProperties::get_effect_input(node, 0);
        let mut state = self.node_states.get(effect);
        if state.is_null() {
            return Reducer::no_change();
        }
        // We need to add the double and fast maps to the set of possible maps for
        // this object, because we don't know which of those we'll transition to.
        // Additionally, we should kill all alias information.
        let mut object_maps = ZoneCompactSet::<MapRef>::new();
        if state.lookup_maps(object, object_maps.p()) {
            object_maps.insert::<ZoneCompactSetTraitsMapRef, ObjectData>(double_map, self.zone());
            object_maps.insert::<ZoneCompactSetTraitsMapRef, ObjectData>(fast_map, self.zone());
            state = state.kill_maps_node(object, self.zone());
            state = state.set_maps(object, object_maps, self.zone());
        }
        // Kill the elements as well.
        state = state.kill_field(
            object,
            Self::field_index_of_i32(offset_of!(JSObject, elements) as i32, TAGGED_SIZE),
            MaybeHandle::new(),
            self.zone(),
        );
        self.update_state(node, state)
    }

    pub unsafe fn reduce_load_field(&self, node: Ptr<Node>, access: Ptr<FieldAccess>) -> Reduction {
        let object = NodeProperties::get_value_input(node, 0);
        let mut effect = NodeProperties::get_effect_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        let mut state = self.node_states.get(effect);
        if state.is_null() {
            return Reducer::no_change();
        }
        if access.offset as usize == offset_of!(HeapObject, map)
            && matches!(access.base_is_tagged, BaseTaggedness::TaggedBase)
        {
            rt::dcheck!(is_any_tagged(access.machine_type.representation()));
            let mut object_maps = ZoneCompactSet::<MapRef>::new();
            if state.lookup_maps(object, object_maps.p()) && object_maps.size() == 1 {
                let value = self.jsgraph().heap_constant_no_hole(Handle_2::from_handle(object_maps.index(0).object()));
                NodeProperties::set_type(value, Type::other_internal());
                self.replace_with_value(node, value, effect, Ptr::null());
                return AdvancedReducer::replace(value);
            }
        } else {
            let field_index = Self::field_index_of(access);
            if field_index.ne(IndexRange::invalid()) {
                let representation = access.machine_type.representation();
                let mut lookup_result = state.lookup_field(object, field_index, access.const_field_info);
                if lookup_result.is_null() && access.const_field_info.is_const() {
                    // If the access is const and we didn't find anything, also try to look
                    // up information from mutable stores
                    lookup_result = state.lookup_field(object, field_index, ConstFieldInfo::none());
                }
                if !lookup_result.is_null() {
                    // Make sure we don't reuse values that were recorded with a different
                    // representation or resurrect dead {replacement} nodes.
                    let mut replacement = lookup_result.value;
                    if is_compatible(representation, lookup_result.representation) && !replacement.is_dead() {
                        // Introduce a type_guard if the type of the {replacement} node is not
                        // a subtype of the original {node}'s type.
                        if !NodeProperties::get_type(replacement).is(NodeProperties::get_type(node)) {
                            let replacement_type = Type::intersect(
                                NodeProperties::get_type(node),
                                NodeProperties::get_type(replacement),
                                self.graph().zone(),
                            );
                            effect = self.graph().new_node_with_3_nodes(
                                self.common().type_guard(replacement_type),
                                replacement,
                                effect,
                                control,
                            );
                            replacement = effect;
                            NodeProperties::set_type(replacement, replacement_type);
                        }
                        self.replace_with_value(node, replacement, effect, Ptr::null());
                        return AdvancedReducer::replace(replacement);
                    }
                }
                let info =
                    LoadEliminationFieldInfo::with_value(node, representation, access.name, access.const_field_info);
                state = state.add_field(object, field_index, info, self.zone());
            }
        }
        if access.map.has_value() {
            state = state.set_maps(node, ZoneCompactSet::<MapRef>::with_handle(access.map.deref()), self.zone());
        }
        self.update_state(node, state)
    }

    pub unsafe fn reduce_store_field(&self, node: Ptr<Node>, access: Ptr<FieldAccess>) -> Reduction {
        let object = NodeProperties::get_value_input(node, 0);
        let new_value = NodeProperties::get_value_input(node, 1);
        let effect = NodeProperties::get_effect_input(node, 0);
        let mut state = self.node_states.get(effect);
        if state.is_null() {
            return Reducer::no_change();
        }
        if access.offset as usize == offset_of!(HeapObject, map)
            && matches!(access.base_is_tagged, BaseTaggedness::TaggedBase)
        {
            rt::dcheck!(is_any_tagged(access.machine_type.representation()));
            // Kill all potential knowledge about the {object}s map.
            state = state.kill_maps_node(object, self.zone());
            let new_value_type = NodeProperties::get_type(new_value);
            if new_value_type.is_heap_constant() {
                // Record the new {object} map information.
                let object_maps =
                    ZoneCompactSet::<MapRef>::with_handle(new_value_type.as_heap_constant().ref_().as_map());
                state = state.set_maps(object, object_maps, self.zone());
            }
        } else {
            let field_index = Self::field_index_of(access);
            if field_index.ne(IndexRange::invalid()) {
                let is_const_store = access.const_field_info.is_const();
                let representation = access.machine_type.representation();
                let lookup_result = state.lookup_field(object, field_index, access.const_field_info);
                if !lookup_result.is_null() {
                    // At runtime, we should never encounter
                    // - any store replacing existing info with a different, incompatible
                    //   representation, nor
                    // - two consecutive const stores, unless the latter is a store into
                    //   a literal.
                    // However, we may see such code statically, so we guard against
                    // executing it by emitting Unreachable.
                    // TODO(gsps): Re-enable the double const store check even for
                    //   non-debug builds once we have identified other FieldAccesses
                    //   that should be marked mutable instead of const
                    //   (cf. JSCreateLowering::AllocateFastLiteral).
                    let incompatible_representation =
                        !lookup_result.name.is_null() && !is_compatible(representation, lookup_result.representation);
                    let illegal_double_const_store = is_const_store && !access.is_store_in_literal;
                    if incompatible_representation || illegal_double_const_store {
                        let control = NodeProperties::get_control_input(node, 0);
                        let unreachable =
                            self.graph().new_node_with_2_nodes(self.common().unreachable(), effect, control);
                        return AdvancedReducer::replace(unreachable);
                    }
                    if lookup_result.value == new_value {
                        // This store is fully redundant.
                        return AdvancedReducer::replace(effect);
                    }
                }
                // Kill all potentially aliasing fields and record the new value.
                let mut new_info = LoadEliminationFieldInfo::with_value(
                    new_value,
                    representation,
                    access.name,
                    access.const_field_info,
                );
                if is_const_store && access.is_store_in_literal {
                    // We only kill const information when there is a chance that we
                    // previously stored information about the given const field (namely,
                    // when we observe const stores to literals).
                    state = state.kill_const_field(object, field_index, self.zone());
                }
                state = state.kill_field(object, field_index, access.name, self.zone());
                state = state.add_field(object, field_index, new_info, self.zone());
                if is_const_store {
                    // For const stores, we track information in both the const and the
                    // mutable world to guard against field accesses that should have
                    // been marked const, but were not.
                    new_info.const_field_info = ConstFieldInfo::none();
                    state = state.add_field(object, field_index, new_info, self.zone());
                }
            } else {
                // Unsupported store_field operator.
                state = state.kill_fields(object, access.name, self.zone());
            }
        }
        self.update_state(node, state)
    }

    pub unsafe fn reduce_load_element(&self, node: Ptr<Node>) -> Reduction {
        let object = NodeProperties::get_value_input(node, 0);
        let index = NodeProperties::get_value_input(node, 1);
        let effect = NodeProperties::get_effect_input(node, 0);
        let mut state = self.node_states.get(effect);
        if state.is_null() {
            return Reducer::no_change();
        }
        // Only handle loads that do not require truncations.
        let access = element_access_of(node.op());
        match access.machine_type.representation() {
            MachineRepresentation::None
            | MachineRepresentation::Bit
            | MachineRepresentation::Word8
            | MachineRepresentation::Word16
            | MachineRepresentation::Word32
            | MachineRepresentation::Word64
            | MachineRepresentation::Float16RawBits
            | MachineRepresentation::Float16
            | MachineRepresentation::Float32
            | MachineRepresentation::CompressedPointer
            | MachineRepresentation::Compressed
            | MachineRepresentation::ProtectedPointer
            | MachineRepresentation::TrustedPointer
            | MachineRepresentation::SandboxedPointer => {
                // TODO(turbofan): Add support for doing the truncations.
            }
            MachineRepresentation::Float64
            | MachineRepresentation::Simd128
            | MachineRepresentation::Simd256
            | MachineRepresentation::TaggedSigned
            | MachineRepresentation::TaggedPointer
            | MachineRepresentation::Tagged
            | MachineRepresentation::MapWord => {
                let replacement = state.lookup_element(object, index, access.machine_type.representation());
                if !replacement.is_null() {
                    // Make sure we don't resurrect dead {replacement} nodes.
                    // Skip lowering if the type of the {replacement} node is not a subtype
                    // of the original {node}'s type.
                    // TODO(turbofan): We should insert a {TypeGuard} for the intersection
                    // of these two types here once we properly handle {Type::None}
                    // everywhere.
                    if !replacement.is_dead()
                        && NodeProperties::get_type(replacement).is(NodeProperties::get_type(node))
                    {
                        self.replace_with_value(node, replacement, effect, Ptr::null());
                        return AdvancedReducer::replace(replacement);
                    }
                }
                state = state.add_element(object, index, node, access.machine_type.representation(), self.zone());
                return self.update_state(node, state);
            }
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_store_element(&self, node: Ptr<Node>) -> Reduction {
        let access = element_access_of(node.op());
        let object = NodeProperties::get_value_input(node, 0);
        let index = NodeProperties::get_value_input(node, 1);
        let new_value = NodeProperties::get_value_input(node, 2);
        let effect = NodeProperties::get_effect_input(node, 0);
        let mut state = self.node_states.get(effect);
        if state.is_null() {
            return Reducer::no_change();
        }
        let old_value = state.lookup_element(object, index, access.machine_type.representation());
        if old_value == new_value {
            // This store is fully redundant.
            return AdvancedReducer::replace(effect);
        }
        // Kill all potentially aliasing elements.
        state = state.kill_element(object, index, access.machine_type.representation(), self.zone());
        // Only record the new value if the store doesn't have an implicit truncation.
        match access.machine_type.representation() {
            MachineRepresentation::None
            | MachineRepresentation::Bit
            | MachineRepresentation::Word8
            | MachineRepresentation::Word16
            | MachineRepresentation::Word32
            | MachineRepresentation::Word64
            | MachineRepresentation::Float16RawBits
            | MachineRepresentation::Float16
            | MachineRepresentation::Float32
            | MachineRepresentation::CompressedPointer
            | MachineRepresentation::Compressed
            | MachineRepresentation::SandboxedPointer
            | MachineRepresentation::ProtectedPointer
            | MachineRepresentation::TrustedPointer => {
                // TODO(turbofan): Add support for doing the truncations.
            }
            MachineRepresentation::Float64
            | MachineRepresentation::Simd128
            | MachineRepresentation::Simd256
            | MachineRepresentation::TaggedSigned
            | MachineRepresentation::TaggedPointer
            | MachineRepresentation::Tagged
            | MachineRepresentation::MapWord => {
                state = state.add_element(object, index, new_value, access.machine_type.representation(), self.zone());
            }
        }
        self.update_state(node, state)
    }

    pub unsafe fn reduce_store_typed_element(&self, node: Ptr<Node>) -> Reduction {
        let effect = NodeProperties::get_effect_input(node, 0);
        let state = self.node_states.get(effect);
        if state.is_null() {
            return Reducer::no_change();
        }
        self.update_state(node, state)
    }

    pub unsafe fn update_state_for_phi(
        &self,
        state: Ptr<LoadEliminationAbstractState>,
        effect_phi: Ptr<Node>,
        phi: Ptr<Node>,
    ) -> Ptr<LoadEliminationAbstractState> {
        let predecessor_count = phi.input_count().wrapping_sub(1);
        // The maps of the phi are the union of the maps of its inputs, as in
        // AbstractMaps::Merge.
        let mut input_state = self.node_states.get(NodeProperties::get_effect_input(effect_phi, 0));
        let mut object_maps = ZoneCompactSet::<MapRef>::new();
        if !input_state.lookup_maps(phi.input_at(0), object_maps.p()) {
            return state;
        }
        for i in 1..predecessor_count {
            input_state = self.node_states.get(NodeProperties::get_effect_input(effect_phi, i));
            let mut input_maps = ZoneCompactSet::<MapRef>::new();
            if !input_state.lookup_maps(phi.input_at(i), input_maps.p()) {
                return state;
            }
            if !Self::merge_maps(object_maps.p(), input_maps.p(), self.zone()) {
                return state;
            }
        }
        state.set_maps(phi, object_maps, self.zone())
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
        // Make a copy of the first input's state and merge with the state
        // from other inputs.
        let state = self.zone().make_with_args(state0);
        for i in 1..input_count {
            let input = NodeProperties::get_effect_input(node, i);
            state.merge(self.node_states.get(input), self.zone());
        }
        // For each phi, try to compute the new state for the phi from
        // the inputs.
        let mut state_with_phis = state;
        let range = control.uses();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let use_ = begin.deref();
            if matches!(use_.opcode(), IrOpcodeValue::Phi) {
                state_with_phis = self.update_state_for_phi(state_with_phis, node, use_);
            }
            begin.inc();
        }
        self.update_state(node, state_with_phis)
    }

    pub unsafe fn reduce_start(&self, node: Ptr<Node>) -> Reduction { self.update_state(node, Self::empty_state()) }

    pub unsafe fn reduce_other_node(&self, node: Ptr<Node>) -> Reduction {
        if node.op().effect_input_count() == 1 {
            if node.op().effect_output_count() == 1 {
                let effect = NodeProperties::get_effect_input(node, 0);
                let mut state = self.node_states.get(effect);
                // If we do not know anything about the predecessor, do not propagate
                // just yet because we will have to recompute anyway once we compute
                // the predecessor.
                if state.is_null() {
                    return Reducer::no_change();
                }
                // Check if this {node} has some uncontrolled side effects.
                if !node.op().has_property(OperatorProperty::NoWrite) {
                    state = state.kill_all(self.zone());
                }
                return self.update_state(node, state);
            } else {
                // Effect terminators should be handled specially.
                return Reducer::no_change();
            }
        }
        rt::dcheck!(0 == node.op().effect_input_count());
        rt::dcheck!(0 == node.op().effect_output_count());
        Reducer::no_change()
    }

    pub unsafe fn update_state(&self, node: Ptr<Node>, state: Ptr<LoadEliminationAbstractState>) -> Reduction {
        let original = self.node_states.get(node);
        // Only signal that the {node} has Changed, if the information about {state}
        // has changed wrt. the {original}.
        if state != original {
            if original.is_null() || !state.equals(original) {
                self.node_states.set(node, state);
                return Reducer::changed(node);
            }
        }
        Reducer::no_change()
    }

    pub unsafe fn compute_loop_state_for_store_field(
        &self,
        current: Ptr<Node>,
        mut state: Ptr<LoadEliminationAbstractState>,
        access: Ptr<FieldAccess>,
    ) -> Ptr<LoadEliminationAbstractState> {
        let object = NodeProperties::get_value_input(current, 0);
        if access.offset as usize == offset_of!(HeapObject, map) {
            // Invalidate what we know about the {object}s map.
            state = state.kill_maps_node(object, self.zone());
        } else {
            let field_index = Self::field_index_of(access);
            if field_index.eq(IndexRange::invalid()) {
                state = state.kill_fields(object, access.name, self.zone());
            } else {
                state = state.kill_field(object, field_index, access.name, self.zone());
            }
        }
        state
    }

    pub unsafe fn compute_loop_state(
        &self,
        node: Ptr<Node>,
        mut state: Ptr<LoadEliminationAbstractState>,
    ) -> Ptr<LoadEliminationAbstractState> {
        let control = NodeProperties::get_control_input(node, 0);
        // Allocate zone data structures in a temporary zone with a lifetime limited
        // to this function to avoid blowing up the size of the stage-global zone.
        rt::object!(temp_zone = Zone::construct(self.zone().allocator(), c"Temporary scoped zone".p()));
        let element_transitions_ = ZoneVector::<TransitionElementsKindInfo>::new(temp_zone);
        rt::scoped!(ZoneQueue<Ptr<Node>>, queue = ZoneQueue::<Ptr<Node>>::new(temp_zone));
        rt::object!(visited = NodeSet::construct(temp_zone));
        SetNodeZoneAllocator::insert_copy(&*visited, node.p());
        {
            let mut i: i32 = 1;
            while i < control.input_count() {
                queue.push(Ptr::to(&mut node.input_at(i)));
                i += 1;
            }
        }
        while !queue.empty() {
            let current = *queue.front();
            queue.pop();
            if tree::eq_tree_const_iterator(
                SetNodeZoneAllocator::find_mut(&*visited, current.p()),
                SetNodeZoneAllocator::end_mut(&*visited),
            ) {
                SetNodeZoneAllocator::insert_copy(&*visited, current.p());
                if !current.op().has_property(OperatorProperty::NoWrite) {
                    match current.opcode() {
                        IrOpcodeValue::EnsureWritableFastElements => {
                            let object = NodeProperties::get_value_input(current, 0);
                            state = state.kill_field(
                                object,
                                Self::field_index_of_i32(offset_of!(JSObject, elements) as i32, TAGGED_SIZE),
                                MaybeHandle::new(),
                                self.zone(),
                            );
                        }
                        IrOpcodeValue::MaybeGrowFastElements => {
                            let object = NodeProperties::get_value_input(current, 0);
                            state = state.kill_field(
                                object,
                                Self::field_index_of_i32(offset_of!(JSObject, elements) as i32, TAGGED_SIZE),
                                MaybeHandle::new(),
                                self.zone(),
                            );
                        }
                        IrOpcodeValue::TransitionElementsKind => {
                            let transition = *elements_transition_of(current.op());
                            let object = NodeProperties::get_value_input(current, 0);
                            let mut object_maps = ZoneCompactSet::<MapRef>::new();
                            if !state.lookup_maps(object, object_maps.p())
                                || !ZoneCompactSet::<MapRef>::with_handle(transition.target())
                                    .contains::<ObjectData>(object_maps)
                            {
                                element_transitions_
                                    .push_back(Ptr::to(&mut TransitionElementsKindInfo { transition, object }));
                            }
                        }
                        IrOpcodeValue::TransitionElementsKindOrCheckMap => {
                            let transition = *elements_transition_with_multiple_sources_of(current.op());
                            let object = NodeProperties::get_value_input(current, 0);
                            let mut object_maps = ZoneCompactSet::<MapRef>::new();
                            let target = transition.target();
                            if !state.lookup_maps(object, object_maps.p())
                                || !ZoneCompactSet::<MapRef>::with_handle(target).contains::<ObjectData>(object_maps)
                            {
                                let range = transition.sources();
                                let begin = range.begin();
                                let end = range.end();
                                while begin.ne(end) {
                                    let source = begin.deref();
                                    let mode: ElementsTransitionMode = if is_simple_map_change_transition(
                                        source.elements_kind(),
                                        target.elements_kind(),
                                    ) {
                                        ElementsTransitionMode::FastTransition
                                    } else {
                                        ElementsTransitionMode::SlowTransition
                                    };
                                    element_transitions_.push_back(Ptr::to(&mut TransitionElementsKindInfo {
                                        transition: ElementsTransition::new(mode, source, target),
                                        object,
                                    }));
                                    begin.inc();
                                }
                            }
                        }
                        IrOpcodeValue::TransitionAndStoreElement => {
                            let object = NodeProperties::get_value_input(current, 0);
                            // Invalidate what we know about the {object}s map.
                            state = state.kill_maps_node(object, self.zone());
                            // Kill the elements as well.
                            state = state.kill_field(
                                object,
                                Self::field_index_of_i32(offset_of!(JSObject, elements) as i32, TAGGED_SIZE),
                                MaybeHandle::new(),
                                self.zone(),
                            );
                        }
                        IrOpcodeValue::StoreField => {
                            let access = *field_access_of(current.op());
                            state = self.compute_loop_state_for_store_field(current, state, access.p());
                        }
                        IrOpcodeValue::StoreElement => {
                            let object = NodeProperties::get_value_input(current, 0);
                            let index = NodeProperties::get_value_input(current, 1);
                            state = state.kill_element(
                                object,
                                index,
                                element_access_of(current.op()).machine_type.representation(),
                                self.zone(),
                            );
                        }
                        IrOpcodeValue::CheckMaps => {
                            let p = check_maps_parameters_of(current.op());
                            if bitand_3(
                                p.flags(),
                                bitor_check_maps_flag(
                                    CheckMapsFlag::TryMigrateInstance,
                                    CheckMapsFlag::TryMigrateInstanceAndDeopt,
                                ),
                            )
                            .to_mask_type()
                                != 0
                            {
                                let object = NodeProperties::get_value_input(current, 0);
                                state = state.kill_fields(object, MaybeHandle::new(), self.zone());
                                state = state.kill_const_field(
                                    object,
                                    IndexRange::with_begin(0, Self::MAX_TRACKED_FIELDS_PER_OBJECT as i32),
                                    self.zone(),
                                );
                            }
                        }
                        IrOpcodeValue::StoreTypedElement => {
                            // Doesn't affect anything we track with the state currently.
                        }
                        _ => return state.kill_all(self.zone()),
                    }
                }
                let mut i: i32 = 0;
                while i < current.op().effect_input_count() {
                    queue.push(Ptr::to(&mut NodeProperties::get_effect_input(current, i)));
                    i += 1;
                }
            }
        }
        // Finally, we apply the element transitions. For each transition, we will try
        // to only invalidate information about nodes that can have the transition's
        // source map. The trouble is that an object can be transitioned by some other
        // transition to the source map. In that case, the other transition will
        // invalidate the information, so we are mostly fine.
        //
        // The only bad case is
        //
        //    mapA   ---fast--->   mapB   ---slow--->   mapC
        //
        // If we process the slow transition first on an object that has mapA, we will
        // ignore the transition because the object does not have its source map
        // (mapB). When we later process the fast transition, we invalidate the
        // object's map, but we keep the information about the object's elements. This
        // is wrong because the elements will be overwritten by the slow transition.
        //
        // Note that the slow-slow case is fine because either of the slow transition
        // will invalidate the elements field, so the processing order does not
        // matter.
        //
        // To handle the bad case properly, we first kill the maps using all
        // transitions. We kill the fields later when all the transitions are
        // already reflected in the map information.

        {
            for t in rt::each(element_transitions_.begin_mut(), element_transitions_.end_mut()) {
                let alias_info = AliasStateInfo::new(state, t.object, t.transition.source());
                state = state.kill_maps(alias_info.p(), self.zone());
            }
        }
        for t in rt::each(element_transitions_.begin_mut(), element_transitions_.end_mut()) {
            match t.transition.mode() {
                ElementsTransitionMode::FastTransition => {}
                ElementsTransitionMode::SlowTransition => {
                    let alias_info = AliasStateInfo::new(state, t.object, t.transition.source());
                    state = state.kill_field_alias_state_info(
                        alias_info.p(),
                        Self::field_index_of_i32(offset_of!(JSObject, elements) as i32, TAGGED_SIZE),
                        MaybeHandle::new(),
                        self.zone(),
                    );
                }
            }
        }
        state
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TransitionElementsKindInfo {
    pub transition: ElementsTransition,
    pub object: Ptr<Node>,
}

impl LoadElimination {
    pub unsafe fn field_index_of_i32(offset: i32, representation_size: i32) -> IndexRange {
        rt::dcheck!(is_aligned_i32_i32(offset, TAGGED_SIZE));
        let field_index = offset / TAGGED_SIZE - 1;
        rt::dcheck!(0 == representation_size % TAGGED_SIZE);
        IndexRange::with_begin(field_index, representation_size / TAGGED_SIZE)
    }

    pub unsafe fn field_index_of(access: Ptr<FieldAccess>) -> IndexRange {
        let rep = access.machine_type.representation();
        match rep {
            MachineRepresentation::None
            | MachineRepresentation::Bit
            | MachineRepresentation::Simd128
            | MachineRepresentation::Simd256
            | MachineRepresentation::Float16RawBits => {
                unreachable!();
            }
            MachineRepresentation::Word8
            | MachineRepresentation::Word16
            | MachineRepresentation::Float16
            | MachineRepresentation::Float32 => {
                // Currently untracked.
                return IndexRange::invalid();
            }
            MachineRepresentation::Float64
            | MachineRepresentation::Word32
            | MachineRepresentation::Word64
            | MachineRepresentation::TaggedSigned
            | MachineRepresentation::TaggedPointer
            | MachineRepresentation::Tagged
            | MachineRepresentation::MapWord
            | MachineRepresentation::CompressedPointer
            | MachineRepresentation::Compressed
            | MachineRepresentation::ProtectedPointer
            | MachineRepresentation::TrustedPointer
            | MachineRepresentation::SandboxedPointer => {}
        }
        let representation_size = element_size_in_bytes(rep);
        // We currently only track fields that are at least tagged pointer sized.
        // We assume that indirect pointers are tagged pointer sized if we see them
        // here since they should only ever be used in pointer compression
        // configurations.
        rt::dcheck!(!matches!(rep, MachineRepresentation::TrustedPointer) || representation_size == TAGGED_SIZE);
        if representation_size < TAGGED_SIZE {
            return IndexRange::invalid();
        }
        rt::dcheck!(0 == representation_size % TAGGED_SIZE);
        if !matches!(access.base_is_tagged, BaseTaggedness::TaggedBase) {
            // We currently only track tagged objects.
            return IndexRange::invalid();
        }
        Self::field_index_of_i32(access.offset, representation_size)
    }

    pub unsafe fn common(&self) -> Ptr<CommonOperatorBuilder> { self.jsgraph().common() }

    pub unsafe fn graph(&self) -> Ptr<TFGraph> { self.jsgraph().graph() }

    pub unsafe fn isolate(&self) -> Ptr<Isolate> { self.jsgraph().isolate() }

    pub unsafe fn factory(&self) -> Ptr<Factory> { self.jsgraph().factory() }
}
