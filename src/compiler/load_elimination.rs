// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/load-elimination.cc, src/compiler/load-elimination.h

use crate::experimental::redline::fast::scope::New;
use crate::imports::cout;
use crate::lib::tree;
use crate::lib::array::array;
use crate::lib::functional::LessVoid;
use crate::lib::initializer_list::initializer_list;
use crate::lib::map::{
    LazySynthThreeWayComparatorFieldInfo_2, LazySynthThreeWayComparatorMapRefZoneCompactSet, MapFieldInfo_2,
    MapMapRefZoneCompactSet, MapValueCompareFieldInfoVoid_2, MapValueCompareMapRefZoneCompactSetVoid,
    __map_const_iterator, eq_map, eq_tree_const_iterator, ne_tree_const_iterator,
};
use crate::lib::optional::optional;
use crate::lib::ostream::{basic_ostream, print_str};
use crate::lib::queue::QueueNodePtrZoneDeque;
use crate::lib::set::SetNodePtrZoneAllocator;
use crate::lib::tree::{
    TreeConstIteratorNodePtrValueTypeFieldInfo_2, TreeConstIteratorNodePtrValueTypeMapRef, TreeNodeFieldInfo_2,
    __tree_node,
};
use crate::lib::utility::{PairNodePtr, __lazy_synth_three_way_comparator, make_pair, make_pair_4, pair};
use crate::opaque::ValueTypeMapRefZoneCompactSet;
use crate::src::ast::ast_source_ranges;
use crate::src::base::flags::bitand;
use crate::src::base::logging::unreachable;
use crate::src::base::macros::arraysize;
use crate::src::codegen::machine_type::{
    MachineRepresentation, element_size_in_bytes, is_any_tagged, machine_repr_to_string,
};
use crate::src::common::globals::{HeapObjectReferenceType, TAGGED_SIZE};
use crate::src::compiler::common_operator::CommonOperatorBuilder;
use crate::src::compiler::globals::BaseTaggedness;
use crate::src::compiler::graph_reducer::{AdvancedReducer, AdvancedReducerEditor, Reducer, Reduction};
use crate::src::compiler::heap_refs::{MapRef, ObjectRef, OptionalRef, ne};
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::compiler::machine_graph::MachineGraph;
use crate::src::compiler::node::{Node, UsesConstIterator};
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::operator::{Operator, OperatorProperty};
use crate::src::compiler::simplified_operator::{
    CheckMapsFlag, CheckMapsParameters, ConstFieldInfo, ElementsTransition, ElementsTransitionMode,
    ElementsTransitionWithMultipleSources, FieldAccess, GrowFastElementsMode, GrowFastElementsParameters,
    bitor_check_maps_flag, check_maps_parameters_of, compare_maps_parameters_of, double_map_parameter_of,
    element_access_of, elements_transition_of, elements_transition_with_multiple_sources_of, eq, fast_map_parameter_of,
    field_access_of, grow_fast_elements_parameters_of, map_guard_maps_of,
};
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turbofan_types::{HeapConstantType, Type};
use crate::src::copies::lib::map;
use crate::src::copies::lib::ostream::endl;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::Handle;
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::heap::factory::Factory;
use crate::src::objects::elements_kind::is_simple_map_change_transition;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::objects::{Brief, print_brief};
use crate::src::utils::ostreams::StdoutStream;
use crate::src::utils::utils::print_f;
use crate::src::zone::zone_compact_set;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_compact_set::{ZoneCompactSet, ZoneCompactSetConstIterator};
use crate::src::zone::zone_containers::{
    ZoneMapFieldInfo_2, ZoneMapMapRefZoneCompactSet, ZoneQueue, ZoneSetNode, ZoneVector,
};
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadElimination {
    pub base: AdvancedReducer,
    pub broker: *mut JSHeapBroker,
    pub node_states: AbstractStateForEffectNodes,
    pub jsgraph: *mut JSGraph,
}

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
    pub object: *mut Node,
    pub index: *mut Node,
    pub value: *mut Node,
    pub representation: MachineRepresentation,
}

impl AbstractElementsElement {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            object: std::ptr::null_mut::<Node>(),
            index: std::ptr::null_mut::<Node>(),
            value: std::ptr::null_mut::<Node>(),
            representation: MachineRepresentation::None,
        }
    }

    #[inline]
    pub unsafe fn with_object(
        object: *mut Node,
        index: *mut Node,
        value: *mut Node,
        representation: MachineRepresentation,
    ) -> Self {
        Self { object, index, value, representation }
    }
}

impl AbstractElements {
    #[inline]
    pub unsafe fn construct(this: *mut Self, zone: *mut Zone) {
        rt::construct_array(
            &raw mut (*this).elements as *mut AbstractElementsElement,
            rt::len(&raw const (*this).elements),
            |e_1| *e_1 = AbstractElementsElement::new(),
        );
        (*this).next_index = 0;
        let mut i: usize = 0;
        while i < arraysize!((*this).elements) {
            *(&raw mut (*this).elements as *mut AbstractElementsElement).add(i) = AbstractElementsElement::new();
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn construct_with_object(
        this: *mut Self,
        object: *mut Node,
        index: *mut Node,
        value: *mut Node,
        representation: MachineRepresentation,
        zone: *mut Zone,
    ) {
        Self::construct(this, zone);
        *(&raw mut (*this).elements as *mut AbstractElementsElement).add({
            let v = (*this).next_index;
            (*this).next_index = v.wrapping_add(1);
            v
        }) = AbstractElementsElement::with_object(object, index, value, representation);
    }

    #[inline]
    pub unsafe fn extend(
        this: *const Self,
        object: *mut Node,
        index: *mut Node,
        value: *mut Node,
        representation: MachineRepresentation,
        zone: *mut Zone,
    ) -> *const Self {
        let that = Zone::make_with_args::<Self>(zone, this);
        *(&raw mut (*that).elements as *mut AbstractElementsElement).add((*that).next_index) =
            AbstractElementsElement::with_object(object, index, value, representation);
        (*that).next_index = (*that).next_index.wrapping_add(1) % arraysize!((*this).elements);
        that
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadEliminationFieldInfo {
    pub value: *mut Node,
    pub representation: MachineRepresentation,
    pub name: MaybeHandle<Name>,
    pub const_field_info: ConstFieldInfo,
}

impl LoadEliminationFieldInfo {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            value: std::ptr::null_mut::<Node>(),
            representation: MachineRepresentation::None,
            name: MaybeHandle::<Name>::new(),
            const_field_info: ConstFieldInfo::new(),
        }
    }

    #[inline]
    pub unsafe fn with_value(
        value: *mut Node,
        representation: MachineRepresentation,
        name: MaybeHandle<Name>,
        const_field_info: ConstFieldInfo,
    ) -> Self {
        Self { value, representation, name, const_field_info }
    }

    #[inline]
    pub unsafe fn eq(this: *const Self, other: *const Self) -> bool {
        (*this).value == (*other).value
            && (*this).representation == (*other).representation
            && (*this).name.base.address() == (*other).name.base.address()
            && eq(&raw const (*this).const_field_info, &raw const (*other).const_field_info)
    }

    #[inline]
    pub unsafe fn ne(this: *const Self, other: *const Self) -> bool { !Self::eq(this, other) }
}

/// Abstract state to approximate the current state of a certain field along
/// the effect paths through the graph.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AbstractField {
    pub info_for_node: ZoneMapFieldInfo_2,
}

impl AbstractField {
    #[inline]
    pub unsafe fn construct(this: *mut Self, zone: *mut Zone) {
        ZoneMapFieldInfo_2::construct(&raw mut (*this).info_for_node, zone);
    }

    #[inline]
    pub unsafe fn construct_with_object(
        this: *mut Self,
        object: *mut Node,
        mut info: LoadEliminationFieldInfo,
        zone: *mut Zone,
    ) {
        ZoneMapFieldInfo_2::construct(&raw mut (*this).info_for_node, zone);
        MapFieldInfo_2::insert::<
            pair<*mut Node, LoadEliminationFieldInfo>,
            MapValueCompareFieldInfoVoid_2,
            LazySynthThreeWayComparatorFieldInfo_2,
        >(
            &raw mut (*this).info_for_node.base,
            &mut make_pair_4::<*mut Node, LoadEliminationFieldInfo>(object, &raw mut info),
        );
    }

    #[inline]
    pub unsafe fn extend(
        this: *const Self,
        object: *mut Node,
        info: LoadEliminationFieldInfo,
        zone: *mut Zone,
        current_field_count: i32,
    ) -> *const Self {
        let that = Zone::make_3::<Self>(zone, this);
        if (current_field_count >= LoadElimination::MAX_TRACKED_FIELDS
            && MapFieldInfo_2::size(&raw const (*that).info_for_node.base) > 0)
            || MapFieldInfo_2::size(&raw const (*that).info_for_node.base) >= LoadElimination::MAX_TRACKED_OBJECTS
        {
            // We are tracking too many objects, which leads to bad performance.
            // Delete one to avoid the map from becoming bigger.
            MapFieldInfo_2::erase(
                &raw mut (*that).info_for_node.base,
                MapFieldInfo_2::begin(&raw mut (*that).info_for_node.base),
            );
            if (*V8_FLAGS.p()).trace_turbo_bailouts.to_bool() {
                print_str(
                    cout.p(),
                    c"Bailing out in Load Elimination because of kMaxTrackedFields or kMaxTrackedObjects\n".as_ptr(),
                );
            }
        }
        *MapFieldInfo_2::index_node(&raw mut (*that).info_for_node.base, &raw const object) = info;
        that
    }

    #[inline]
    pub unsafe fn equals(this: *const Self, that: *const Self) -> bool {
        this == that || map::eq(&raw const (*this).info_for_node.base, &raw const (*that).info_for_node.base)
    }

    #[inline]
    pub unsafe fn merge(this: *const Self, that: *const Self, zone: *mut Zone, count: *mut i32) -> *const Self {
        if Self::equals(this, that) {
            return this;
        }
        let copy = Zone::make_zone::<Self>(zone, zone);
        let mut begin = MapFieldInfo_2::begin_const(&raw const (*this).info_for_node.base);
        let end = MapFieldInfo_2::end_const(&raw const (*this).info_for_node.base);
        while ne_tree_const_iterator::<*mut Node, LoadEliminationFieldInfo, TreeNodeFieldInfo_2>(begin, end) {
            'next: {
                let mut this_it =
                    *__map_const_iterator::<TreeConstIteratorNodePtrValueTypeFieldInfo_2>::deref(&raw const begin);
                let this_object = this_it.first;
                let this_second = this_it.second;
                if Node::is_dead(this_object) {
                    break 'next;
                }
                let that_it = MapFieldInfo_2::find_const::<
                    MapValueCompareFieldInfoVoid_2,
                    LazySynthThreeWayComparatorFieldInfo_2,
                >(&raw const (*that).info_for_node.base, &raw const this_object);
                if ne_tree_const_iterator::<*mut Node, LoadEliminationFieldInfo, TreeNodeFieldInfo_2>(
                    that_it,
                    MapFieldInfo_2::end_const(&raw const (*that).info_for_node.base),
                ) && LoadEliminationFieldInfo::eq(
                    &raw const (*__map_const_iterator::<TreeConstIteratorNodePtrValueTypeFieldInfo_2>::arrow(
                        &raw const that_it,
                    ))
                    .second,
                    &raw const this_second,
                ) {
                    MapFieldInfo_2::insert::<
                        *mut pair<*mut Node, LoadEliminationFieldInfo>,
                        MapValueCompareFieldInfoVoid_2,
                        LazySynthThreeWayComparatorFieldInfo_2,
                    >(&raw mut (*copy).info_for_node.base, &raw mut this_it);
                    *count = (*count).wrapping_add(1);
                }
            }
            __map_const_iterator::<TreeConstIteratorNodePtrValueTypeFieldInfo_2>::inc(&raw mut begin);
        }
        copy
    }

    #[inline]
    pub unsafe fn count(this: *const Self) -> i32 { MapFieldInfo_2::size(&raw const (*this).info_for_node.base) as i32 }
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
    pub unsafe fn equals(this: *const Self, that: *const Self) -> bool {
        this == that
            || eq_map::<
                MapMapRefZoneCompactSet,
                *mut Node,
                ZoneCompactSet<MapRef>,
                __tree_node<ValueTypeMapRefZoneCompactSet, PairNodePtr>,
            >(&raw const (*this).info_for_node.base, &raw const (*that).info_for_node.base)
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
    pub unsafe fn deref(this: *mut Self) -> i32 { (*this).i }

    #[inline]
    pub unsafe fn inc(this: *mut Self) { (*this).i = (*this).i.wrapping_add(1); }

    #[inline]
    pub unsafe fn ne(this: *mut Self, other: Self) -> bool { (*this).i != other.i }
}

impl IndexRange {
    #[inline]
    pub unsafe fn with_begin(begin: i32, size: i32) -> Self {
        let mut this = Self { begin, end: begin.wrapping_add(size) };
        if this.end > LoadElimination::MAX_TRACKED_FIELDS_PER_OBJECT as i32 {
            if (*V8_FLAGS.p()).trace_turbo_bailouts.to_bool() {
                print_str(
                    cout.p(),
                    c"Bailing out in Load Elimination because of kMaxTrackedFieldsPerObject\n".as_ptr(),
                );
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
    pub unsafe fn begin(this: *mut Self) -> IndexRangeIterator { IndexRangeIterator { i: (*this).begin } }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> IndexRangeIterator { IndexRangeIterator { i: (*this).end } }

    #[inline]
    pub unsafe fn new() -> Self { Self { begin: -1, end: -1 } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadEliminationAbstractState {
    pub elements: *const AbstractElements,
    pub fields: array<*const AbstractField, 32>,
    pub const_fields: array<*const AbstractField, 32>,
    pub maps: *const AbstractMaps,
    pub const_fields_count: i32,
    /// Note that fields_count includes both const_fields and non-const fields.
    /// To get the number of non-const fields, use `fields_count -
    /// const_fields_count`.
    pub fields_count: i32,
}

impl LoadEliminationAbstractState {
    #[inline]
    pub unsafe fn empty_state() -> *const Self { EMPTY_STATE.p() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AbstractStateForEffectNodes {
    pub info_for_node: ZoneVector<*const LoadEliminationAbstractState>,
}

impl AbstractStateForEffectNodes {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        Self { info_for_node: ZoneVector::<*const LoadEliminationAbstractState>::new(zone) }
    }

    #[inline]
    pub unsafe fn zone(this: *const Self) -> *mut Zone {
        ZoneVector::<*const LoadEliminationAbstractState>::zone(&raw const (*this).info_for_node)
    }
}

impl LoadElimination {
    #[inline]
    pub unsafe fn new(
        editor: *mut AdvancedReducerEditor,
        broker: *mut JSHeapBroker,
        jsgraph: *mut JSGraph,
        zone: *mut Zone,
    ) -> Self {
        let mut this = Self {
            base: AdvancedReducer::new(editor),
            broker,
            node_states: AbstractStateForEffectNodes::new(zone),
            jsgraph,
        };
        this.base.base.vptr = &raw const LOAD_ELIMINATION_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { AdvancedReducer::destroy(this as *mut AdvancedReducer); }

    #[inline]
    pub unsafe fn reducer_name(this: *const Self) -> *const i8 { c"LoadElimination".as_ptr() }

    pub const MAX_TRACKED_ELEMENTS: usize = 8;
}

impl AbstractField {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        ZoneMapFieldInfo_2::construct_copy(&raw mut (*this).info_for_node, &raw const (*p1).info_for_node);
    }
}

impl LoadElimination {
    pub const MAX_TRACKED_FIELDS_PER_OBJECT: usize = 32;

    pub const MAX_TRACKED_OBJECTS: usize = 100;

    pub const MAX_TRACKED_FIELDS: i32 = 300;
}

impl AbstractMaps {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        ZoneMapMapRefZoneCompactSet::construct_copy(&raw mut (*this).info_for_node, &raw const (*p1).info_for_node);
    }
}

impl LoadEliminationAbstractState {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).elements = std::ptr::null::<AbstractElements>();
        (*this).fields = array::<*const AbstractField, 32> { __elems: [std::ptr::null::<AbstractField>(); 32] };
        (*this).const_fields = array::<*const AbstractField, 32> { __elems: [std::ptr::null::<AbstractField>(); 32] };
        (*this).maps = std::ptr::null::<AbstractMaps>();
        (*this).const_fields_count = 0;
        (*this).fields_count = 0;
    }
}

impl LoadElimination {
    #[inline]
    pub unsafe fn empty_state() -> *const LoadEliminationAbstractState { LoadEliminationAbstractState::empty_state() }

    #[inline]
    pub unsafe fn jsgraph(this: *const Self) -> *mut JSGraph { (*this).jsgraph }

    #[inline]
    pub unsafe fn broker(this: *const Self) -> *mut JSHeapBroker { (*this).broker }

    #[inline]
    pub unsafe fn zone(this: *const Self) -> *mut Zone {
        AbstractStateForEffectNodes::zone(&raw const (*this).node_states)
    }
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
    unsafe fn destroy(this: *mut LoadElimination) { LoadElimination::destroy(this) }
}

pub static LOAD_ELIMINATION_VTABLE: rt::Const<(rt::VTable<LoadEliminationVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LoadEliminationVtable {
        destroy: LoadElimination::destroy,
        delete: |p0| unsafe {
            LoadElimination::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        reducer_name: LoadElimination::reducer_name,
        finalize: |p0| unsafe { Reducer::finalize(p0 as *mut Reducer) },
        reduce: LoadElimination::reduce,
    },
},));

impl ast_source_ranges::Construct for AbstractElements {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, zone: *mut Zone) { AbstractElements::construct(this, zone) }
}

impl New for LoadEliminationFieldInfo {
    #[inline(always)]
    unsafe fn new() -> Self { LoadEliminationFieldInfo::new() }
}

pub trait ConstructCopy: Sized {
    unsafe fn construct_copy(this: *mut Self, p1: *const Self);
}

impl ConstructCopy for AbstractField {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) { AbstractField::construct_copy(this, p1) }
}

impl ast_source_ranges::Construct for AbstractField {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, zone: *mut Zone) { AbstractField::construct(this, zone) }
}

impl ConstructCopy for AbstractMaps {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) { AbstractMaps::construct_copy(this, p1) }
}

pub trait Construct: Sized {
    unsafe fn construct(this: *mut Self);
}

impl Construct for LoadEliminationAbstractState {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { LoadEliminationAbstractState::construct(this) }
}

pub unsafe fn is_rename(node: *mut Node) -> bool {
    match Node::opcode(node) {
        IrOpcodeValue::CheckHeapObject | IrOpcodeValue::FinishRegion | IrOpcodeValue::TypeGuard => !Node::is_dead(node),
        _ => false,
    }
}

pub unsafe fn resolve_renames(mut node: *mut Node) -> *mut Node {
    while is_rename(node) {
        node = Node::input_at(node, 0);
    }
    node
}

pub unsafe fn may_alias(a: *mut Node, b: *mut Node) -> bool {
    if a == b {
        return true;
    }
    if !Type::maybe(&NodeProperties::get_type(a), NodeProperties::get_type(b)) {
        return false;
    } else if is_rename(b) {
        return may_alias(a, Node::input_at(b, 0));
    } else if is_rename(a) {
        return may_alias(Node::input_at(a, 0), b);
    } else if matches!(Node::opcode(b), IrOpcodeValue::Allocate) {
        match Node::opcode(a) {
            IrOpcodeValue::Allocate | IrOpcodeValue::HeapConstant | IrOpcodeValue::Parameter => return false,
            _ => {}
        }
    } else if matches!(Node::opcode(a), IrOpcodeValue::Allocate) {
        match Node::opcode(b) {
            IrOpcodeValue::HeapConstant | IrOpcodeValue::Parameter => return false,
            _ => {}
        }
    }
    true
}

pub unsafe fn must_alias(a: *mut Node, b: *mut Node) -> bool { resolve_renames(a) == resolve_renames(b) }

impl LoadElimination {
    pub unsafe fn reduce(this: *mut Self, node: *mut Node) -> Reduction {
        if (*V8_FLAGS.p()).trace_turbo_load_elimination.to_bool() {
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
                    let state = AbstractStateForEffectNodes::get(&raw const (*this).node_states, effect);
                    if !state.is_null() {
                        print_f(
                            c"  state[%i]: #%d:%s\n".as_ptr(),
                            rt::va!(i, Node::id(effect), Operator::mnemonic(Node::op(effect))),
                        );
                        LoadEliminationAbstractState::print(state);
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
            IrOpcodeValue::MapGuard => return Self::reduce_map_guard(this, node),
            IrOpcodeValue::CheckMaps => return Self::reduce_check_maps(this, node),
            IrOpcodeValue::CompareMaps => return Self::reduce_compare_maps(this, node),
            IrOpcodeValue::EnsureWritableFastElements => return Self::reduce_ensure_writable_fast_elements(this, node),
            IrOpcodeValue::MaybeGrowFastElements => return Self::reduce_maybe_grow_fast_elements(this, node),
            IrOpcodeValue::TransitionElementsKind => return Self::reduce_transition_elements_kind(this, node),
            IrOpcodeValue::TransitionElementsKindOrCheckMap => {
                return Self::reduce_transition_elements_kind_or_check_map(this, node);
            }
            IrOpcodeValue::LoadField => return Self::reduce_load_field(this, node, field_access_of(Node::op(node))),
            IrOpcodeValue::StoreField => return Self::reduce_store_field(this, node, field_access_of(Node::op(node))),
            IrOpcodeValue::LoadElement => return Self::reduce_load_element(this, node),
            IrOpcodeValue::StoreElement => return Self::reduce_store_element(this, node),
            IrOpcodeValue::TransitionAndStoreElement => return Self::reduce_transition_and_store_element(this, node),
            IrOpcodeValue::StoreTypedElement => return Self::reduce_store_typed_element(this, node),
            IrOpcodeValue::EffectPhi => return Self::reduce_effect_phi(this, node),
            IrOpcodeValue::Dead => {}
            IrOpcodeValue::Start => return Self::reduce_start(this, node),
            _ => return Self::reduce_other_node(this, node),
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
        this: *const Self,
        object: *mut Node,
        index: *mut Node,
        representation: MachineRepresentation,
    ) -> *mut Node {
        for element in rt::values_in(&raw const (*this).elements) {
            if element.object.is_null() {
                continue;
            }
            if must_alias(object, element.object)
                && must_alias(index, element.index)
                && is_compatible(representation, element.representation)
            {
                return element.value;
            }
        }
        std::ptr::null_mut::<Node>()
    }

    pub unsafe fn kill(this: *const Self, object: *mut Node, index: *mut Node, zone: *mut Zone) -> *const Self {
        for element in rt::values_in(&raw const (*this).elements) {
            if element.object.is_null() {
                continue;
            }
            if may_alias(object, element.object) {
                let that = Zone::make_zone::<Self>(zone, zone);
                for element2 in rt::values_in(&raw const (*this).elements) {
                    if element2.object.is_null() {
                        continue;
                    }
                    if !may_alias(object, element2.object)
                        || !Type::maybe(&NodeProperties::get_type(index), NodeProperties::get_type(element2.index))
                    {
                        let v = (*that).next_index;
                        (*that).next_index = v.wrapping_add(1);
                        *(&raw mut (*that).elements as *mut AbstractElementsElement).add(v) = element2;
                    }
                }
                (*that).next_index %= arraysize!((*this).elements);
                return that;
            }
        }
        this
    }

    pub unsafe fn equals(this: *const Self, that: *const Self) -> bool {
        if this == that {
            return true;
        }
        for i in 0..arraysize!((*this).elements) {
            let this_element = *(&raw const (*this).elements as *const AbstractElementsElement).add(i);
            if this_element.object.is_null() {
                continue;
            }
            let mut j: usize = 0;
            loop {
                if j == arraysize!((*this).elements) {
                    return false;
                }
                let that_element = *(&raw const (*that).elements as *const AbstractElementsElement).add(j);
                if this_element.object == that_element.object
                    && this_element.index == that_element.index
                    && this_element.value == that_element.value
                {
                    break;
                }
                j = j.wrapping_add(1);
            }
        }
        for i in 0..arraysize!((*this).elements) {
            let that_element = *(&raw const (*that).elements as *const AbstractElementsElement).add(i);
            if that_element.object.is_null() {
                continue;
            }
            let mut j: usize = 0;
            loop {
                if j == arraysize!((*this).elements) {
                    return false;
                }
                let this_element = *(&raw const (*this).elements as *const AbstractElementsElement).add(j);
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

    pub unsafe fn merge(this: *const Self, that: *const Self, zone: *mut Zone) -> *const Self {
        if Self::equals(this, that) {
            return this;
        }
        let copy = Zone::make_zone::<Self>(zone, zone);
        for this_element in rt::values_in(&raw const (*this).elements) {
            if this_element.object.is_null() {
                continue;
            }
            for that_element in rt::values_in(&raw const (*that).elements) {
                if this_element.object == that_element.object
                    && this_element.index == that_element.index
                    && this_element.value == that_element.value
                {
                    let v = (*copy).next_index;
                    (*copy).next_index = v.wrapping_add(1);
                    *(&raw mut (*copy).elements as *mut AbstractElementsElement).add(v) = this_element;
                    break;
                }
            }
        }
        (*copy).next_index %= arraysize!((*this).elements);
        copy
    }

    pub unsafe fn print(this: *const Self) {
        for element in rt::each_in(&raw const (*this).elements) {
            if !(*element).object.is_null() {
                print_f(
                    c"    #%d:%s @ #%d:%s -> #%d:%s\n".as_ptr(),
                    rt::va!(
                        Node::id((*element).object),
                        Operator::mnemonic(Node::op((*element).object)),
                        Node::id((*element).index),
                        Operator::mnemonic(Node::op((*element).index)),
                        Node::id((*element).value),
                        Operator::mnemonic(Node::op((*element).value))
                    ),
                );
            }
        }
    }
}

impl AbstractField {
    pub unsafe fn lookup(this: *const Self, object: *mut Node) -> *const LoadEliminationFieldInfo {
        let mut begin = MapFieldInfo_2::begin_const(&raw const (*this).info_for_node.base);
        let end = MapFieldInfo_2::end_const(&raw const (*this).info_for_node.base);
        while ne_tree_const_iterator::<*mut Node, LoadEliminationFieldInfo, TreeNodeFieldInfo_2>(begin, end) {
            'next: {
                let pair =
                    __map_const_iterator::<TreeConstIteratorNodePtrValueTypeFieldInfo_2>::deref(&raw const begin);
                if Node::is_dead((*pair).first) {
                    break 'next;
                }
                if must_alias(object, (*pair).first) {
                    return &raw const (*pair).second;
                }
            }
            __map_const_iterator::<TreeConstIteratorNodePtrValueTypeFieldInfo_2>::inc(&raw mut begin);
        }
        std::ptr::null::<LoadEliminationFieldInfo>()
    }
}

pub unsafe fn may_alias_name(x: MaybeHandle<Name>, y: MaybeHandle<Name>) -> bool {
    if x.base.address() == 0 {
        return true;
    }
    if y.base.address() == 0 {
        return true;
    }
    if x.base.address() != y.base.address() {
        return false;
    }
    true
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AliasStateInfo {
    pub state: *const LoadEliminationAbstractState,
    pub object: *mut Node,
    pub map: OptionalRef<MapRef>,
}

impl AliasStateInfo {
    #[inline]
    pub unsafe fn with_map(state: *const LoadEliminationAbstractState, object: *mut Node, map: MapRef) -> Self {
        Self { state, object, map: OptionalRef::<MapRef>::from_ref_map_ref(map) }
    }

    #[inline]
    pub unsafe fn new(state: *const LoadEliminationAbstractState, object: *mut Node) -> Self {
        Self { state, object, map: OptionalRef::<MapRef>::new() }
    }
}

impl AbstractField {
    pub unsafe fn kill_const(this: *const Self, object: *mut Node, zone: *mut Zone) -> *const Self {
        let mut begin = MapFieldInfo_2::begin_const(&raw const (*this).info_for_node.base);
        let end = MapFieldInfo_2::end_const(&raw const (*this).info_for_node.base);
        while ne_tree_const_iterator::<*mut Node, LoadEliminationFieldInfo, TreeNodeFieldInfo_2>(begin, end) {
            'next: {
                let info1 =
                    *__map_const_iterator::<TreeConstIteratorNodePtrValueTypeFieldInfo_2>::deref(&raw const begin);
                if Node::is_dead(info1.first) {
                    break 'next;
                }
                // If we previously recorded information about a const store on the given
                // 'object', we might not have done it on the same node; e.g. we might now
                // identify the object by a finish_region node, whereas the initial const
                // store was performed on the Allocate node. We therefore remove information
                // on all nodes that must alias with 'object'.
                if must_alias(object, info1.first) {
                    let that = Zone::make_zone::<Self>(zone, zone);
                    let mut begin_2 = MapFieldInfo_2::begin_const(&raw const (*this).info_for_node.base);
                    let end_2 = MapFieldInfo_2::end_const(&raw const (*this).info_for_node.base);
                    while ne_tree_const_iterator::<*mut Node, LoadEliminationFieldInfo, TreeNodeFieldInfo_2>(
                        begin_2, end_2,
                    ) {
                        let mut info2 = *__map_const_iterator::<TreeConstIteratorNodePtrValueTypeFieldInfo_2>::deref(
                            &raw const begin_2,
                        );
                        if !must_alias(object, info2.first) {
                            MapFieldInfo_2::insert::<
                                *mut pair<*mut Node, LoadEliminationFieldInfo>,
                                MapValueCompareFieldInfoVoid_2,
                                LazySynthThreeWayComparatorFieldInfo_2,
                            >(&raw mut (*that).info_for_node.base, &raw mut info2);
                        }
                        __map_const_iterator::<TreeConstIteratorNodePtrValueTypeFieldInfo_2>::inc(&raw mut begin_2);
                    }
                    return that;
                }
            }
            __map_const_iterator::<TreeConstIteratorNodePtrValueTypeFieldInfo_2>::inc(&raw mut begin);
        }
        this
    }

    pub unsafe fn kill(
        this: *const Self,
        alias_info: *const AliasStateInfo,
        name: MaybeHandle<Name>,
        zone: *mut Zone,
    ) -> *const Self {
        let mut begin = MapFieldInfo_2::begin_const(&raw const (*this).info_for_node.base);
        let end = MapFieldInfo_2::end_const(&raw const (*this).info_for_node.base);
        while ne_tree_const_iterator::<*mut Node, LoadEliminationFieldInfo, TreeNodeFieldInfo_2>(begin, end) {
            'next: {
                let info1 =
                    *__map_const_iterator::<TreeConstIteratorNodePtrValueTypeFieldInfo_2>::deref(&raw const begin);
                if Node::is_dead(info1.first) {
                    break 'next;
                }
                if AliasStateInfo::may_alias(alias_info, info1.first) {
                    let that = Zone::make_zone::<Self>(zone, zone);
                    let mut begin_2 = MapFieldInfo_2::begin_const(&raw const (*this).info_for_node.base);
                    let end_2 = MapFieldInfo_2::end_const(&raw const (*this).info_for_node.base);
                    while ne_tree_const_iterator::<*mut Node, LoadEliminationFieldInfo, TreeNodeFieldInfo_2>(
                        begin_2, end_2,
                    ) {
                        let mut info2 = *__map_const_iterator::<TreeConstIteratorNodePtrValueTypeFieldInfo_2>::deref(
                            &raw const begin_2,
                        );
                        if !AliasStateInfo::may_alias(alias_info, info2.first)
                            || !may_alias_name(name, info2.second.name)
                        {
                            MapFieldInfo_2::insert::<
                                *mut pair<*mut Node, LoadEliminationFieldInfo>,
                                MapValueCompareFieldInfoVoid_2,
                                LazySynthThreeWayComparatorFieldInfo_2,
                            >(&raw mut (*that).info_for_node.base, &raw mut info2);
                        }
                        __map_const_iterator::<TreeConstIteratorNodePtrValueTypeFieldInfo_2>::inc(&raw mut begin_2);
                    }
                    return that;
                }
            }
            __map_const_iterator::<TreeConstIteratorNodePtrValueTypeFieldInfo_2>::inc(&raw mut begin);
        }
        this
    }

    pub unsafe fn print(this: *const Self) {
        let mut begin = MapFieldInfo_2::begin_const(&raw const (*this).info_for_node.base);
        let end = MapFieldInfo_2::end_const(&raw const (*this).info_for_node.base);
        while ne_tree_const_iterator::<*mut Node, LoadEliminationFieldInfo, TreeNodeFieldInfo_2>(begin, end) {
            let pair = *__map_const_iterator::<TreeConstIteratorNodePtrValueTypeFieldInfo_2>::deref(&raw const begin);
            print_f(
                c"    #%d:%s -> #%d:%s [repr=%s]\n".as_ptr(),
                rt::va!(
                    Node::id(pair.first),
                    Operator::mnemonic(Node::op(pair.first)),
                    Node::id(pair.second.value),
                    Operator::mnemonic(Node::op(pair.second.value)),
                    machine_repr_to_string(pair.second.representation)
                ),
            );
            __map_const_iterator::<TreeConstIteratorNodePtrValueTypeFieldInfo_2>::inc(&raw mut begin);
        }
    }
}

impl AbstractMaps {
    pub unsafe fn construct(this: *mut Self, zone: *mut Zone) {
        ZoneMapMapRefZoneCompactSet::construct(&raw mut (*this).info_for_node, zone);
    }
}

impl ast_source_ranges::Construct for AbstractMaps {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, zone: *mut Zone) { AbstractMaps::construct(this, zone) }
}

impl AbstractMaps {
    pub unsafe fn construct_with_object(
        this: *mut Self,
        mut object: *mut Node,
        maps: ZoneCompactSet<MapRef>,
        zone: *mut Zone,
    ) {
        ZoneMapMapRefZoneCompactSet::construct(&raw mut (*this).info_for_node, zone);
        object = resolve_renames(object);
        MapMapRefZoneCompactSet::insert_pair::<
            MapValueCompareMapRefZoneCompactSetVoid,
            LazySynthThreeWayComparatorMapRefZoneCompactSet,
        >(
            &raw mut (*this).info_for_node.base, &mut make_pair::<*mut Node, ZoneCompactSet<MapRef>>(object, maps)
        );
    }

    pub unsafe fn lookup(this: *const Self, object: *mut Node, object_maps: *mut ZoneCompactSet<MapRef>) -> bool {
        let it = MapMapRefZoneCompactSet::find_const::<
            MapValueCompareMapRefZoneCompactSetVoid,
            LazySynthThreeWayComparatorMapRefZoneCompactSet,
        >(&raw const (*this).info_for_node.base, &resolve_renames(object));
        if eq_tree_const_iterator::<
            *mut Node,
            ZoneCompactSet<MapRef>,
            __tree_node<ValueTypeMapRefZoneCompactSet, PairNodePtr>,
        >(it, MapMapRefZoneCompactSet::end_const(&raw const (*this).info_for_node.base))
        {
            return false;
        }
        *object_maps = (*__map_const_iterator::<TreeConstIteratorNodePtrValueTypeMapRef>::arrow(&raw const it)).second;
        true
    }

    pub unsafe fn kill(this: *const Self, alias_info: *const AliasStateInfo, zone: *mut Zone) -> *const Self {
        let mut begin = MapMapRefZoneCompactSet::begin_const(&raw const (*this).info_for_node.base);
        let end = MapMapRefZoneCompactSet::end_const(&raw const (*this).info_for_node.base);
        while ne_tree_const_iterator::<
            *mut Node,
            ZoneCompactSet<MapRef>,
            __tree_node<ValueTypeMapRefZoneCompactSet, PairNodePtr>,
        >(begin, end)
        {
            let info1 = *__map_const_iterator::<TreeConstIteratorNodePtrValueTypeMapRef>::deref(&raw const begin);
            if AliasStateInfo::may_alias(alias_info, info1.first) {
                let that = Zone::make_zone::<Self>(zone, zone);
                let mut begin_2 = MapMapRefZoneCompactSet::begin_const(&raw const (*this).info_for_node.base);
                let end_2 = MapMapRefZoneCompactSet::end_const(&raw const (*this).info_for_node.base);
                while ne_tree_const_iterator::<
                    *mut Node,
                    ZoneCompactSet<MapRef>,
                    __tree_node<ValueTypeMapRefZoneCompactSet, PairNodePtr>,
                >(begin_2, end_2)
                {
                    let mut info2 =
                        *__map_const_iterator::<TreeConstIteratorNodePtrValueTypeMapRef>::deref(&raw const begin_2);
                    if !AliasStateInfo::may_alias(alias_info, info2.first) {
                        MapMapRefZoneCompactSet::insert_2::<
                            ZoneCompactSet<MapRef>,
                            *mut PairNodePtr,
                            MapValueCompareMapRefZoneCompactSetVoid,
                            LazySynthThreeWayComparatorMapRefZoneCompactSet,
                        >(&raw mut (*that).info_for_node.base, &raw mut info2);
                    }
                    __map_const_iterator::<TreeConstIteratorNodePtrValueTypeMapRef>::inc(&raw mut begin_2);
                }
                return that;
            }
            __map_const_iterator::<TreeConstIteratorNodePtrValueTypeMapRef>::inc(&raw mut begin);
        }
        this
    }

    pub unsafe fn merge(this: *const Self, that: *const Self, zone: *mut Zone) -> *const Self {
        if Self::equals(this, that) {
            return this;
        }
        let copy = Zone::make_zone::<Self>(zone, zone);
        let mut begin = MapMapRefZoneCompactSet::begin_const(&raw const (*this).info_for_node.base);
        let end = MapMapRefZoneCompactSet::end_const(&raw const (*this).info_for_node.base);
        while ne_tree_const_iterator::<
            *mut Node,
            ZoneCompactSet<MapRef>,
            __tree_node<ValueTypeMapRefZoneCompactSet, PairNodePtr>,
        >(begin, end)
        {
            let mut this_it = *__map_const_iterator::<TreeConstIteratorNodePtrValueTypeMapRef>::deref(&raw const begin);
            let this_object = this_it.first;
            let this_maps = this_it.second;
            let that_it = MapMapRefZoneCompactSet::find_const::<
                MapValueCompareMapRefZoneCompactSetVoid,
                LazySynthThreeWayComparatorMapRefZoneCompactSet,
            >(&raw const (*that).info_for_node.base, &raw const this_object);
            if ne_tree_const_iterator::<
                *mut Node,
                ZoneCompactSet<MapRef>,
                __tree_node<ValueTypeMapRefZoneCompactSet, PairNodePtr>,
            >(that_it, MapMapRefZoneCompactSet::end_const(&raw const (*that).info_for_node.base))
                && zone_compact_set::eq(
                    (*__map_const_iterator::<TreeConstIteratorNodePtrValueTypeMapRef>::arrow(&raw const that_it))
                        .second,
                    this_maps,
                )
            {
                MapMapRefZoneCompactSet::insert_2::<
                    ZoneCompactSet<MapRef>,
                    *mut PairNodePtr,
                    MapValueCompareMapRefZoneCompactSetVoid,
                    LazySynthThreeWayComparatorMapRefZoneCompactSet,
                >(&raw mut (*copy).info_for_node.base, &raw mut this_it);
            }
            __map_const_iterator::<TreeConstIteratorNodePtrValueTypeMapRef>::inc(&raw mut begin);
        }
        copy
    }

    pub unsafe fn extend(
        this: *const Self,
        mut object: *mut Node,
        maps: ZoneCompactSet<MapRef>,
        zone: *mut Zone,
    ) -> *const Self {
        let that = Zone::make_3::<Self>(zone, this);
        if MapMapRefZoneCompactSet::size(&raw const (*that).info_for_node.base) >= LoadElimination::MAX_TRACKED_OBJECTS
        {
            // We are tracking too many objects, which leads to bad performance.
            // Delete one to avoid the map from becoming bigger.
            MapMapRefZoneCompactSet::erase(
                &raw mut (*that).info_for_node.base,
                MapMapRefZoneCompactSet::begin(&raw mut (*that).info_for_node.base),
            );
            if (*V8_FLAGS.p()).trace_turbo_bailouts.to_bool() {
                print_str(cout.p(), c"Bailing out in Load Elimination because of kMaxTrackedObjects\n".as_ptr());
            }
        }
        object = resolve_renames(object);
        *MapMapRefZoneCompactSet::index_node(&raw mut (*that).info_for_node.base, &raw const object) = maps;
        that
    }

    pub unsafe fn print(this: *const Self) {
        rt::object!(os = StdoutStream::construct());
        let mut begin = MapMapRefZoneCompactSet::begin_const(&raw const (*this).info_for_node.base);
        let end = MapMapRefZoneCompactSet::end_const(&raw const (*this).info_for_node.base);
        while ne_tree_const_iterator::<
            *mut Node,
            ZoneCompactSet<MapRef>,
            __tree_node<ValueTypeMapRefZoneCompactSet, PairNodePtr>,
        >(begin, end)
        {
            let pair = *__map_const_iterator::<TreeConstIteratorNodePtrValueTypeMapRef>::deref(&raw const begin);
            basic_ostream::shl(
                print_str(
                    print_str(
                        basic_ostream::shl_u32(
                            print_str(os as *mut basic_ostream, c"    #".as_ptr()),
                            Node::id(pair.first),
                        ),
                        c":".as_ptr(),
                    ),
                    Operator::mnemonic(Node::op(pair.first)),
                ),
                Some(endl),
            );
            let maps = &raw const pair.second;
            let mut i: usize = 0;
            while i < (*maps).size() {
                basic_ostream::shl(
                    print_brief(
                        print_str(os as *mut basic_ostream, c"     - ".as_ptr()),
                        &Brief::new::<{ HeapObjectReferenceType::STRONG as i32 }>(
                            MapRef::object(&(*maps).index(i)).deref().base.base,
                        ),
                    ),
                    Some(endl),
                );
                i += 1;
            }
            __map_const_iterator::<TreeConstIteratorNodePtrValueTypeMapRef>::inc(&raw mut begin);
        }
    }
}

impl LoadEliminationAbstractState {
    pub unsafe fn fields_equals(
        this: *const Self,
        this_fields: *const array<*const AbstractField, 32>,
        that_fields: *const array<*const AbstractField, 32>,
    ) -> bool {
        let mut i: usize = 0;
        while i < array::<*const AbstractField, 32>::size_2(this_fields) {
            let this_field = *array::<*const AbstractField, 32>::index_const(this_fields, i);
            let that_field = *array::<*const AbstractField, 32>::index_const(that_fields, i);
            if !this_field.is_null() {
                if that_field.is_null() || !AbstractField::equals(that_field, this_field) {
                    return false;
                }
            } else if !that_field.is_null() {
                return false;
            }
            i += 1;
        }
        true
    }

    pub unsafe fn equals(this: *const Self, that: *const Self) -> bool {
        if !(*this).elements.is_null() {
            if (*that).elements.is_null() || !AbstractElements::equals((*that).elements, (*this).elements) {
                return false;
            }
        } else if !(*that).elements.is_null() {
            return false;
        }
        if !Self::fields_equals(this, &raw const (*this).fields, &raw const (*that).fields)
            || !Self::fields_equals(this, &raw const (*this).const_fields, &raw const (*that).const_fields)
        {
            return false;
        }
        if !(*this).maps.is_null() {
            if (*that).maps.is_null() || !AbstractMaps::equals((*that).maps, (*this).maps) {
                return false;
            }
        } else if !(*that).maps.is_null() {
            return false;
        }
        true
    }

    pub unsafe fn fields_merge(
        this: *mut Self,
        this_fields: *mut array<*const AbstractField, 32>,
        that_fields: *const array<*const AbstractField, 32>,
        zone: *mut Zone,
    ) {
        let mut i: usize = 0;
        while i < array::<*const AbstractField, 32>::size_2(this_fields) {
            let this_field = array::<*const AbstractField, 32>::index(this_fields, i);
            if !(*this_field).is_null() {
                if !(*array::<*const AbstractField, 32>::index_const(that_fields, i)).is_null() {
                    *this_field = AbstractField::merge(
                        *this_field,
                        *array::<*const AbstractField, 32>::index_const(that_fields, i),
                        zone,
                        &raw mut (*this).fields_count,
                    );
                } else {
                    *this_field = std::ptr::null::<AbstractField>();
                }
            }
            i += 1;
        }
    }

    pub unsafe fn merge(this: *mut Self, that: *const Self, zone: *mut Zone) {
        // Merge the information we have about the elements.
        if !(*this).elements.is_null() {
            (*this).elements = if !(*that).elements.is_null() {
                AbstractElements::merge((*that).elements, (*this).elements, zone)
            } else {
                std::ptr::null::<AbstractElements>()
            };
        }
        // Merge the information we have about the fields.
        (*this).fields_count = 0;
        Self::fields_merge(this, &raw mut (*this).const_fields, &raw const (*that).const_fields, zone);
        (*this).const_fields_count = (*this).fields_count;
        Self::fields_merge(this, &raw mut (*this).fields, &raw const (*that).fields, zone);
        // Merge the information we have about the maps.
        if !(*this).maps.is_null() {
            (*this).maps = if !(*that).maps.is_null() {
                AbstractMaps::merge((*that).maps, (*this).maps, zone)
            } else {
                std::ptr::null::<AbstractMaps>()
            };
        }
    }

    pub unsafe fn lookup_maps(this: *const Self, object: *mut Node, object_map: *mut ZoneCompactSet<MapRef>) -> bool {
        !(*this).maps.is_null() && AbstractMaps::lookup((*this).maps, object, object_map)
    }

    pub unsafe fn set_maps(
        this: *const Self,
        object: *mut Node,
        maps: ZoneCompactSet<MapRef>,
        zone: *mut Zone,
    ) -> *const Self {
        let that = Zone::make_with_args::<Self>(zone, this);
        if !(*that).maps.is_null() {
            (*that).maps = AbstractMaps::extend((*that).maps, object, maps, zone);
        } else {
            (*that).maps = Zone::make_abstract_maps(zone, object, maps, zone);
        }
        that
    }

    pub unsafe fn kill_maps(this: *const Self, alias_info: *const AliasStateInfo, zone: *mut Zone) -> *const Self {
        if !(*this).maps.is_null() {
            let that_maps = AbstractMaps::kill((*this).maps, alias_info, zone);
            if (*this).maps != that_maps {
                let that = Zone::make_with_args::<Self>(zone, this);
                (*that).maps = that_maps;
                return that;
            }
        }
        this
    }

    pub unsafe fn kill_maps_node(this: *const Self, object: *mut Node, zone: *mut Zone) -> *const Self {
        let alias_info = AliasStateInfo::new(this, object);
        Self::kill_maps(this, &raw const alias_info, zone)
    }

    pub unsafe fn lookup_element(
        this: *const Self,
        object: *mut Node,
        index: *mut Node,
        representation: MachineRepresentation,
    ) -> *mut Node {
        if !(*this).elements.is_null() {
            return AbstractElements::lookup((*this).elements, object, index, representation);
        }
        std::ptr::null_mut::<Node>()
    }

    pub unsafe fn add_element(
        this: *const Self,
        object: *mut Node,
        index: *mut Node,
        value: *mut Node,
        representation: MachineRepresentation,
        zone: *mut Zone,
    ) -> *const Self {
        let that = Zone::make_with_args::<Self>(zone, this);
        if !(*that).elements.is_null() {
            (*that).elements = AbstractElements::extend((*that).elements, object, index, value, representation, zone);
        } else {
            (*that).elements = Zone::make_abstract_elements(zone, object, index, value, representation, zone);
        }
        that
    }

    pub unsafe fn kill_element(this: *const Self, object: *mut Node, index: *mut Node, zone: *mut Zone) -> *const Self {
        if !(*this).elements.is_null() {
            let that_elements = AbstractElements::kill((*this).elements, object, index, zone);
            if (*this).elements != that_elements {
                let that = Zone::make_with_args::<Self>(zone, this);
                (*that).elements = that_elements;
                return that;
            }
        }
        this
    }

    pub unsafe fn add_field(
        this: *const Self,
        object: *mut Node,
        mut index_range: IndexRange,
        info: LoadEliminationFieldInfo,
        zone: *mut Zone,
    ) -> *const Self {
        let that = Zone::make_with_args::<Self>(zone, this);
        let is_const = info.const_field_info.is_const();
        let fields: *mut array<*const AbstractField, 32> =
            if is_const { &raw mut (*that).const_fields } else { &raw mut (*that).fields };
        let mut begin = IndexRange::begin(&raw mut index_range);
        let end = IndexRange::end(&raw mut index_range);
        while IndexRangeIterator::ne(&raw mut begin, end) {
            let index = IndexRangeIterator::deref(&raw mut begin);
            let count_before: i32 = if !(*array::<*const AbstractField, 32>::index(fields, index as usize)).is_null() {
                AbstractField::count(*array::<*const AbstractField, 32>::index(fields, index as usize))
            } else {
                0
            };
            if !(*array::<*const AbstractField, 32>::index(fields, index as usize)).is_null() {
                *array::<*const AbstractField, 32>::index(fields, index as usize) = AbstractField::extend(
                    *array::<*const AbstractField, 32>::index(fields, index as usize),
                    object,
                    info,
                    zone,
                    (*that).fields_count,
                );
            } else {
                *array::<*const AbstractField, 32>::index(fields, index as usize) =
                    Zone::make_abstract_field(zone, object, info, zone);
            }
            let added = AbstractField::count(*array::<*const AbstractField, 32>::index(fields, index as usize))
                .wrapping_sub(count_before);
            if is_const {
                (*that).const_fields_count = (*that).const_fields_count.wrapping_add(added);
            }
            (*that).fields_count = (*that).fields_count.wrapping_add(added);
            IndexRangeIterator::inc(&raw mut begin);
        }
        that
    }

    pub unsafe fn kill_const_field(
        this: *const Self,
        object: *mut Node,
        mut index_range: IndexRange,
        zone: *mut Zone,
    ) -> *const Self {
        let mut that: *mut Self = std::ptr::null_mut::<Self>();
        let mut begin = IndexRange::begin(&raw mut index_range);
        let end = IndexRange::end(&raw mut index_range);
        while IndexRangeIterator::ne(&raw mut begin, end) {
            let index = IndexRangeIterator::deref(&raw mut begin);
            let mut this_field =
                *array::<*const AbstractField, 32>::index_const(&raw const (*this).const_fields, index as usize);
            if !this_field.is_null() {
                this_field = AbstractField::kill_const(this_field, object, zone);
                if *array::<*const AbstractField, 32>::index_const(&raw const (*this).const_fields, index as usize)
                    != this_field
                {
                    if that.is_null() {
                        that = Zone::make_with_args::<Self>(zone, this);
                    }
                    *array::<*const AbstractField, 32>::index(&raw mut (*that).const_fields, index as usize) =
                        this_field;
                    let removed = AbstractField::count(*array::<*const AbstractField, 32>::index_const(
                        &raw const (*this).const_fields,
                        index as usize,
                    ))
                    .wrapping_sub(AbstractField::count(
                        *array::<*const AbstractField, 32>::index(&raw mut (*that).const_fields, index as usize),
                    ));
                    (*that).const_fields_count = (*that).const_fields_count.wrapping_sub(removed);
                    (*that).fields_count = (*that).fields_count.wrapping_sub(removed);
                }
            }
            IndexRangeIterator::inc(&raw mut begin);
        }
        if !that.is_null() { that } else { this }
    }

    pub unsafe fn kill_field(
        this: *const Self,
        object: *mut Node,
        index_range: IndexRange,
        name: MaybeHandle<Name>,
        zone: *mut Zone,
    ) -> *const Self {
        let alias_info = AliasStateInfo::new(this, object);
        Self::kill_field_alias_state_info(this, &raw const alias_info, index_range, name, zone)
    }

    pub unsafe fn kill_field_alias_state_info(
        this: *const Self,
        alias_info: *const AliasStateInfo,
        mut index_range: IndexRange,
        name: MaybeHandle<Name>,
        zone: *mut Zone,
    ) -> *const Self {
        let mut that: *mut Self = std::ptr::null_mut::<Self>();
        let mut begin = IndexRange::begin(&raw mut index_range);
        let end = IndexRange::end(&raw mut index_range);
        while IndexRangeIterator::ne(&raw mut begin, end) {
            let index = IndexRangeIterator::deref(&raw mut begin);
            let mut this_field =
                *array::<*const AbstractField, 32>::index_const(&raw const (*this).fields, index as usize);
            if !this_field.is_null() {
                this_field = AbstractField::kill(this_field, alias_info, name, zone);
                if *array::<*const AbstractField, 32>::index_const(&raw const (*this).fields, index as usize)
                    != this_field
                {
                    if that.is_null() {
                        that = Zone::make_with_args::<Self>(zone, this);
                    }
                    *array::<*const AbstractField, 32>::index(&raw mut (*that).fields, index as usize) = this_field;
                    let removed = AbstractField::count(*array::<*const AbstractField, 32>::index_const(
                        &raw const (*this).fields,
                        index as usize,
                    ))
                    .wrapping_sub(AbstractField::count(
                        *array::<*const AbstractField, 32>::index(&raw mut (*that).fields, index as usize),
                    ));
                    (*that).fields_count = (*that).fields_count.wrapping_sub(removed);
                }
            }
            IndexRangeIterator::inc(&raw mut begin);
        }
        if !that.is_null() { that } else { this }
    }

    pub unsafe fn kill_fields(
        this: *const Self,
        object: *mut Node,
        name: MaybeHandle<Name>,
        zone: *mut Zone,
    ) -> *const Self {
        let alias_info = AliasStateInfo::new(this, object);
        let mut i: usize = 0;
        loop {
            if i == array::<*const AbstractField, 32>::size_2(&raw const (*this).fields) {
                return this;
            }
            let this_field = *array::<*const AbstractField, 32>::index_const(&raw const (*this).fields, i);
            if !this_field.is_null() {
                let that_field = AbstractField::kill(this_field, &raw const alias_info, name, zone);
                if that_field != this_field {
                    let that = Zone::make_with_args::<Self>(zone, this);
                    *array::<*const AbstractField, 32>::index(&raw mut (*that).fields, i) = that_field;
                    while {
                        i = i.wrapping_add(1);
                        i
                    } < array::<*const AbstractField, 32>::size_2(&raw const (*this).fields)
                    {
                        if !(*array::<*const AbstractField, 32>::index_const(&raw const (*this).fields, i)).is_null() {
                            *array::<*const AbstractField, 32>::index(&raw mut (*that).fields, i) = AbstractField::kill(
                                *array::<*const AbstractField, 32>::index_const(&raw const (*this).fields, i),
                                &raw const alias_info,
                                name,
                                zone,
                            );
                            let removed = AbstractField::count(*array::<*const AbstractField, 32>::index_const(
                                &raw const (*this).fields,
                                i,
                            ))
                            .wrapping_sub(AbstractField::count(*array::<
                                *const AbstractField,
                                32,
                            >::index(
                                &raw mut (*that).fields,
                                i,
                            )));
                            (*that).fields_count = (*that).fields_count.wrapping_sub(removed);
                        }
                    }
                    return that;
                }
            }
            i = i.wrapping_add(1);
        }
    }

    pub unsafe fn kill_all(this: *const Self, zone: *mut Zone) -> *const Self {
        // Kill everything except for const fields
        let mut i: usize = 0;
        while i < array::<*const AbstractField, 32>::size_2(&raw const (*this).const_fields) {
            if !(*array::<*const AbstractField, 32>::index_const(&raw const (*this).const_fields, i)).is_null() {
                let that = Zone::make_2::<Self>(zone);
                (*that).const_fields = (*this).const_fields;
                (*that).const_fields_count = (*this).const_fields_count;
                (*that).fields_count = (*this).const_fields_count;
                return that;
            }
            i += 1;
        }
        LoadElimination::empty_state()
    }

    pub unsafe fn lookup_field(
        this: *const Self,
        object: *mut Node,
        mut index_range: IndexRange,
        const_field_info: ConstFieldInfo,
    ) -> *const LoadEliminationFieldInfo {
        // Check if all the indices in {index_range} contain identical information.
        // If not, a partially overlapping access has invalidated part of the value.
        let mut result = optional::<*const LoadEliminationFieldInfo>::new_3();
        let mut begin = IndexRange::begin(&raw mut index_range);
        let end = IndexRange::end(&raw mut index_range);
        while IndexRangeIterator::ne(&raw mut begin, end) {
            let index = IndexRangeIterator::deref(&raw mut begin);
            let mut info: *const LoadEliminationFieldInfo = std::ptr::null::<LoadEliminationFieldInfo>();
            if const_field_info.is_const() {
                let this_field =
                    *array::<*const AbstractField, 32>::index_const(&raw const (*this).const_fields, index as usize);
                if !this_field.is_null() {
                    info = AbstractField::lookup(this_field, object);
                }
                if !(!info.is_null() && eq(&raw const (*info).const_field_info, &raw const const_field_info)) {
                    return std::ptr::null::<LoadEliminationFieldInfo>();
                }
            } else {
                let this_field =
                    *array::<*const AbstractField, 32>::index_const(&raw const (*this).fields, index as usize);
                if !this_field.is_null() {
                    info = AbstractField::lookup(this_field, object);
                }
                if info.is_null() {
                    return std::ptr::null::<LoadEliminationFieldInfo>();
                }
            }
            if !result.base.base.base.base.base.has_value() {
                result = optional::<*const LoadEliminationFieldInfo>::from_v_ref(info);
            } else if LoadEliminationFieldInfo::ne(
                *optional::<*const LoadEliminationFieldInfo>::deref_mut(&raw mut result),
                info,
            ) {
                // We detected inconsistent information for a field here.
                // This can happen when incomplete alias information makes an unrelated
                // write invalidate part of a field and then we re-combine this partial
                // information.
                // This is probably OK, but since it's rare, we better bail out here.
                return std::ptr::null::<LoadEliminationFieldInfo>();
            }
            IndexRangeIterator::inc(&raw mut begin);
        }
        *optional::<*const LoadEliminationFieldInfo>::deref_mut(&raw mut result)
    }
}

impl AliasStateInfo {
    pub unsafe fn may_alias(this: *const Self, other: *mut Node) -> bool {
        // If {object} is being initialized right here (indicated by {object} being
        // an Allocate node instead of a finish_region node), we know that {other}
        // can only alias with {object} if they refer to exactly the same node.
        if matches!(Node::opcode((*this).object), IrOpcodeValue::Allocate) {
            return (*this).object == other;
        }
        // Decide aliasing based on the node kinds.
        if !may_alias((*this).object, other) {
            return false;
        }
        // Decide aliasing based on maps (if available).
        if (*this).map.has_value() {
            let map = (*this).map.deref();
            let mut other_maps = ZoneCompactSet::<MapRef>::new();
            if LoadEliminationAbstractState::lookup_maps((*this).state, other, &raw mut other_maps)
                && other_maps.size() == 1
            {
                if ne(map.base.base, other_maps.at(0).base.base) {
                    return false;
                }
            }
        }
        true
    }
}

impl LoadEliminationAbstractState {
    pub unsafe fn print(this: *const Self) {
        if !(*this).maps.is_null() {
            print_f(c"   maps:\n".as_ptr(), rt::va!());
            AbstractMaps::print((*this).maps);
        }
        if !(*this).elements.is_null() {
            print_f(c"   elements:\n".as_ptr(), rt::va!());
            AbstractElements::print((*this).elements);
        }
        let mut i: usize = 0;
        while i < array::<*const AbstractField, 32>::size_2(&raw const (*this).fields) {
            let field = *array::<*const AbstractField, 32>::index_const(&raw const (*this).fields, i);
            if !field.is_null() {
                print_f(c"   field %zu:\n".as_ptr(), rt::va!(i));
                AbstractField::print(field);
            }
            i += 1;
        }
        let mut i: usize = 0;
        while i < array::<*const AbstractField, 32>::size_2(&raw const (*this).const_fields) {
            let const_field = *array::<*const AbstractField, 32>::index_const(&raw const (*this).const_fields, i);
            if !const_field.is_null() {
                print_f(c"   const field %zu:\n".as_ptr(), rt::va!(i));
                AbstractField::print(const_field);
            }
            i += 1;
        }
    }
}

impl AbstractStateForEffectNodes {
    pub unsafe fn get(this: *const Self, node: *mut Node) -> *const LoadEliminationAbstractState {
        let id = Node::id(node) as usize;
        if id < ZoneVector::<*const LoadEliminationAbstractState>::size(&raw const (*this).info_for_node) {
            return *ZoneVector::<*const LoadEliminationAbstractState>::index_const(
                &raw const (*this).info_for_node,
                id,
            );
        }
        std::ptr::null::<LoadEliminationAbstractState>()
    }

    pub unsafe fn set(this: *mut Self, node: *mut Node, state: *const LoadEliminationAbstractState) {
        let id = Node::id(node) as usize;
        if id >= ZoneVector::<*const LoadEliminationAbstractState>::size(&raw const (*this).info_for_node) {
            ZoneVector::<*const LoadEliminationAbstractState>::resize_with_value(
                &raw mut (*this).info_for_node,
                id + 1,
                &std::ptr::null::<LoadEliminationAbstractState>(),
            );
        }
        *ZoneVector::<*const LoadEliminationAbstractState>::index(&raw mut (*this).info_for_node, id) = state;
    }
}

impl LoadElimination {
    pub unsafe fn reduce_map_guard(this: *mut Self, node: *mut Node) -> Reduction {
        let maps = map_guard_maps_of(Node::op(node));
        let object = NodeProperties::get_value_input(node, 0);
        let effect = NodeProperties::get_effect_input(node, 0);
        let mut state = AbstractStateForEffectNodes::get(&raw const (*this).node_states, effect);
        if state.is_null() {
            return Reducer::no_change();
        }
        let mut object_maps = ZoneCompactSet::<MapRef>::new();
        if LoadEliminationAbstractState::lookup_maps(state, object, &raw mut object_maps) {
            if (*maps).contains(object_maps) {
                return AdvancedReducer::replace(effect);
            }
            // TODO(turbofan): Compute the intersection.
        }
        state = LoadEliminationAbstractState::set_maps(state, object, *maps, Self::zone(this));
        Self::update_state(this, node, state)
    }

    pub unsafe fn reduce_check_maps(this: *mut Self, node: *mut Node) -> Reduction {
        let p = check_maps_parameters_of(Node::op(node));
        let maps = CheckMapsParameters::maps(p);
        let object = NodeProperties::get_value_input(node, 0);
        let effect = NodeProperties::get_effect_input(node, 0);
        let mut state = AbstractStateForEffectNodes::get(&raw const (*this).node_states, effect);
        if state.is_null() {
            return Reducer::no_change();
        }
        let mut object_maps = ZoneCompactSet::<MapRef>::new();
        if LoadEliminationAbstractState::lookup_maps(state, object, &raw mut object_maps) {
            if (*maps).contains(object_maps) {
                return AdvancedReducer::replace(effect);
            }
            // TODO(turbofan): Compute the intersection.
        }
        if bitand::<CheckMapsFlag>(
            CheckMapsParameters::flags(p),
            bitor_check_maps_flag(CheckMapsFlag::TryMigrateInstance, CheckMapsFlag::TryMigrateInstanceAndDeopt),
        )
        .to_u8()
            != 0
        {
            state =
                LoadEliminationAbstractState::kill_fields(state, object, MaybeHandle::<Name>::new(), Self::zone(this));
            state = LoadEliminationAbstractState::kill_const_field(
                state,
                object,
                IndexRange::with_begin(0, Self::MAX_TRACKED_FIELDS_PER_OBJECT as i32),
                Self::zone(this),
            );
        }
        state = LoadEliminationAbstractState::set_maps(state, object, *maps, Self::zone(this));
        Self::update_state(this, node, state)
    }

    pub unsafe fn reduce_compare_maps(this: *mut Self, node: *mut Node) -> Reduction {
        let maps = compare_maps_parameters_of(Node::op(node));
        let object = NodeProperties::get_value_input(node, 0);
        let effect = NodeProperties::get_effect_input(node, 0);
        let state = AbstractStateForEffectNodes::get(&raw const (*this).node_states, effect);
        if state.is_null() {
            return Reducer::no_change();
        }
        let mut object_maps = ZoneCompactSet::<MapRef>::new();
        if LoadEliminationAbstractState::lookup_maps(state, object, &raw mut object_maps) {
            if (*maps).contains(object_maps) {
                let value = JSGraph::true_constant(Self::jsgraph(this)).to_node_ptr();
                AdvancedReducer::replace_with_value(
                    this as *mut AdvancedReducer,
                    node,
                    value,
                    effect,
                    std::ptr::null_mut::<Node>(),
                );
                return AdvancedReducer::replace(value);
            }
            // TODO(turbofan): Compute the intersection.
        }
        Self::update_state(this, node, state)
    }

    pub unsafe fn reduce_ensure_writable_fast_elements(this: *mut Self, node: *mut Node) -> Reduction {
        let object = NodeProperties::get_value_input(node, 0);
        let elements = NodeProperties::get_value_input(node, 1);
        let effect = NodeProperties::get_effect_input(node, 0);
        let mut state = AbstractStateForEffectNodes::get(&raw const (*this).node_states, effect);
        if state.is_null() {
            return Reducer::no_change();
        }
        // Check if the {elements} already have the fixed array map.
        let mut elements_maps = ZoneCompactSet::<MapRef>::new();
        let fixed_array_maps = ZoneCompactSet::<MapRef>::with_handle(JSHeapBroker::fixed_array_map(Self::broker(this)));
        if LoadEliminationAbstractState::lookup_maps(state, elements, &raw mut elements_maps)
            && fixed_array_maps.contains(elements_maps)
        {
            AdvancedReducer::replace_with_value(
                this as *mut AdvancedReducer,
                node,
                elements,
                effect,
                std::ptr::null_mut::<Node>(),
            );
            return AdvancedReducer::replace(elements);
        }
        // We know that the resulting elements have the fixed array map.
        state = LoadEliminationAbstractState::set_maps(state, node, fixed_array_maps, Self::zone(this));
        // Kill the previous elements on {object}.
        state = LoadEliminationAbstractState::kill_field(
            state,
            object,
            Self::field_index_of_i32(offset_of!(JSObject, elements) as i32, TAGGED_SIZE),
            MaybeHandle::<Name>::new(),
            Self::zone(this),
        );
        // Add the new elements on {object}.
        state = LoadEliminationAbstractState::add_field(
            state,
            object,
            Self::field_index_of_i32(offset_of!(JSObject, elements) as i32, TAGGED_SIZE),
            LoadEliminationFieldInfo::with_value(
                node,
                MachineRepresentation::TaggedPointer,
                MaybeHandle::<Name>::new(),
                ConstFieldInfo::none(),
            ),
            Self::zone(this),
        );
        Self::update_state(this, node, state)
    }

    pub unsafe fn reduce_maybe_grow_fast_elements(this: *mut Self, node: *mut Node) -> Reduction {
        let params = *grow_fast_elements_parameters_of(Node::op(node));
        let object = NodeProperties::get_value_input(node, 0);
        let effect = NodeProperties::get_effect_input(node, 0);
        let mut state = AbstractStateForEffectNodes::get(&raw const (*this).node_states, effect);
        if state.is_null() {
            return Reducer::no_change();
        }
        if matches!(GrowFastElementsParameters::mode(&raw const params), GrowFastElementsMode::DoubleElements) {
            // We know that the resulting elements have the fixed double array map.
            state = LoadEliminationAbstractState::set_maps(
                state,
                node,
                ZoneCompactSet::<MapRef>::with_handle(JSHeapBroker::fixed_double_array_map(Self::broker(this))),
                Self::zone(this),
            );
        } else {
            // We know that the resulting elements have the fixed array map or the COW
            // version thereof (if we didn't grow and it was already COW before).
            let fixed_array_maps = ZoneCompactSet::<MapRef>::with_handles(
                initializer_list::<MapRef> {
                    __begin: &[
                        JSHeapBroker::fixed_array_map(Self::broker(this)),
                        JSHeapBroker::fixed_cow_array_map(Self::broker(this)),
                    ] as *const [MapRef; 2] as *const MapRef,
                    __size: 2,
                },
                Self::zone(this),
            );
            state = LoadEliminationAbstractState::set_maps(state, node, fixed_array_maps, Self::zone(this));
        }
        // Kill the previous elements on {object}.
        state = LoadEliminationAbstractState::kill_field(
            state,
            object,
            Self::field_index_of_i32(offset_of!(JSObject, elements) as i32, TAGGED_SIZE),
            MaybeHandle::<Name>::new(),
            Self::zone(this),
        );
        // Add the new elements on {object}.
        state = LoadEliminationAbstractState::add_field(
            state,
            object,
            Self::field_index_of_i32(offset_of!(JSObject, elements) as i32, TAGGED_SIZE),
            LoadEliminationFieldInfo::with_value(
                node,
                MachineRepresentation::TaggedPointer,
                MaybeHandle::<Name>::new(),
                ConstFieldInfo::none(),
            ),
            Self::zone(this),
        );
        Self::update_state(this, node, state)
    }

    pub unsafe fn reduce_transition_elements_kind(this: *mut Self, node: *mut Node) -> Reduction {
        let transition = *elements_transition_of(Node::op(node));
        let object = NodeProperties::get_value_input(node, 0);
        let source_map = ElementsTransition::source(&raw const transition);
        let target_map = ElementsTransition::target(&raw const transition);
        let effect = NodeProperties::get_effect_input(node, 0);
        let mut state = AbstractStateForEffectNodes::get(&raw const (*this).node_states, effect);
        if state.is_null() {
            return Reducer::no_change();
        }
        match ElementsTransition::mode(&raw const transition) {
            ElementsTransitionMode::FastTransition => {}
            ElementsTransitionMode::SlowTransition => {
                // Kill the elements as well.
                let alias_info = AliasStateInfo::with_map(state, object, source_map);
                state = LoadEliminationAbstractState::kill_field_alias_state_info(
                    state,
                    &raw const alias_info,
                    Self::field_index_of_i32(offset_of!(JSObject, elements) as i32, TAGGED_SIZE),
                    MaybeHandle::<Name>::new(),
                    Self::zone(this),
                );
            }
        }
        let mut object_maps = ZoneCompactSet::<MapRef>::new();
        if LoadEliminationAbstractState::lookup_maps(state, object, &raw mut object_maps) {
            if ZoneCompactSet::<MapRef>::with_handle(target_map).contains(object_maps) {
                // The {object} already has the {target_map}, so this TransitionElements
                // {node} is fully redundant (independent of what {source_map} is).
                return AdvancedReducer::replace(effect);
            }
            let a = ZoneCompactSet::<MapRef>::with_handle(source_map);
            if object_maps.contains(a) {
                ZoneCompactSet::<MapRef>::remove(&raw mut object_maps, source_map, Self::zone(this));
                ZoneCompactSet::<MapRef>::insert(&raw mut object_maps, target_map, Self::zone(this));
                let alias_info = AliasStateInfo::with_map(state, object, source_map);
                state = LoadEliminationAbstractState::kill_maps(state, &raw const alias_info, Self::zone(this));
                state = LoadEliminationAbstractState::set_maps(state, object, object_maps, Self::zone(this));
            }
        } else {
            let alias_info = AliasStateInfo::with_map(state, object, source_map);
            state = LoadEliminationAbstractState::kill_maps(state, &raw const alias_info, Self::zone(this));
        }
        Self::update_state(this, node, state)
    }

    pub unsafe fn reduce_transition_elements_kind_or_check_map(this: *mut Self, node: *mut Node) -> Reduction {
        let transition = *elements_transition_with_multiple_sources_of(Node::op(node));
        let object = NodeProperties::get_value_input(node, 0);
        let source_maps = ElementsTransitionWithMultipleSources::sources(&raw const transition);
        let target_map = ElementsTransitionWithMultipleSources::target(&raw const transition);
        let effect = NodeProperties::get_effect_input(node, 0);
        let mut state = AbstractStateForEffectNodes::get(&raw const (*this).node_states, effect);
        if state.is_null() {
            return Reducer::no_change();
        }
        let mut begin = ZoneCompactSet::<MapRef>::begin(source_maps);
        let end = ZoneCompactSet::<MapRef>::end(source_maps);
        while begin.ne(end) {
            let source_map = begin.deref();
            if !is_simple_map_change_transition(
                MapRef::elements_kind(&raw const source_map),
                MapRef::elements_kind(&raw const target_map),
            ) {
                // Kill the elements as well.
                let alias_info = AliasStateInfo::with_map(state, object, source_map);
                state = LoadEliminationAbstractState::kill_field_alias_state_info(
                    state,
                    &raw const alias_info,
                    Self::field_index_of_i32(offset_of!(JSObject, elements) as i32, TAGGED_SIZE),
                    MaybeHandle::<Name>::new(),
                    Self::zone(this),
                );
            }
            ZoneCompactSetConstIterator::inc(&raw mut begin);
        }
        let mut object_maps = ZoneCompactSet::<MapRef>::new();
        if LoadEliminationAbstractState::lookup_maps(state, object, &raw mut object_maps) {
            if ZoneCompactSet::<MapRef>::with_handle(target_map).contains(object_maps) {
                // The {object} already has the {target_map}, so this TransitionElements
                // {node} is fully redundant (independent of what {source_map} is).
                return AdvancedReducer::replace(effect);
            }
            let mut begin_2 = ZoneCompactSet::<MapRef>::begin(source_maps);
            let end_2 = ZoneCompactSet::<MapRef>::end(source_maps);
            while begin_2.ne(end_2) {
                let source_map = begin_2.deref();
                let a = ZoneCompactSet::<MapRef>::with_handle(source_map);
                if object_maps.contains(a) {
                    ZoneCompactSet::<MapRef>::remove(&raw mut object_maps, source_map, Self::zone(this));
                    ZoneCompactSet::<MapRef>::insert(&raw mut object_maps, target_map, Self::zone(this));
                    let alias_info = AliasStateInfo::with_map(state, object, source_map);
                    state = LoadEliminationAbstractState::kill_maps(state, &raw const alias_info, Self::zone(this));
                    state = LoadEliminationAbstractState::set_maps(state, object, object_maps, Self::zone(this));
                }
                ZoneCompactSetConstIterator::inc(&raw mut begin_2);
            }
        } else {
            let mut begin_2 = ZoneCompactSet::<MapRef>::begin(source_maps);
            let end_2 = ZoneCompactSet::<MapRef>::end(source_maps);
            while begin_2.ne(end_2) {
                let source_map = begin_2.deref();
                let alias_info = AliasStateInfo::with_map(state, object, source_map);
                state = LoadEliminationAbstractState::kill_maps(state, &raw const alias_info, Self::zone(this));
                ZoneCompactSetConstIterator::inc(&raw mut begin_2);
            }
        }
        state = LoadEliminationAbstractState::set_maps(
            state,
            object,
            ZoneCompactSet::<MapRef>::with_handle(target_map),
            Self::zone(this),
        );
        Self::update_state(this, node, state)
    }

    pub unsafe fn reduce_transition_and_store_element(this: *mut Self, node: *mut Node) -> Reduction {
        let object = NodeProperties::get_value_input(node, 0);
        let double_map = double_map_parameter_of(Node::op(node));
        let fast_map = fast_map_parameter_of(Node::op(node));
        let effect = NodeProperties::get_effect_input(node, 0);
        let mut state = AbstractStateForEffectNodes::get(&raw const (*this).node_states, effect);
        if state.is_null() {
            return Reducer::no_change();
        }
        // We need to add the double and fast maps to the set of possible maps for
        // this object, because we don't know which of those we'll transition to.
        // Additionally, we should kill all alias information.
        let mut object_maps = ZoneCompactSet::<MapRef>::new();
        if LoadEliminationAbstractState::lookup_maps(state, object, &raw mut object_maps) {
            ZoneCompactSet::<MapRef>::insert(&raw mut object_maps, double_map, Self::zone(this));
            ZoneCompactSet::<MapRef>::insert(&raw mut object_maps, fast_map, Self::zone(this));
            state = LoadEliminationAbstractState::kill_maps_node(state, object, Self::zone(this));
            state = LoadEliminationAbstractState::set_maps(state, object, object_maps, Self::zone(this));
        }
        // Kill the elements as well.
        state = LoadEliminationAbstractState::kill_field(
            state,
            object,
            Self::field_index_of_i32(offset_of!(JSObject, elements) as i32, TAGGED_SIZE),
            MaybeHandle::<Name>::new(),
            Self::zone(this),
        );
        Self::update_state(this, node, state)
    }

    pub unsafe fn reduce_load_field(this: *mut Self, node: *mut Node, access: *const FieldAccess) -> Reduction {
        let object = NodeProperties::get_value_input(node, 0);
        let mut effect = NodeProperties::get_effect_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        let mut state = AbstractStateForEffectNodes::get(&raw const (*this).node_states, effect);
        if state.is_null() {
            return Reducer::no_change();
        }
        if (*access).offset as usize == offset_of!(HeapObject, map)
            && matches!((*access).base_is_tagged, BaseTaggedness::TaggedBase)
        {
            let mut object_maps = ZoneCompactSet::<MapRef>::new();
            if LoadEliminationAbstractState::lookup_maps(state, object, &raw mut object_maps) && object_maps.size() == 1
            {
                let value = JSGraph::heap_constant_no_hole(
                    Self::jsgraph(this),
                    Handle::<HeapObject>::from_handle::<Map>(MapRef::object(&object_maps.index(0))),
                );
                NodeProperties::set_type(value, Type::other_internal());
                AdvancedReducer::replace_with_value(
                    this as *mut AdvancedReducer,
                    node,
                    value,
                    effect,
                    std::ptr::null_mut::<Node>(),
                );
                return AdvancedReducer::replace(value);
            }
        } else {
            let field_index = Self::field_index_of(access);
            if field_index.ne(IndexRange::invalid()) {
                let representation = (*access).machine_type.representation();
                let mut lookup_result =
                    LoadEliminationAbstractState::lookup_field(state, object, field_index, (*access).const_field_info);
                if lookup_result.is_null() && (*access).const_field_info.is_const() {
                    // If the access is const and we didn't find anything, also try to look
                    // up information from mutable stores
                    lookup_result =
                        LoadEliminationAbstractState::lookup_field(state, object, field_index, ConstFieldInfo::none());
                }
                if !lookup_result.is_null() {
                    // Make sure we don't reuse values that were recorded with a different
                    // representation or resurrect dead {replacement} nodes.
                    let mut replacement = (*lookup_result).value;
                    if is_compatible(representation, (*lookup_result).representation) && !Node::is_dead(replacement) {
                        // Introduce a type_guard if the type of the {replacement} node is not
                        // a subtype of the original {node}'s type.
                        if !Type::is(&NodeProperties::get_type(replacement), NodeProperties::get_type(node)) {
                            let replacement_type = Type::intersect(
                                NodeProperties::get_type(node),
                                NodeProperties::get_type(replacement),
                                TFGraph::zone(Self::graph(this)),
                            );
                            effect = TFGraph::new_node_node_node_operator_3(
                                Self::graph(this),
                                CommonOperatorBuilder::type_guard(Self::common(this), replacement_type),
                                replacement,
                                effect,
                                control,
                            );
                            replacement = effect;
                            NodeProperties::set_type(replacement, replacement_type);
                        }
                        AdvancedReducer::replace_with_value(
                            this as *mut AdvancedReducer,
                            node,
                            replacement,
                            effect,
                            std::ptr::null_mut::<Node>(),
                        );
                        return AdvancedReducer::replace(replacement);
                    }
                }
                let info = LoadEliminationFieldInfo::with_value(
                    node,
                    representation,
                    (*access).name,
                    (*access).const_field_info,
                );
                state = LoadEliminationAbstractState::add_field(state, object, field_index, info, Self::zone(this));
            }
        }
        if (*access).map.has_value() {
            state = LoadEliminationAbstractState::set_maps(
                state,
                node,
                ZoneCompactSet::<MapRef>::with_handle((*access).map.deref()),
                Self::zone(this),
            );
        }
        Self::update_state(this, node, state)
    }

    pub unsafe fn reduce_store_field(this: *mut Self, node: *mut Node, access: *const FieldAccess) -> Reduction {
        let object = NodeProperties::get_value_input(node, 0);
        let new_value = NodeProperties::get_value_input(node, 1);
        let effect = NodeProperties::get_effect_input(node, 0);
        let mut state = AbstractStateForEffectNodes::get(&raw const (*this).node_states, effect);
        if state.is_null() {
            return Reducer::no_change();
        }
        if (*access).offset as usize == offset_of!(HeapObject, map)
            && matches!((*access).base_is_tagged, BaseTaggedness::TaggedBase)
        {
            // Kill all potential knowledge about the {object}s map.
            state = LoadEliminationAbstractState::kill_maps_node(state, object, Self::zone(this));
            let new_value_type = NodeProperties::get_type(new_value);
            if new_value_type.is_heap_constant() {
                // Record the new {object} map information.
                let object_maps = ZoneCompactSet::<MapRef>::with_handle(ObjectRef::as_map(
                    &HeapConstantType::ref_(Type::as_heap_constant(&raw const new_value_type)).base,
                ));
                state = LoadEliminationAbstractState::set_maps(state, object, object_maps, Self::zone(this));
            }
        } else {
            let field_index = Self::field_index_of(access);
            if field_index.ne(IndexRange::invalid()) {
                let is_const_store = (*access).const_field_info.is_const();
                let representation = (*access).machine_type.representation();
                let lookup_result =
                    LoadEliminationAbstractState::lookup_field(state, object, field_index, (*access).const_field_info);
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
                    let incompatible_representation = !(*lookup_result).name.base.is_null()
                        && !is_compatible(representation, (*lookup_result).representation);
                    let illegal_double_const_store = is_const_store && !(*access).is_store_in_literal;
                    if incompatible_representation || illegal_double_const_store {
                        let control = NodeProperties::get_control_input(node, 0);
                        let unreachable = TFGraph::new_node_node_operator_node(
                            Self::graph(this),
                            CommonOperatorBuilder::unreachable(Self::common(this)),
                            effect,
                            control,
                        );
                        return AdvancedReducer::replace(unreachable);
                    }
                    if (*lookup_result).value == new_value {
                        // This store is fully redundant.
                        return AdvancedReducer::replace(effect);
                    }
                }
                // Kill all potentially aliasing fields and record the new value.
                let mut new_info = LoadEliminationFieldInfo::with_value(
                    new_value,
                    representation,
                    (*access).name,
                    (*access).const_field_info,
                );
                if is_const_store && (*access).is_store_in_literal {
                    // We only kill const information when there is a chance that we
                    // previously stored information about the given const field (namely,
                    // when we observe const stores to literals).
                    state =
                        LoadEliminationAbstractState::kill_const_field(state, object, field_index, Self::zone(this));
                }
                state = LoadEliminationAbstractState::kill_field(
                    state,
                    object,
                    field_index,
                    (*access).name,
                    Self::zone(this),
                );
                state = LoadEliminationAbstractState::add_field(state, object, field_index, new_info, Self::zone(this));
                if is_const_store {
                    // For const stores, we track information in both the const and the
                    // mutable world to guard against field accesses that should have
                    // been marked const, but were not.
                    new_info.const_field_info = ConstFieldInfo::none();
                    state =
                        LoadEliminationAbstractState::add_field(state, object, field_index, new_info, Self::zone(this));
                }
            } else {
                // Unsupported store_field operator.
                state = LoadEliminationAbstractState::kill_fields(state, object, (*access).name, Self::zone(this));
            }
        }
        Self::update_state(this, node, state)
    }

    pub unsafe fn reduce_load_element(this: *mut Self, node: *mut Node) -> Reduction {
        let object = NodeProperties::get_value_input(node, 0);
        let index = NodeProperties::get_value_input(node, 1);
        let effect = NodeProperties::get_effect_input(node, 0);
        let mut state = AbstractStateForEffectNodes::get(&raw const (*this).node_states, effect);
        if state.is_null() {
            return Reducer::no_change();
        }
        // Only handle loads that do not require truncations.
        let access = element_access_of(Node::op(node));
        match (*access).machine_type.representation() {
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
                let replacement = LoadEliminationAbstractState::lookup_element(
                    state,
                    object,
                    index,
                    (*access).machine_type.representation(),
                );
                if !replacement.is_null() {
                    // Make sure we don't resurrect dead {replacement} nodes.
                    // Skip lowering if the type of the {replacement} node is not a subtype
                    // of the original {node}'s type.
                    // TODO(turbofan): We should insert a {TypeGuard} for the intersection
                    // of these two types here once we properly handle {Type::None}
                    // everywhere.
                    if !Node::is_dead(replacement)
                        && Type::is(&NodeProperties::get_type(replacement), NodeProperties::get_type(node))
                    {
                        AdvancedReducer::replace_with_value(
                            this as *mut AdvancedReducer,
                            node,
                            replacement,
                            effect,
                            std::ptr::null_mut::<Node>(),
                        );
                        return AdvancedReducer::replace(replacement);
                    }
                }
                state = LoadEliminationAbstractState::add_element(
                    state,
                    object,
                    index,
                    node,
                    (*access).machine_type.representation(),
                    Self::zone(this),
                );
                return Self::update_state(this, node, state);
            }
        }
        Reducer::no_change()
    }

    pub unsafe fn reduce_store_element(this: *mut Self, node: *mut Node) -> Reduction {
        let access = element_access_of(Node::op(node));
        let object = NodeProperties::get_value_input(node, 0);
        let index = NodeProperties::get_value_input(node, 1);
        let new_value = NodeProperties::get_value_input(node, 2);
        let effect = NodeProperties::get_effect_input(node, 0);
        let mut state = AbstractStateForEffectNodes::get(&raw const (*this).node_states, effect);
        if state.is_null() {
            return Reducer::no_change();
        }
        let old_value =
            LoadEliminationAbstractState::lookup_element(state, object, index, (*access).machine_type.representation());
        if old_value == new_value {
            // This store is fully redundant.
            return AdvancedReducer::replace(effect);
        }
        // Kill all potentially aliasing elements.
        state = LoadEliminationAbstractState::kill_element(state, object, index, Self::zone(this));
        // Only record the new value if the store doesn't have an implicit truncation.
        match (*access).machine_type.representation() {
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
                state = LoadEliminationAbstractState::add_element(
                    state,
                    object,
                    index,
                    new_value,
                    (*access).machine_type.representation(),
                    Self::zone(this),
                );
            }
        }
        Self::update_state(this, node, state)
    }

    pub unsafe fn reduce_store_typed_element(this: *mut Self, node: *mut Node) -> Reduction {
        let effect = NodeProperties::get_effect_input(node, 0);
        let state = AbstractStateForEffectNodes::get(&raw const (*this).node_states, effect);
        if state.is_null() {
            return Reducer::no_change();
        }
        Self::update_state(this, node, state)
    }

    pub unsafe fn update_state_for_phi(
        this: *mut Self,
        state: *const LoadEliminationAbstractState,
        effect_phi: *mut Node,
        phi: *mut Node,
    ) -> *const LoadEliminationAbstractState {
        let predecessor_count = Node::input_count(phi).wrapping_sub(1);
        // TODO(jarin) Consider doing a union here. At the moment, we just keep this
        // consistent with AbstractState::Merge.

        // Check if all the inputs have the same maps.
        let mut input_state = AbstractStateForEffectNodes::get(
            &raw const (*this).node_states,
            NodeProperties::get_effect_input(effect_phi, 0),
        );
        let mut object_maps = ZoneCompactSet::<MapRef>::new();
        if !LoadEliminationAbstractState::lookup_maps(input_state, Node::input_at(phi, 0), &raw mut object_maps) {
            return state;
        }
        for i in 1..predecessor_count {
            input_state = AbstractStateForEffectNodes::get(
                &raw const (*this).node_states,
                NodeProperties::get_effect_input(effect_phi, i),
            );
            let mut input_maps = ZoneCompactSet::<MapRef>::new();
            if !LoadEliminationAbstractState::lookup_maps(input_state, Node::input_at(phi, i), &raw mut input_maps) {
                return state;
            }
            if zone_compact_set::ne(input_maps, object_maps) {
                return state;
            }
        }
        LoadEliminationAbstractState::set_maps(state, phi, object_maps, Self::zone(this))
    }

    pub unsafe fn reduce_effect_phi(this: *mut Self, node: *mut Node) -> Reduction {
        let effect0 = NodeProperties::get_effect_input(node, 0);
        let control = NodeProperties::get_control_input(node, 0);
        let state0 = AbstractStateForEffectNodes::get(&raw const (*this).node_states, effect0);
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
            if AbstractStateForEffectNodes::get(&raw const (*this).node_states, effect).is_null() {
                return Reducer::no_change();
            }
        }
        // Make a copy of the first input's state and merge with the state
        // from other inputs.
        let state = Zone::make_with_args::<LoadEliminationAbstractState>(Self::zone(this), state0);
        for i in 1..input_count {
            let input = NodeProperties::get_effect_input(node, i);
            LoadEliminationAbstractState::merge(
                state,
                AbstractStateForEffectNodes::get(&raw const (*this).node_states, input),
                Self::zone(this),
            );
        }
        // For each phi, try to compute the new state for the phi from
        // the inputs.
        let mut state_with_phis = state as *const LoadEliminationAbstractState;
        let range = Node::uses(control);
        let mut begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let use_ = begin.deref();
            if matches!(Node::opcode(use_), IrOpcodeValue::Phi) {
                state_with_phis = Self::update_state_for_phi(this, state_with_phis, node, use_);
            }
            UsesConstIterator::inc(&raw mut begin);
        }
        Self::update_state(this, node, state_with_phis)
    }

    pub unsafe fn reduce_start(this: *mut Self, node: *mut Node) -> Reduction {
        Self::update_state(this, node, Self::empty_state())
    }

    pub unsafe fn reduce_other_node(this: *mut Self, node: *mut Node) -> Reduction {
        if Operator::effect_input_count(Node::op(node)) == 1 {
            if Operator::effect_output_count(Node::op(node)) == 1 {
                let effect = NodeProperties::get_effect_input(node, 0);
                let mut state = AbstractStateForEffectNodes::get(&raw const (*this).node_states, effect);
                // If we do not know anything about the predecessor, do not propagate
                // just yet because we will have to recompute anyway once we compute
                // the predecessor.
                if state.is_null() {
                    return Reducer::no_change();
                }
                // Check if this {node} has some uncontrolled side effects.
                if !Operator::has_property(Node::op(node), OperatorProperty::NoWrite) {
                    state = LoadEliminationAbstractState::kill_all(state, Self::zone(this));
                }
                return Self::update_state(this, node, state);
            } else {
                // Effect terminators should be handled specially.
                return Reducer::no_change();
            }
        }
        Reducer::no_change()
    }

    pub unsafe fn update_state(
        this: *mut Self,
        node: *mut Node,
        state: *const LoadEliminationAbstractState,
    ) -> Reduction {
        let original = AbstractStateForEffectNodes::get(&raw const (*this).node_states, node);
        // Only signal that the {node} has Changed, if the information about {state}
        // has changed wrt. the {original}.
        if state != original {
            if original.is_null() || !LoadEliminationAbstractState::equals(state, original) {
                AbstractStateForEffectNodes::set(&raw mut (*this).node_states, node, state);
                return Reducer::changed(node);
            }
        }
        Reducer::no_change()
    }

    pub unsafe fn compute_loop_state_for_store_field(
        this: *const Self,
        current: *mut Node,
        mut state: *const LoadEliminationAbstractState,
        access: *const FieldAccess,
    ) -> *const LoadEliminationAbstractState {
        let object = NodeProperties::get_value_input(current, 0);
        if (*access).offset as usize == offset_of!(HeapObject, map) {
            // Invalidate what we know about the {object}s map.
            state = LoadEliminationAbstractState::kill_maps_node(state, object, Self::zone(this));
        } else {
            let field_index = Self::field_index_of(access);
            if field_index.eq(IndexRange::invalid()) {
                state = LoadEliminationAbstractState::kill_fields(state, object, (*access).name, Self::zone(this));
            } else {
                state = LoadEliminationAbstractState::kill_field(
                    state,
                    object,
                    field_index,
                    (*access).name,
                    Self::zone(this),
                );
            }
        }
        state
    }

    pub unsafe fn compute_loop_state(
        this: *const Self,
        node: *mut Node,
        mut state: *const LoadEliminationAbstractState,
    ) -> *const LoadEliminationAbstractState {
        let control = NodeProperties::get_control_input(node, 0);
        // Allocate zone data structures in a temporary zone with a lifetime limited
        // to this function to avoid blowing up the size of the stage-global zone.
        rt::object!(temp_zone = Zone::construct(Zone::allocator(Self::zone(this)), c"Temporary scoped zone".as_ptr()));
        let mut element_transitions_ = ZoneVector::<TransitionElementsKindInfo>::new(temp_zone);
        rt::scoped!(ZoneQueue<*mut Node>, queue = ZoneQueue::<*mut Node>::new(temp_zone));
        rt::object!(visited = ZoneSetNode::construct(temp_zone));
        SetNodePtrZoneAllocator::insert::<
            __tree_node<*mut Node, *mut Node>,
            LessVoid,
            __lazy_synth_three_way_comparator<LessVoid, *mut Node>,
            __lazy_synth_three_way_comparator<LessVoid, *mut Node>,
        >(visited as *mut SetNodePtrZoneAllocator, &raw const node);
        {
            let mut i: i32 = 1;
            while i < Node::input_count(control) {
                QueueNodePtrZoneDeque::push_move_move::<64>(&raw mut queue.base, &mut Node::input_at(node, i));
                i += 1;
            }
        }
        while !QueueNodePtrZoneDeque::empty_2(&raw const queue.base) {
            let current = *QueueNodePtrZoneDeque::front_2(&raw mut queue.base);
            QueueNodePtrZoneDeque::pop::<64>(&raw mut queue.base);
            if tree::eq_tree_const_iterator::<*mut Node, __tree_node<*mut Node, *mut Node>>(
                SetNodePtrZoneAllocator::find::<
                    __tree_node<*mut Node, *mut Node>,
                    LessVoid,
                    __lazy_synth_three_way_comparator<LessVoid, *mut Node>,
                >(visited as *mut SetNodePtrZoneAllocator, &raw const current),
                SetNodePtrZoneAllocator::end(visited as *mut SetNodePtrZoneAllocator),
            ) {
                SetNodePtrZoneAllocator::insert::<
                    __tree_node<*mut Node, *mut Node>,
                    LessVoid,
                    __lazy_synth_three_way_comparator<LessVoid, *mut Node>,
                    __lazy_synth_three_way_comparator<LessVoid, *mut Node>,
                >(visited as *mut SetNodePtrZoneAllocator, &raw const current);
                if !Operator::has_property(Node::op(current), OperatorProperty::NoWrite) {
                    match Node::opcode(current) {
                        IrOpcodeValue::EnsureWritableFastElements => {
                            let object = NodeProperties::get_value_input(current, 0);
                            state = LoadEliminationAbstractState::kill_field(
                                state,
                                object,
                                Self::field_index_of_i32(offset_of!(JSObject, elements) as i32, TAGGED_SIZE),
                                MaybeHandle::<Name>::new(),
                                Self::zone(this),
                            );
                        }
                        IrOpcodeValue::MaybeGrowFastElements => {
                            let object = NodeProperties::get_value_input(current, 0);
                            state = LoadEliminationAbstractState::kill_field(
                                state,
                                object,
                                Self::field_index_of_i32(offset_of!(JSObject, elements) as i32, TAGGED_SIZE),
                                MaybeHandle::<Name>::new(),
                                Self::zone(this),
                            );
                        }
                        IrOpcodeValue::TransitionElementsKind => {
                            let transition = *elements_transition_of(Node::op(current));
                            let object = NodeProperties::get_value_input(current, 0);
                            let mut object_maps = ZoneCompactSet::<MapRef>::new();
                            if !LoadEliminationAbstractState::lookup_maps(state, object, &raw mut object_maps)
                                || !ZoneCompactSet::<MapRef>::with_handle(ElementsTransition::target(
                                    &raw const transition,
                                ))
                                .contains(object_maps)
                            {
                                ZoneVector::<TransitionElementsKindInfo>::push_back_move(
                                    &raw mut element_transitions_,
                                    &mut TransitionElementsKindInfo { transition, object },
                                );
                            }
                        }
                        IrOpcodeValue::TransitionElementsKindOrCheckMap => {
                            let transition = *elements_transition_with_multiple_sources_of(Node::op(current));
                            let object = NodeProperties::get_value_input(current, 0);
                            let mut object_maps = ZoneCompactSet::<MapRef>::new();
                            let target = ElementsTransitionWithMultipleSources::target(&raw const transition);
                            if !LoadEliminationAbstractState::lookup_maps(state, object, &raw mut object_maps)
                                || !ZoneCompactSet::<MapRef>::with_handle(target).contains(object_maps)
                            {
                                let range = ElementsTransitionWithMultipleSources::sources(&raw const transition);
                                let mut begin = ZoneCompactSet::<MapRef>::begin(range);
                                let end = ZoneCompactSet::<MapRef>::end(range);
                                while begin.ne(end) {
                                    let source = begin.deref();
                                    let mode: ElementsTransitionMode = if is_simple_map_change_transition(
                                        MapRef::elements_kind(&raw const source),
                                        MapRef::elements_kind(&raw const target),
                                    ) {
                                        ElementsTransitionMode::FastTransition
                                    } else {
                                        ElementsTransitionMode::SlowTransition
                                    };
                                    ZoneVector::<TransitionElementsKindInfo>::push_back_move(
                                        &raw mut element_transitions_,
                                        &mut TransitionElementsKindInfo {
                                            transition: ElementsTransition::new(mode, source, target),
                                            object,
                                        },
                                    );
                                    ZoneCompactSetConstIterator::inc(&raw mut begin);
                                }
                            }
                        }
                        IrOpcodeValue::TransitionAndStoreElement => {
                            let object = NodeProperties::get_value_input(current, 0);
                            // Invalidate what we know about the {object}s map.
                            state = LoadEliminationAbstractState::kill_maps_node(state, object, Self::zone(this));
                            // Kill the elements as well.
                            state = LoadEliminationAbstractState::kill_field(
                                state,
                                object,
                                Self::field_index_of_i32(offset_of!(JSObject, elements) as i32, TAGGED_SIZE),
                                MaybeHandle::<Name>::new(),
                                Self::zone(this),
                            );
                        }
                        IrOpcodeValue::StoreField => {
                            let access = *field_access_of(Node::op(current));
                            state = Self::compute_loop_state_for_store_field(this, current, state, &raw const access);
                        }
                        IrOpcodeValue::StoreElement => {
                            let object = NodeProperties::get_value_input(current, 0);
                            let index = NodeProperties::get_value_input(current, 1);
                            state = LoadEliminationAbstractState::kill_element(state, object, index, Self::zone(this));
                        }
                        IrOpcodeValue::CheckMaps => {
                            let p = check_maps_parameters_of(Node::op(current));
                            if bitand::<CheckMapsFlag>(
                                CheckMapsParameters::flags(p),
                                bitor_check_maps_flag(
                                    CheckMapsFlag::TryMigrateInstance,
                                    CheckMapsFlag::TryMigrateInstanceAndDeopt,
                                ),
                            )
                            .to_u8()
                                != 0
                            {
                                let object = NodeProperties::get_value_input(current, 0);
                                state = LoadEliminationAbstractState::kill_fields(
                                    state,
                                    object,
                                    MaybeHandle::<Name>::new(),
                                    Self::zone(this),
                                );
                                state = LoadEliminationAbstractState::kill_const_field(
                                    state,
                                    object,
                                    IndexRange::with_begin(0, Self::MAX_TRACKED_FIELDS_PER_OBJECT as i32),
                                    Self::zone(this),
                                );
                            }
                        }
                        IrOpcodeValue::StoreTypedElement => {
                            // Doesn't affect anything we track with the state currently.
                        }
                        _ => return LoadEliminationAbstractState::kill_all(state, Self::zone(this)),
                    }
                }
                let mut i: i32 = 0;
                while i < Operator::effect_input_count(Node::op(current)) {
                    QueueNodePtrZoneDeque::push_move_move::<64>(
                        &raw mut queue.base,
                        &mut NodeProperties::get_effect_input(current, i),
                    );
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
            for t in rt::each(
                ZoneVector::<TransitionElementsKindInfo>::begin(&raw mut element_transitions_),
                ZoneVector::<TransitionElementsKindInfo>::end(&raw mut element_transitions_),
            ) {
                let alias_info = AliasStateInfo::with_map(
                    state,
                    (*t).object,
                    ElementsTransition::source(&raw const (*t).transition),
                );
                state = LoadEliminationAbstractState::kill_maps(state, &raw const alias_info, Self::zone(this));
            }
        }
        for t in rt::each(
            ZoneVector::<TransitionElementsKindInfo>::begin(&raw mut element_transitions_),
            ZoneVector::<TransitionElementsKindInfo>::end(&raw mut element_transitions_),
        ) {
            match ElementsTransition::mode(&raw const (*t).transition) {
                ElementsTransitionMode::FastTransition => {}
                ElementsTransitionMode::SlowTransition => {
                    let alias_info = AliasStateInfo::with_map(
                        state,
                        (*t).object,
                        ElementsTransition::source(&raw const (*t).transition),
                    );
                    state = LoadEliminationAbstractState::kill_field_alias_state_info(
                        state,
                        &raw const alias_info,
                        Self::field_index_of_i32(offset_of!(JSObject, elements) as i32, TAGGED_SIZE),
                        MaybeHandle::<Name>::new(),
                        Self::zone(this),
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
    pub object: *mut Node,
}

impl LoadElimination {
    pub unsafe fn field_index_of_i32(offset: i32, representation_size: i32) -> IndexRange {
        let field_index = offset / TAGGED_SIZE - 1;
        IndexRange::with_begin(field_index, representation_size / TAGGED_SIZE)
    }

    pub unsafe fn field_index_of(access: *const FieldAccess) -> IndexRange {
        let rep = (*access).machine_type.representation();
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
        if representation_size < TAGGED_SIZE {
            return IndexRange::invalid();
        }
        if !matches!((*access).base_is_tagged, BaseTaggedness::TaggedBase) {
            // We currently only track tagged objects.
            return IndexRange::invalid();
        }
        Self::field_index_of_i32((*access).offset, representation_size)
    }

    pub unsafe fn common(this: *const Self) -> *mut CommonOperatorBuilder {
        MachineGraph::common(Self::jsgraph(this) as *const MachineGraph)
    }

    pub unsafe fn graph(this: *const Self) -> *mut TFGraph {
        MachineGraph::graph(Self::jsgraph(this) as *const MachineGraph)
    }

    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { JSGraph::isolate(Self::jsgraph(this)) }

    pub unsafe fn factory(this: *const Self) -> *mut Factory { JSGraph::factory(Self::jsgraph(this)) }
}
