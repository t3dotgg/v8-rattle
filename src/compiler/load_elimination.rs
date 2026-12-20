// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/load-elimination.cc, src/compiler/load-elimination.h

use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::imports::cout;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__ostream::basic_ostream::endl_i8_char_traits_i8;
use crate::lib::__tree::{
    __Cr___tree_node_c55ed, __Cr_op_eq_T_T_750d1, __tree_const_iterator_5906, __tree_const_iterator_fb22,
    __tree_node_f711,
};
use crate::lib::__utility::pair::{
    __Cr_make_pair_T_T_525_01d95, __Cr_make_pair_T_T_525_9be21, pair_Node_ptr_ZoneCompactSet_MapRef,
};
use crate::lib::array::__Cr_array_b7f31;
use crate::lib::initializer_list::initializer_list;
use crate::lib::map::{
    __Cr_op_eq_T_T_70eaf, __Cr_op_ne_T_T_02a41, __map_const_iterator, map_Node_ptr_06b6, map_Node_ptr_30b0,
};
use crate::lib::queue::queue_Node_ptr_ZoneDeque_Node_ptr;
use crate::lib::set::set_Node_ptr_085b;
use crate::opaque::__value_type_Node_ptr_ZoneCompactSet_MapRef;
use crate::src::base::flags::base_op_and_T_T_19eff;
use crate::src::base::logging::V8_Fatal;
use crate::src::codegen::machine_type::{
    ElementSizeInBytes, IsAnyTagged, MachineReprToString, MachineRepresentation, machine_representation,
};
use crate::src::common::globals::kTaggedSize;
use crate::src::compiler::common_operator::CommonOperatorBuilder;
use crate::src::compiler::globals::kTaggedBase;
use crate::src::compiler::graph_reducer::{AdvancedReducer, AdvancedReducer_Editor, Reducer, Reduction};
use crate::src::compiler::heap_refs::{MapRef, ObjectData, ObjectRef, OptionalRef, op_ne};
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::compiler::machine_graph::MachineGraph;
use crate::src::compiler::node::{Node, Node_Uses_const_iterator};
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcode;
use crate::src::compiler::operator::Operator;
use crate::src::compiler::simplified_operator::{
    CheckMapsParameters, CheckMapsParametersOf, CompareMapsParametersOf, ConstFieldInfo, DoubleMapParameterOf,
    ElementAccessOf, ElementsTransition, ElementsTransitionOf, ElementsTransitionWithMultipleSources,
    ElementsTransitionWithMultipleSourcesOf, ElementsTransition_Mode, FastMapParameterOf, FieldAccess, FieldAccessOf,
    GrowFastElementsParameters, GrowFastElementsParametersOf, MapGuardMapsOf, check_maps_flag, grow_fast_elements_mode,
    op_eq_ConstFieldInfo_ref, op_or,
};
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turbofan_types::{HeapConstantType, Type};
use crate::src::copies::lib::map::{op_eq_Node_ptr_630d, op_eq_Node_ptr_f5e4};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::Handle;
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::heap::factory::Factory;
use crate::src::objects::elements_kind::IsSimpleMapChangeTransition;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::objects::{Brief, op_shl};
use crate::src::utils::ostreams::StdoutStream;
use crate::src::utils::utils::PrintF;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_compact_set::{ZoneCompactSet, ZoneCompactSet_MapRef_const_iterator, op_eq};
use crate::src::zone::zone_containers::{
    ZoneMap_Node_ptr_ZoneCompactSet_MapRef, ZoneQueue, ZoneSet_Node_ptr, ZoneVector,
    internal_ZoneMap_Node_ptr_FieldInfo_80d7f,
};
use rt::offset_of;

pub unsafe fn IsRename(node: *mut Node) -> bool {
    match Node::opcode(node) {
        IrOpcode::kCheckHeapObject | IrOpcode::kFinishRegion | IrOpcode::kTypeGuard => !Node::IsDead(node),
        _ => false,
    }
}

pub unsafe fn ResolveRenames(mut node: *mut Node) -> *mut Node {
    while IsRename(node) {
        node = Node::InputAt(node, 0);
    }
    node
}

pub unsafe fn MayAlias(a: *mut Node, b: *mut Node) -> bool {
    if a == b {
        return true;
    }
    if !Type::Maybe(&NodeProperties::GetType(a), NodeProperties::GetType(b)) {
        return false;
    } else if IsRename(b) {
        return MayAlias(a, Node::InputAt(b, 0));
    } else if IsRename(a) {
        return MayAlias(Node::InputAt(a, 0), b);
    } else if Node::opcode(b) == IrOpcode::kAllocate {
        match Node::opcode(a) {
            IrOpcode::kAllocate | IrOpcode::kHeapConstant | IrOpcode::kParameter => return false,
            _ => {}
        }
    } else if Node::opcode(a) == IrOpcode::kAllocate {
        match Node::opcode(b) {
            IrOpcode::kHeapConstant | IrOpcode::kParameter => return false,
            _ => {}
        }
    }
    true
}

pub unsafe fn MustAlias(a: *mut Node, b: *mut Node) -> bool { ResolveRenames(a) == ResolveRenames(b) }

impl LoadElimination {
    pub unsafe fn Reduce(this: *mut Self, node: *mut Node) -> Reduction {
        if (*v8_flags.p()).trace_turbo_load_elimination.to_bool() {
            if Operator::EffectInputCount(Node::op(node)) > 0 {
                PrintF(c" visit #%d:%s".as_ptr(), rt::va!(Node::id(node), Operator::mnemonic(Node::op(node))));
                if Operator::ValueInputCount(Node::op(node)) > 0 {
                    PrintF(c"(".as_ptr(), rt::va!());
                    let mut i: i32 = 0;
                    while i < Operator::ValueInputCount(Node::op(node)) {
                        if i > 0 {
                            PrintF(c", ".as_ptr(), rt::va!());
                        }
                        let value = NodeProperties::GetValueInput(node, i);
                        PrintF(c"#%d:%s".as_ptr(), rt::va!(Node::id(value), Operator::mnemonic(Node::op(value))));
                        i = i.wrapping_add(1);
                    }
                    PrintF(c")".as_ptr(), rt::va!());
                }
                PrintF(c"\n".as_ptr(), rt::va!());
                let mut i: i32 = 0;
                while i < Operator::EffectInputCount(Node::op(node)) {
                    let effect = NodeProperties::GetEffectInput(node, i);
                    let state =
                        LoadElimination_AbstractStateForEffectNodes::Get(&raw const (*this).node_states_, effect);
                    if !state.is_null() {
                        PrintF(
                            c"  state[%i]: #%d:%s\n".as_ptr(),
                            rt::va!(i, Node::id(effect), Operator::mnemonic(Node::op(effect))),
                        );
                        LoadElimination_AbstractState::Print(state);
                    } else {
                        PrintF(
                            c"  no state[%i]: #%d:%s\n".as_ptr(),
                            rt::va!(i, Node::id(effect), Operator::mnemonic(Node::op(effect))),
                        );
                    }
                    i = i.wrapping_add(1);
                }
            }
        }
        match Node::opcode(node) {
            IrOpcode::kMapGuard => return Self::ReduceMapGuard(this, node),
            IrOpcode::kCheckMaps => return Self::ReduceCheckMaps(this, node),
            IrOpcode::kCompareMaps => return Self::ReduceCompareMaps(this, node),
            IrOpcode::kEnsureWritableFastElements => return Self::ReduceEnsureWritableFastElements(this, node),
            IrOpcode::kMaybeGrowFastElements => return Self::ReduceMaybeGrowFastElements(this, node),
            IrOpcode::kTransitionElementsKind => return Self::ReduceTransitionElementsKind(this, node),
            IrOpcode::kTransitionElementsKindOrCheckMap => {
                return Self::ReduceTransitionElementsKindOrCheckMap(this, node);
            }
            IrOpcode::kLoadField => return Self::ReduceLoadField(this, node, FieldAccessOf(Node::op(node))),
            IrOpcode::kStoreField => return Self::ReduceStoreField(this, node, FieldAccessOf(Node::op(node))),
            IrOpcode::kLoadElement => return Self::ReduceLoadElement(this, node),
            IrOpcode::kStoreElement => return Self::ReduceStoreElement(this, node),
            IrOpcode::kTransitionAndStoreElement => return Self::ReduceTransitionAndStoreElement(this, node),
            IrOpcode::kStoreTypedElement => return Self::ReduceStoreTypedElement(this, node),
            IrOpcode::kEffectPhi => return Self::ReduceEffectPhi(this, node),
            IrOpcode::kDead => {}
            IrOpcode::kStart => return Self::ReduceStart(this, node),
            _ => return Self::ReduceOtherNode(this, node),
        }
        Reducer::NoChange()
    }
}

pub unsafe fn IsCompatible(r1: MachineRepresentation, r2: MachineRepresentation) -> bool {
    if r1 == r2 {
        return true;
    }
    IsAnyTagged(r1) && IsAnyTagged(r2)
}

pub static LoadElimination_AbstractState_empty_state_: rt::Const<LoadElimination_AbstractState> =
    rt::Const::new(rt::zeroed());

impl LoadElimination_AbstractElements {
    pub unsafe fn Lookup(
        this: *const Self,
        object: *mut Node,
        index: *mut Node,
        representation: MachineRepresentation,
    ) -> *mut Node {
        for element in rt::values_in(&raw const (*this).elements_) {
            if element.object.is_null() {
                continue;
            }
            if MustAlias(object, element.object)
                && MustAlias(index, element.index)
                && IsCompatible(representation, element.representation)
            {
                return element.value;
            }
        }
        std::ptr::null_mut::<Node>()
    }

    pub unsafe fn Kill(this: *const Self, object: *mut Node, index: *mut Node, zone: *mut Zone) -> *const Self {
        for element in rt::values_in(&raw const (*this).elements_) {
            if element.object.is_null() {
                continue;
            }
            if MayAlias(object, element.object) {
                let that = Zone::New_AbstractElements(zone, zone);
                for element2 in rt::values_in(&raw const (*this).elements_) {
                    if element2.object.is_null() {
                        continue;
                    }
                    if !MayAlias(object, element2.object)
                        || !Type::Maybe(&NodeProperties::GetType(index), NodeProperties::GetType(element2.index))
                    {
                        let v_1 = (*that).next_index_;
                        (*that).next_index_ = v_1.wrapping_add(1);
                        *(&raw mut (*that).elements_ as *mut LoadElimination_AbstractElements_Element).add(v_1) =
                            element2;
                    }
                }
                (*that).next_index_ = (*that).next_index_ % rt::len(&raw const (*this).elements_);
                return that;
            }
        }
        this
    }

    pub unsafe fn Equals(this: *const Self, that: *const Self) -> bool {
        if this == that {
            return true;
        }
        for i in 0..rt::len(&raw const (*this).elements_) {
            let this_element =
                *(&raw const (*this).elements_ as *const LoadElimination_AbstractElements_Element).add(i);
            if this_element.object.is_null() {
                continue;
            }
            let mut j: usize = 0;
            loop {
                if j == rt::len(&raw const (*this).elements_) {
                    return false;
                }
                let that_element =
                    *(&raw const (*that).elements_ as *const LoadElimination_AbstractElements_Element).add(j);
                if this_element.object == that_element.object
                    && this_element.index == that_element.index
                    && this_element.value == that_element.value
                {
                    break;
                }
                j = j.wrapping_add(1);
            }
        }
        for i in 0..rt::len(&raw const (*this).elements_) {
            let that_element =
                *(&raw const (*that).elements_ as *const LoadElimination_AbstractElements_Element).add(i);
            if that_element.object.is_null() {
                continue;
            }
            let mut j: usize = 0;
            loop {
                if j == rt::len(&raw const (*this).elements_) {
                    return false;
                }
                let this_element =
                    *(&raw const (*this).elements_ as *const LoadElimination_AbstractElements_Element).add(j);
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

    pub unsafe fn Merge(this: *const Self, that: *const Self, zone: *mut Zone) -> *const Self {
        if Self::Equals(this, that) {
            return this;
        }
        let copy = Zone::New_AbstractElements(zone, zone);
        for this_element in rt::values_in(&raw const (*this).elements_) {
            if this_element.object.is_null() {
                continue;
            }
            for that_element in rt::values_in(&raw const (*that).elements_) {
                if this_element.object == that_element.object
                    && this_element.index == that_element.index
                    && this_element.value == that_element.value
                {
                    let v_1 = (*copy).next_index_;
                    (*copy).next_index_ = v_1.wrapping_add(1);
                    *(&raw mut (*copy).elements_ as *mut LoadElimination_AbstractElements_Element).add(v_1) =
                        this_element;
                    break;
                }
            }
        }
        (*copy).next_index_ = (*copy).next_index_ % rt::len(&raw const (*this).elements_);
        copy
    }

    pub unsafe fn Print(this: *const Self) {
        for element in rt::each_in(&raw const (*this).elements_) {
            if !(*element).object.is_null() {
                PrintF(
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

impl LoadElimination_AbstractField {
    pub unsafe fn Lookup(this: *const Self, object: *mut Node) -> *const LoadElimination_FieldInfo {
        let mut begin_1 = map_Node_ptr_06b6::begin_const(&raw const (*this).info_for_node_.base);
        let end_1 = map_Node_ptr_06b6::end_const(&raw const (*this).info_for_node_.base);
        while __Cr_op_ne_T_T_02a41::<*mut Node, LoadElimination_FieldInfo, __tree_node_f711>(begin_1, end_1) {
            'next: {
                let pair =
                    __map_const_iterator::<__tree_const_iterator_5906>::__Cr_op_deref_const_ff0ab(&raw const begin_1);
                if Node::IsDead((*pair).first) {
                    break 'next;
                }
                if MustAlias(object, (*pair).first) {
                    return &raw const (*pair).second;
                }
            }
            __map_const_iterator::<__tree_const_iterator_5906>::op_inc(&raw mut begin_1);
        }
        std::ptr::null::<LoadElimination_FieldInfo>()
    }
}

pub unsafe fn MayAlias_MaybeHandle_Name(x: MaybeHandle<Name>, y: MaybeHandle<Name>) -> bool {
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
pub struct LoadElimination_AliasStateInfo {
    pub state_: *const LoadElimination_AbstractState,
    pub object_: *mut Node,
    pub map_: OptionalRef<MapRef>,
}

impl LoadElimination_AliasStateInfo {
    #[inline]
    pub unsafe fn new_MapRef(state: *const LoadElimination_AbstractState, object: *mut Node, map: MapRef) -> Self {
        Self { state_: state, object_: object, map_: OptionalRef::<MapRef>::new_MapRef(map) }
    }

    #[inline]
    pub unsafe fn new(state: *const LoadElimination_AbstractState, object: *mut Node) -> Self {
        Self { state_: state, object_: object, map_: OptionalRef::<MapRef>::new() }
    }
}

impl LoadElimination_AbstractField {
    pub unsafe fn KillConst(this: *const Self, object: *mut Node, zone: *mut Zone) -> *const Self {
        let mut begin_1 = map_Node_ptr_06b6::begin_const(&raw const (*this).info_for_node_.base);
        let end_1 = map_Node_ptr_06b6::end_const(&raw const (*this).info_for_node_.base);
        while __Cr_op_ne_T_T_02a41::<*mut Node, LoadElimination_FieldInfo, __tree_node_f711>(begin_1, end_1) {
            'next: {
                let info1 =
                    *__map_const_iterator::<__tree_const_iterator_5906>::__Cr_op_deref_const_ff0ab(&raw const begin_1);
                if Node::IsDead(info1.first) {
                    break 'next;
                }
                // If we previously recorded information about a const store on the given
                // 'object', we might not have done it on the same node; e.g. we might now
                // identify the object by a FinishRegion node, whereas the initial const
                // store was performed on the Allocate node. We therefore remove information
                // on all nodes that must alias with 'object'.
                if MustAlias(object, info1.first) {
                    let that = Zone::New_AbstractField(zone, zone);
                    let mut begin_2 = map_Node_ptr_06b6::begin_const(&raw const (*this).info_for_node_.base);
                    let end_2 = map_Node_ptr_06b6::end_const(&raw const (*this).info_for_node_.base);
                    while __Cr_op_ne_T_T_02a41::<*mut Node, LoadElimination_FieldInfo, __tree_node_f711>(begin_2, end_2)
                    {
                        let mut info2 = *__map_const_iterator::<__tree_const_iterator_5906>::__Cr_op_deref_const_ff0ab(
                            &raw const begin_2,
                        );
                        if !MustAlias(object, info2.first) {
                            map_Node_ptr_06b6::insert_c0f0(&raw mut (*that).info_for_node_.base, &raw mut info2);
                        }
                        __map_const_iterator::<__tree_const_iterator_5906>::op_inc(&raw mut begin_2);
                    }
                    return that;
                }
            }
            __map_const_iterator::<__tree_const_iterator_5906>::op_inc(&raw mut begin_1);
        }
        this
    }

    pub unsafe fn Kill(
        this: *const Self,
        alias_info: *const LoadElimination_AliasStateInfo,
        name: MaybeHandle<Name>,
        zone: *mut Zone,
    ) -> *const Self {
        let mut begin_1 = map_Node_ptr_06b6::begin_const(&raw const (*this).info_for_node_.base);
        let end_1 = map_Node_ptr_06b6::end_const(&raw const (*this).info_for_node_.base);
        while __Cr_op_ne_T_T_02a41::<*mut Node, LoadElimination_FieldInfo, __tree_node_f711>(begin_1, end_1) {
            'next: {
                let info1 =
                    *__map_const_iterator::<__tree_const_iterator_5906>::__Cr_op_deref_const_ff0ab(&raw const begin_1);
                if Node::IsDead(info1.first) {
                    break 'next;
                }
                if LoadElimination_AliasStateInfo::MayAlias(alias_info, info1.first) {
                    let that = Zone::New_AbstractField(zone, zone);
                    let mut begin_2 = map_Node_ptr_06b6::begin_const(&raw const (*this).info_for_node_.base);
                    let end_2 = map_Node_ptr_06b6::end_const(&raw const (*this).info_for_node_.base);
                    while __Cr_op_ne_T_T_02a41::<*mut Node, LoadElimination_FieldInfo, __tree_node_f711>(begin_2, end_2)
                    {
                        let mut info2 = *__map_const_iterator::<__tree_const_iterator_5906>::__Cr_op_deref_const_ff0ab(
                            &raw const begin_2,
                        );
                        if !LoadElimination_AliasStateInfo::MayAlias(alias_info, info2.first)
                            || !MayAlias_MaybeHandle_Name(name, info2.second.name)
                        {
                            map_Node_ptr_06b6::insert_c0f0(&raw mut (*that).info_for_node_.base, &raw mut info2);
                        }
                        __map_const_iterator::<__tree_const_iterator_5906>::op_inc(&raw mut begin_2);
                    }
                    return that;
                }
            }
            __map_const_iterator::<__tree_const_iterator_5906>::op_inc(&raw mut begin_1);
        }
        this
    }

    pub unsafe fn Print(this: *const Self) {
        let mut begin_1 = map_Node_ptr_06b6::begin_const(&raw const (*this).info_for_node_.base);
        let end_1 = map_Node_ptr_06b6::end_const(&raw const (*this).info_for_node_.base);
        while __Cr_op_ne_T_T_02a41::<*mut Node, LoadElimination_FieldInfo, __tree_node_f711>(begin_1, end_1) {
            let pair =
                *__map_const_iterator::<__tree_const_iterator_5906>::__Cr_op_deref_const_ff0ab(&raw const begin_1);
            PrintF(
                c"    #%d:%s -> #%d:%s [repr=%s]\n".as_ptr(),
                rt::va!(
                    Node::id(pair.first),
                    Operator::mnemonic(Node::op(pair.first)),
                    Node::id(pair.second.value),
                    Operator::mnemonic(Node::op(pair.second.value)),
                    MachineReprToString(pair.second.representation)
                ),
            );
            __map_const_iterator::<__tree_const_iterator_5906>::op_inc(&raw mut begin_1);
        }
    }
}

impl LoadElimination_AbstractMaps {
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        ZoneMap_Node_ptr_ZoneCompactSet_MapRef::ctor(&raw mut (*this).info_for_node_, zone);
    }

    pub unsafe fn ctor_Node_ptr(this: *mut Self, mut object: *mut Node, maps: ZoneCompactSet<MapRef>, zone: *mut Zone) {
        ZoneMap_Node_ptr_ZoneCompactSet_MapRef::ctor(&raw mut (*this).info_for_node_, zone);
        object = ResolveRenames(object);
        map_Node_ptr_30b0::__Cr_insert_T_1195_bf813(
            &raw mut (*this).info_for_node_.base,
            &mut __Cr_make_pair_T_T_525_9be21::<*mut Node, ZoneCompactSet<MapRef>>(object, maps),
        );
    }

    pub unsafe fn Lookup(this: *const Self, object: *mut Node, object_maps: *mut ZoneCompactSet<MapRef>) -> bool {
        let it = map_Node_ptr_30b0::find_Node_ptr_ref(&raw const (*this).info_for_node_.base, &ResolveRenames(object));
        if __Cr_op_eq_T_T_70eaf::<
            *mut Node,
            ZoneCompactSet<MapRef>,
            __Cr___tree_node_c55ed<__value_type_Node_ptr_ZoneCompactSet_MapRef, pair_Node_ptr_ZoneCompactSet_MapRef>,
        >(it, map_Node_ptr_30b0::end_const(&raw const (*this).info_for_node_.base))
        {
            return false;
        }
        *object_maps =
            (*__map_const_iterator::<__tree_const_iterator_fb22>::__Cr_op_arrow_const_d574b(&raw const it)).second;
        true
    }

    pub unsafe fn Kill(
        this: *const Self,
        alias_info: *const LoadElimination_AliasStateInfo,
        zone: *mut Zone,
    ) -> *const Self {
        let mut begin_1 = map_Node_ptr_30b0::begin_const(&raw const (*this).info_for_node_.base);
        let end_1 = map_Node_ptr_30b0::end_const(&raw const (*this).info_for_node_.base);
        while __Cr_op_ne_T_T_02a41::<
            *mut Node,
            ZoneCompactSet<MapRef>,
            __Cr___tree_node_c55ed<__value_type_Node_ptr_ZoneCompactSet_MapRef, pair_Node_ptr_ZoneCompactSet_MapRef>,
        >(begin_1, end_1)
        {
            let info1 =
                *__map_const_iterator::<__tree_const_iterator_fb22>::__Cr_op_deref_const_ff0ab(&raw const begin_1);
            if LoadElimination_AliasStateInfo::MayAlias(alias_info, info1.first) {
                let that = Zone::New_AbstractMaps(zone, zone);
                let mut begin_2 = map_Node_ptr_30b0::begin_const(&raw const (*this).info_for_node_.base);
                let end_2 = map_Node_ptr_30b0::end_const(&raw const (*this).info_for_node_.base);
                while __Cr_op_ne_T_T_02a41::<
                    *mut Node,
                    ZoneCompactSet<MapRef>,
                    __Cr___tree_node_c55ed<
                        __value_type_Node_ptr_ZoneCompactSet_MapRef,
                        pair_Node_ptr_ZoneCompactSet_MapRef,
                    >,
                >(begin_2, end_2)
                {
                    let mut info2 = *__map_const_iterator::<__tree_const_iterator_fb22>::__Cr_op_deref_const_ff0ab(
                        &raw const begin_2,
                    );
                    if !LoadElimination_AliasStateInfo::MayAlias(alias_info, info2.first) {
                        map_Node_ptr_30b0::insert_70e8(&raw mut (*that).info_for_node_.base, &raw mut info2);
                    }
                    __map_const_iterator::<__tree_const_iterator_fb22>::op_inc(&raw mut begin_2);
                }
                return that;
            }
            __map_const_iterator::<__tree_const_iterator_fb22>::op_inc(&raw mut begin_1);
        }
        this
    }

    pub unsafe fn Merge(this: *const Self, that: *const Self, zone: *mut Zone) -> *const Self {
        if Self::Equals(this, that) {
            return this;
        }
        let copy = Zone::New_AbstractMaps(zone, zone);
        let mut begin_1 = map_Node_ptr_30b0::begin_const(&raw const (*this).info_for_node_.base);
        let end_1 = map_Node_ptr_30b0::end_const(&raw const (*this).info_for_node_.base);
        while __Cr_op_ne_T_T_02a41::<
            *mut Node,
            ZoneCompactSet<MapRef>,
            __Cr___tree_node_c55ed<__value_type_Node_ptr_ZoneCompactSet_MapRef, pair_Node_ptr_ZoneCompactSet_MapRef>,
        >(begin_1, end_1)
        {
            let mut this_it =
                *__map_const_iterator::<__tree_const_iterator_fb22>::__Cr_op_deref_const_ff0ab(&raw const begin_1);
            let this_object = this_it.first;
            let this_maps = this_it.second;
            let that_it =
                map_Node_ptr_30b0::find_Node_ptr_ref(&raw const (*that).info_for_node_.base, &raw const this_object);
            if __Cr_op_ne_T_T_02a41::<
                *mut Node,
                ZoneCompactSet<MapRef>,
                __Cr___tree_node_c55ed<
                    __value_type_Node_ptr_ZoneCompactSet_MapRef,
                    pair_Node_ptr_ZoneCompactSet_MapRef,
                >,
            >(that_it, map_Node_ptr_30b0::end_const(&raw const (*that).info_for_node_.base))
                && op_eq(
                    (*__map_const_iterator::<__tree_const_iterator_fb22>::__Cr_op_arrow_const_d574b(
                        &raw const that_it,
                    ))
                    .second,
                    this_maps,
                )
            {
                map_Node_ptr_30b0::insert_70e8(&raw mut (*copy).info_for_node_.base, &raw mut this_it);
            }
            __map_const_iterator::<__tree_const_iterator_fb22>::op_inc(&raw mut begin_1);
        }
        copy
    }

    pub unsafe fn Extend(
        this: *const Self,
        mut object: *mut Node,
        maps: ZoneCompactSet<MapRef>,
        zone: *mut Zone,
    ) -> *const Self {
        let that = Zone::New_AbstractMaps_AbstractMaps_ref(zone, this);
        if map_Node_ptr_30b0::size(&raw const (*that).info_for_node_.base) >= LoadElimination::kMaxTrackedObjects {
            // We are tracking too many objects, which leads to bad performance.
            // Delete one to avoid the map from becoming bigger.
            map_Node_ptr_30b0::erase(
                &raw mut (*that).info_for_node_.base,
                map_Node_ptr_30b0::begin(&raw mut (*that).info_for_node_.base),
            );
            if (*v8_flags.p()).trace_turbo_bailouts.to_bool() {
                op_shl_char_traits_i8_i8_ptr(
                    cout.p(),
                    c"Bailing out in Load Elimination because of kMaxTrackedObjects\n".as_ptr(),
                );
            }
        }
        object = ResolveRenames(object);
        *map_Node_ptr_30b0::__Cr_op_index_Node_ptr_ref_fc5db(&raw mut (*that).info_for_node_.base, &raw const object) =
            maps;
        that
    }

    pub unsafe fn Print(this: *const Self) {
        rt::local!(os, StdoutStream);
        StdoutStream::ctor(os);
        let _os = rt::guard(os);
        let mut begin_1 = map_Node_ptr_30b0::begin_const(&raw const (*this).info_for_node_.base);
        let end_1 = map_Node_ptr_30b0::end_const(&raw const (*this).info_for_node_.base);
        while __Cr_op_ne_T_T_02a41::<
            *mut Node,
            ZoneCompactSet<MapRef>,
            __Cr___tree_node_c55ed<__value_type_Node_ptr_ZoneCompactSet_MapRef, pair_Node_ptr_ZoneCompactSet_MapRef>,
        >(begin_1, end_1)
        {
            let pair =
                *__map_const_iterator::<__tree_const_iterator_fb22>::__Cr_op_deref_const_ff0ab(&raw const begin_1);
            ostream::__Cr_op_shl_fn_54236(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        ostream::op_shl_u32(
                            op_shl_char_traits_i8_i8_ptr(os as *mut ostream, c"    #".as_ptr()),
                            Node::id(pair.first),
                        ),
                        c":".as_ptr(),
                    ),
                    Operator::mnemonic(Node::op(pair.first)),
                ),
                Some(endl_i8_char_traits_i8),
            );
            let maps = &raw const pair.second;
            let mut i: usize = 0;
            while i < (*maps).size::<ObjectData>() {
                ostream::__Cr_op_shl_fn_54236(
                    op_shl(
                        op_shl_char_traits_i8_i8_ptr(os as *mut ostream, c"     - ".as_ptr()),
                        &Brief::new::<1>(
                            MapRef::object(&(*maps).op_index(i)).internal_op_deref_const_a21ff().base.base,
                        ),
                    ),
                    Some(endl_i8_char_traits_i8),
                );
                i = i.wrapping_add(1);
            }
            __map_const_iterator::<__tree_const_iterator_fb22>::op_inc(&raw mut begin_1);
        }
    }
}

impl LoadElimination_AbstractState {
    pub unsafe fn FieldsEquals(
        this: *const Self,
        this_fields: *const __Cr_array_b7f31<*const LoadElimination_AbstractField, 32>,
        that_fields: *const __Cr_array_b7f31<*const LoadElimination_AbstractField, 32>,
    ) -> bool {
        let mut i: usize = 0;
        while i < __Cr_array_b7f31::<*const LoadElimination_AbstractField, 32>::__Cr_size_const_4e757(this_fields) {
            let this_field =
                *__Cr_array_b7f31::<*const LoadElimination_AbstractField, 32>::op_index_const(this_fields, i);
            let that_field =
                *__Cr_array_b7f31::<*const LoadElimination_AbstractField, 32>::op_index_const(that_fields, i);
            if !this_field.is_null() {
                if that_field.is_null() || !LoadElimination_AbstractField::Equals(that_field, this_field) {
                    return false;
                }
            } else if !that_field.is_null() {
                return false;
            }
            i = i.wrapping_add(1);
        }
        true
    }

    pub unsafe fn Equals(this: *const Self, that: *const Self) -> bool {
        if !(*this).elements_.is_null() {
            if (*that).elements_.is_null()
                || !LoadElimination_AbstractElements::Equals((*that).elements_, (*this).elements_)
            {
                return false;
            }
        } else if !(*that).elements_.is_null() {
            return false;
        }
        if !Self::FieldsEquals(this, &raw const (*this).fields_, &raw const (*that).fields_)
            || !Self::FieldsEquals(this, &raw const (*this).const_fields_, &raw const (*that).const_fields_)
        {
            return false;
        }
        if !(*this).maps_.is_null() {
            if (*that).maps_.is_null() || !LoadElimination_AbstractMaps::Equals((*that).maps_, (*this).maps_) {
                return false;
            }
        } else if !(*that).maps_.is_null() {
            return false;
        }
        true
    }

    pub unsafe fn FieldsMerge(
        this: *mut Self,
        this_fields: *mut __Cr_array_b7f31<*const LoadElimination_AbstractField, 32>,
        that_fields: *const __Cr_array_b7f31<*const LoadElimination_AbstractField, 32>,
        zone: *mut Zone,
    ) {
        let mut i: usize = 0;
        while i < __Cr_array_b7f31::<*const LoadElimination_AbstractField, 32>::__Cr_size_const_4e757(this_fields) {
            let this_field = __Cr_array_b7f31::<*const LoadElimination_AbstractField, 32>::op_index(this_fields, i);
            if !(*this_field).is_null() {
                if !(*__Cr_array_b7f31::<*const LoadElimination_AbstractField, 32>::op_index_const(that_fields, i))
                    .is_null()
                {
                    *this_field = LoadElimination_AbstractField::Merge(
                        *this_field,
                        *__Cr_array_b7f31::<*const LoadElimination_AbstractField, 32>::op_index_const(that_fields, i),
                        zone,
                        &raw mut (*this).fields_count_,
                    );
                } else {
                    *this_field = std::ptr::null::<LoadElimination_AbstractField>();
                }
            }
            i = i.wrapping_add(1);
        }
    }

    pub unsafe fn Merge(this: *mut Self, that: *const Self, zone: *mut Zone) {
        // Merge the information we have about the elements.
        if !(*this).elements_.is_null() {
            (*this).elements_ = if !(*that).elements_.is_null() {
                LoadElimination_AbstractElements::Merge((*that).elements_, (*this).elements_, zone)
            } else {
                std::ptr::null::<LoadElimination_AbstractElements>()
            };
        }
        // Merge the information we have about the fields.
        (*this).fields_count_ = 0;
        Self::FieldsMerge(this, &raw mut (*this).const_fields_, &raw const (*that).const_fields_, zone);
        (*this).const_fields_count_ = (*this).fields_count_;
        Self::FieldsMerge(this, &raw mut (*this).fields_, &raw const (*that).fields_, zone);
        // Merge the information we have about the maps.
        if !(*this).maps_.is_null() {
            (*this).maps_ = if !(*that).maps_.is_null() {
                LoadElimination_AbstractMaps::Merge((*that).maps_, (*this).maps_, zone)
            } else {
                std::ptr::null::<LoadElimination_AbstractMaps>()
            };
        }
    }

    pub unsafe fn LookupMaps(this: *const Self, object: *mut Node, object_map: *mut ZoneCompactSet<MapRef>) -> bool {
        !(*this).maps_.is_null() && LoadElimination_AbstractMaps::Lookup((*this).maps_, object, object_map)
    }

    pub unsafe fn SetMaps(
        this: *const Self,
        object: *mut Node,
        maps: ZoneCompactSet<MapRef>,
        zone: *mut Zone,
    ) -> *const Self {
        let that = Zone::internal_New_T_102_d0c89::<Self>(zone, this);
        if !(*that).maps_.is_null() {
            (*that).maps_ = LoadElimination_AbstractMaps::Extend((*that).maps_, object, maps, zone);
        } else {
            (*that).maps_ = Zone::New_AbstractMaps_Node_ptr(zone, object, maps, zone);
        }
        that
    }

    pub unsafe fn KillMaps_AliasStateInfo_ref(
        this: *const Self,
        alias_info: *const LoadElimination_AliasStateInfo,
        zone: *mut Zone,
    ) -> *const Self {
        if !(*this).maps_.is_null() {
            let that_maps = LoadElimination_AbstractMaps::Kill((*this).maps_, alias_info, zone);
            if (*this).maps_ != that_maps {
                let that = Zone::internal_New_T_102_d0c89::<Self>(zone, this);
                (*that).maps_ = that_maps;
                return that;
            }
        }
        this
    }

    pub unsafe fn KillMaps(this: *const Self, object: *mut Node, zone: *mut Zone) -> *const Self {
        let alias_info = LoadElimination_AliasStateInfo::new(this, object);
        Self::KillMaps_AliasStateInfo_ref(this, &raw const alias_info, zone)
    }

    pub unsafe fn LookupElement(
        this: *const Self,
        object: *mut Node,
        index: *mut Node,
        representation: MachineRepresentation,
    ) -> *mut Node {
        if !(*this).elements_.is_null() {
            return LoadElimination_AbstractElements::Lookup((*this).elements_, object, index, representation);
        }
        std::ptr::null_mut::<Node>()
    }

    pub unsafe fn AddElement(
        this: *const Self,
        object: *mut Node,
        index: *mut Node,
        value: *mut Node,
        representation: MachineRepresentation,
        zone: *mut Zone,
    ) -> *const Self {
        let that = Zone::internal_New_T_102_d0c89::<Self>(zone, this);
        if !(*that).elements_.is_null() {
            (*that).elements_ =
                LoadElimination_AbstractElements::Extend((*that).elements_, object, index, value, representation, zone);
        } else {
            (*that).elements_ = Zone::New_AbstractElements_Node_ptr(zone, object, index, value, representation, zone);
        }
        that
    }

    pub unsafe fn KillElement(this: *const Self, object: *mut Node, index: *mut Node, zone: *mut Zone) -> *const Self {
        if !(*this).elements_.is_null() {
            let that_elements = LoadElimination_AbstractElements::Kill((*this).elements_, object, index, zone);
            if (*this).elements_ != that_elements {
                let that = Zone::internal_New_T_102_d0c89::<Self>(zone, this);
                (*that).elements_ = that_elements;
                return that;
            }
        }
        this
    }

    pub unsafe fn AddField(
        this: *const Self,
        object: *mut Node,
        mut index_range: LoadElimination_IndexRange,
        info: LoadElimination_FieldInfo,
        zone: *mut Zone,
    ) -> *const Self {
        let that = Zone::internal_New_T_102_d0c89::<Self>(zone, this);
        let is_const = info.const_field_info.IsConst();
        let fields: *mut __Cr_array_b7f31<*const LoadElimination_AbstractField, 32> =
            if is_const { &raw mut (*that).const_fields_ } else { &raw mut (*that).fields_ };
        let mut begin_1 = LoadElimination_IndexRange::begin(&raw mut index_range);
        let end_1 = LoadElimination_IndexRange::end(&raw mut index_range);
        while LoadElimination_IndexRange_Iterator_::op_ne(&raw mut begin_1, end_1) {
            let index = LoadElimination_IndexRange_Iterator_::op_deref(&raw mut begin_1);
            let count_before: i32 =
                if !(*__Cr_array_b7f31::<*const LoadElimination_AbstractField, 32>::op_index(fields, index as usize))
                    .is_null()
                {
                    LoadElimination_AbstractField::count(
                        *__Cr_array_b7f31::<*const LoadElimination_AbstractField, 32>::op_index(fields, index as usize),
                    )
                } else {
                    0
                };
            if !(*__Cr_array_b7f31::<*const LoadElimination_AbstractField, 32>::op_index(fields, index as usize))
                .is_null()
            {
                *__Cr_array_b7f31::<*const LoadElimination_AbstractField, 32>::op_index(fields, index as usize) =
                    LoadElimination_AbstractField::Extend(
                        *__Cr_array_b7f31::<*const LoadElimination_AbstractField, 32>::op_index(fields, index as usize),
                        object,
                        info,
                        zone,
                        (*that).fields_count_,
                    );
            } else {
                *__Cr_array_b7f31::<*const LoadElimination_AbstractField, 32>::op_index(fields, index as usize) =
                    Zone::New_AbstractField_Node_ptr(zone, object, info, zone);
            }
            let added = LoadElimination_AbstractField::count(*__Cr_array_b7f31::<
                *const LoadElimination_AbstractField,
                32,
            >::op_index(fields, index as usize))
            .wrapping_sub(count_before);
            if is_const {
                (*that).const_fields_count_ = (*that).const_fields_count_.wrapping_add(added);
            }
            (*that).fields_count_ = (*that).fields_count_.wrapping_add(added);
            LoadElimination_IndexRange_Iterator_::op_inc(&raw mut begin_1);
        }
        that
    }

    pub unsafe fn KillConstField(
        this: *const Self,
        object: *mut Node,
        mut index_range: LoadElimination_IndexRange,
        zone: *mut Zone,
    ) -> *const Self {
        let mut that: *mut Self = std::ptr::null_mut::<Self>();
        let mut begin_1 = LoadElimination_IndexRange::begin(&raw mut index_range);
        let end_1 = LoadElimination_IndexRange::end(&raw mut index_range);
        while LoadElimination_IndexRange_Iterator_::op_ne(&raw mut begin_1, end_1) {
            let index = LoadElimination_IndexRange_Iterator_::op_deref(&raw mut begin_1);
            let mut this_field = *__Cr_array_b7f31::<*const LoadElimination_AbstractField, 32>::op_index_const(
                &raw const (*this).const_fields_,
                index as usize,
            );
            if !this_field.is_null() {
                this_field = LoadElimination_AbstractField::KillConst(this_field, object, zone);
                if *__Cr_array_b7f31::<*const LoadElimination_AbstractField, 32>::op_index_const(
                    &raw const (*this).const_fields_,
                    index as usize,
                ) != this_field
                {
                    if that.is_null() {
                        that = Zone::internal_New_T_102_d0c89::<Self>(zone, this);
                    }
                    *__Cr_array_b7f31::<*const LoadElimination_AbstractField, 32>::op_index(
                        &raw mut (*that).const_fields_,
                        index as usize,
                    ) = this_field;
                    let removed =
                        LoadElimination_AbstractField::count(*__Cr_array_b7f31::<
                            *const LoadElimination_AbstractField,
                            32,
                        >::op_index_const(
                            &raw const (*this).const_fields_, index as usize
                        ))
                        .wrapping_sub(LoadElimination_AbstractField::count(
                            *__Cr_array_b7f31::<*const LoadElimination_AbstractField, 32>::op_index(
                                &raw mut (*that).const_fields_,
                                index as usize,
                            ),
                        ));
                    (*that).const_fields_count_ = (*that).const_fields_count_.wrapping_sub(removed);
                    (*that).fields_count_ = (*that).fields_count_.wrapping_sub(removed);
                }
            }
            LoadElimination_IndexRange_Iterator_::op_inc(&raw mut begin_1);
        }
        if !that.is_null() { that } else { this }
    }

    pub unsafe fn KillField(
        this: *const Self,
        object: *mut Node,
        index_range: LoadElimination_IndexRange,
        name: MaybeHandle<Name>,
        zone: *mut Zone,
    ) -> *const Self {
        let alias_info = LoadElimination_AliasStateInfo::new(this, object);
        Self::KillField_AliasStateInfo_ref(this, &raw const alias_info, index_range, name, zone)
    }

    pub unsafe fn KillField_AliasStateInfo_ref(
        this: *const Self,
        alias_info: *const LoadElimination_AliasStateInfo,
        mut index_range: LoadElimination_IndexRange,
        name: MaybeHandle<Name>,
        zone: *mut Zone,
    ) -> *const Self {
        let mut that: *mut Self = std::ptr::null_mut::<Self>();
        let mut begin_1 = LoadElimination_IndexRange::begin(&raw mut index_range);
        let end_1 = LoadElimination_IndexRange::end(&raw mut index_range);
        while LoadElimination_IndexRange_Iterator_::op_ne(&raw mut begin_1, end_1) {
            let index = LoadElimination_IndexRange_Iterator_::op_deref(&raw mut begin_1);
            let mut this_field = *__Cr_array_b7f31::<*const LoadElimination_AbstractField, 32>::op_index_const(
                &raw const (*this).fields_,
                index as usize,
            );
            if !this_field.is_null() {
                this_field = LoadElimination_AbstractField::Kill(this_field, alias_info, name, zone);
                if *__Cr_array_b7f31::<*const LoadElimination_AbstractField, 32>::op_index_const(
                    &raw const (*this).fields_,
                    index as usize,
                ) != this_field
                {
                    if that.is_null() {
                        that = Zone::internal_New_T_102_d0c89::<Self>(zone, this);
                    }
                    *__Cr_array_b7f31::<*const LoadElimination_AbstractField, 32>::op_index(
                        &raw mut (*that).fields_,
                        index as usize,
                    ) = this_field;
                    let removed = LoadElimination_AbstractField::count(*__Cr_array_b7f31::<
                        *const LoadElimination_AbstractField,
                        32,
                    >::op_index_const(
                        &raw const (*this).fields_, index as usize
                    ))
                    .wrapping_sub(LoadElimination_AbstractField::count(*__Cr_array_b7f31::<
                        *const LoadElimination_AbstractField,
                        32,
                    >::op_index(
                        &raw mut (*that).fields_, index as usize
                    )));
                    (*that).fields_count_ = (*that).fields_count_.wrapping_sub(removed);
                }
            }
            LoadElimination_IndexRange_Iterator_::op_inc(&raw mut begin_1);
        }
        if !that.is_null() { that } else { this }
    }

    pub unsafe fn KillFields(
        this: *const Self,
        object: *mut Node,
        name: MaybeHandle<Name>,
        zone: *mut Zone,
    ) -> *const Self {
        let alias_info = LoadElimination_AliasStateInfo::new(this, object);
        let mut i: usize = 0;
        loop {
            if i == __Cr_array_b7f31::<*const LoadElimination_AbstractField, 32>::__Cr_size_const_4e757(
                &raw const (*this).fields_,
            ) {
                return this;
            }
            let this_field = *__Cr_array_b7f31::<*const LoadElimination_AbstractField, 32>::op_index_const(
                &raw const (*this).fields_,
                i,
            );
            if !this_field.is_null() {
                let that_field = LoadElimination_AbstractField::Kill(this_field, &raw const alias_info, name, zone);
                if that_field != this_field {
                    let that = Zone::internal_New_T_102_d0c89::<Self>(zone, this);
                    *__Cr_array_b7f31::<*const LoadElimination_AbstractField, 32>::op_index(
                        &raw mut (*that).fields_,
                        i,
                    ) = that_field;
                    while {
                        i = i.wrapping_add(1);
                        i
                    } < __Cr_array_b7f31::<*const LoadElimination_AbstractField, 32>::__Cr_size_const_4e757(
                        &raw const (*this).fields_,
                    ) {
                        if !(*__Cr_array_b7f31::<*const LoadElimination_AbstractField, 32>::op_index_const(
                            &raw const (*this).fields_,
                            i,
                        ))
                        .is_null()
                        {
                            *__Cr_array_b7f31::<*const LoadElimination_AbstractField, 32>::op_index(
                                &raw mut (*that).fields_,
                                i,
                            ) = LoadElimination_AbstractField::Kill(
                                *__Cr_array_b7f31::<*const LoadElimination_AbstractField, 32>::op_index_const(
                                    &raw const (*this).fields_,
                                    i,
                                ),
                                &raw const alias_info,
                                name,
                                zone,
                            );
                            let removed = LoadElimination_AbstractField::count(*__Cr_array_b7f31::<
                                *const LoadElimination_AbstractField,
                                32,
                            >::op_index_const(
                                &raw const (*this).fields_, i
                            ))
                            .wrapping_sub(LoadElimination_AbstractField::count(*__Cr_array_b7f31::<
                                *const LoadElimination_AbstractField,
                                32,
                            >::op_index(
                                &raw mut (*that).fields_, i
                            )));
                            (*that).fields_count_ = (*that).fields_count_.wrapping_sub(removed);
                        }
                    }
                    return that;
                }
            }
            i = i.wrapping_add(1);
        }
    }

    pub unsafe fn KillAll(this: *const Self, zone: *mut Zone) -> *const Self {
        // Kill everything except for const fields
        let mut i: usize = 0;
        while i < __Cr_array_b7f31::<*const LoadElimination_AbstractField, 32>::__Cr_size_const_4e757(
            &raw const (*this).const_fields_,
        ) {
            if !(*__Cr_array_b7f31::<*const LoadElimination_AbstractField, 32>::op_index_const(
                &raw const (*this).const_fields_,
                i,
            ))
            .is_null()
            {
                let that = Zone::New_AbstractState(zone);
                (*that).const_fields_ = (*this).const_fields_;
                (*that).const_fields_count_ = (*this).const_fields_count_;
                (*that).fields_count_ = (*this).const_fields_count_;
                return that;
            }
            i = i.wrapping_add(1);
        }
        LoadElimination::empty_state()
    }

    pub unsafe fn LookupField(
        this: *const Self,
        object: *mut Node,
        mut index_range: LoadElimination_IndexRange,
        const_field_info: ConstFieldInfo,
    ) -> *const LoadElimination_FieldInfo {
        // Check if all the indices in {index_range} contain identical information.
        // If not, a partially overlapping access has invalidated part of the value.
        let mut result = __Cr_optional_15d95::<*const LoadElimination_FieldInfo>::__Cr_new_686c3();
        let mut begin_1 = LoadElimination_IndexRange::begin(&raw mut index_range);
        let end_1 = LoadElimination_IndexRange::end(&raw mut index_range);
        while LoadElimination_IndexRange_Iterator_::op_ne(&raw mut begin_1, end_1) {
            let index = LoadElimination_IndexRange_Iterator_::op_deref(&raw mut begin_1);
            let mut info: *const LoadElimination_FieldInfo = std::ptr::null::<LoadElimination_FieldInfo>();
            if const_field_info.IsConst() {
                let this_field = *__Cr_array_b7f31::<*const LoadElimination_AbstractField, 32>::op_index_const(
                    &raw const (*this).const_fields_,
                    index as usize,
                );
                if !this_field.is_null() {
                    info = LoadElimination_AbstractField::Lookup(this_field, object);
                }
                if !(!info.is_null()
                    && op_eq_ConstFieldInfo_ref(&raw const (*info).const_field_info, &raw const const_field_info))
                {
                    return std::ptr::null::<LoadElimination_FieldInfo>();
                }
            } else {
                let this_field = *__Cr_array_b7f31::<*const LoadElimination_AbstractField, 32>::op_index_const(
                    &raw const (*this).fields_,
                    index as usize,
                );
                if !this_field.is_null() {
                    info = LoadElimination_AbstractField::Lookup(this_field, object);
                }
                if info.is_null() {
                    return std::ptr::null::<LoadElimination_FieldInfo>();
                }
            }
            if !result.base.base.base.base.base.__Cr_has_value_const_bef97() {
                result = __Cr_optional_15d95::<*const LoadElimination_FieldInfo>::__Cr_new_T_389_124fd(info);
            } else if LoadElimination_FieldInfo::op_ne(
                *__Cr_optional_15d95::<*const LoadElimination_FieldInfo>::__Cr_op_deref_67575(&raw mut result),
                info,
            ) {
                // We detected inconsistent information for a field here.
                // This can happen when incomplete alias information makes an unrelated
                // write invalidate part of a field and then we re-combine this partial
                // information.
                // This is probably OK, but since it's rare, we better bail out here.
                return std::ptr::null::<LoadElimination_FieldInfo>();
            }
            LoadElimination_IndexRange_Iterator_::op_inc(&raw mut begin_1);
        }
        *__Cr_optional_15d95::<*const LoadElimination_FieldInfo>::__Cr_op_deref_67575(&raw mut result)
    }
}

impl LoadElimination_AliasStateInfo {
    pub unsafe fn MayAlias(this: *const Self, other: *mut Node) -> bool {
        // If {object} is being initialized right here (indicated by {object} being
        // an Allocate node instead of a FinishRegion node), we know that {other}
        // can only alias with {object} if they refer to exactly the same node.
        if Node::opcode((*this).object_) == IrOpcode::kAllocate {
            return (*this).object_ == other;
        }
        // Decide aliasing based on the node kinds.
        if !MayAlias((*this).object_, other) {
            return false;
        }
        // Decide aliasing based on maps (if available).
        if (*this).map_.has_value() {
            let map = (*this).map_.compiler_op_deref_const_071cb();
            let mut other_maps = ZoneCompactSet::<MapRef>::new();
            if LoadElimination_AbstractState::LookupMaps((*this).state_, other, &raw mut other_maps)
                && other_maps.size::<ObjectData>() == 1
            {
                if op_ne(map.base.base, other_maps.internal_at_usize_const_2c610(0).base.base) {
                    return false;
                }
            }
        }
        true
    }
}

impl LoadElimination_AbstractState {
    pub unsafe fn Print(this: *const Self) {
        if !(*this).maps_.is_null() {
            PrintF(c"   maps:\n".as_ptr(), rt::va!());
            LoadElimination_AbstractMaps::Print((*this).maps_);
        }
        if !(*this).elements_.is_null() {
            PrintF(c"   elements:\n".as_ptr(), rt::va!());
            LoadElimination_AbstractElements::Print((*this).elements_);
        }
        let mut i: usize = 0;
        while i < __Cr_array_b7f31::<*const LoadElimination_AbstractField, 32>::__Cr_size_const_4e757(
            &raw const (*this).fields_,
        ) {
            let field = *__Cr_array_b7f31::<*const LoadElimination_AbstractField, 32>::op_index_const(
                &raw const (*this).fields_,
                i,
            );
            if !field.is_null() {
                PrintF(c"   field %zu:\n".as_ptr(), rt::va!(i));
                LoadElimination_AbstractField::Print(field);
            }
            i = i.wrapping_add(1);
        }
        let mut i: usize = 0;
        while i < __Cr_array_b7f31::<*const LoadElimination_AbstractField, 32>::__Cr_size_const_4e757(
            &raw const (*this).const_fields_,
        ) {
            let const_field = *__Cr_array_b7f31::<*const LoadElimination_AbstractField, 32>::op_index_const(
                &raw const (*this).const_fields_,
                i,
            );
            if !const_field.is_null() {
                PrintF(c"   const field %zu:\n".as_ptr(), rt::va!(i));
                LoadElimination_AbstractField::Print(const_field);
            }
            i = i.wrapping_add(1);
        }
    }
}

impl LoadElimination_AbstractStateForEffectNodes {
    pub unsafe fn Get(this: *const Self, node: *mut Node) -> *const LoadElimination_AbstractState {
        let id = Node::id(node) as usize;
        if id < ZoneVector::<*const LoadElimination_AbstractState>::size(&raw const (*this).info_for_node_) {
            return *ZoneVector::<*const LoadElimination_AbstractState>::op_index_const(
                &raw const (*this).info_for_node_,
                id,
            );
        }
        std::ptr::null::<LoadElimination_AbstractState>()
    }

    pub unsafe fn Set(this: *mut Self, node: *mut Node, state: *const LoadElimination_AbstractState) {
        let id = Node::id(node) as usize;
        if id >= ZoneVector::<*const LoadElimination_AbstractState>::size(&raw const (*this).info_for_node_) {
            ZoneVector::<*const LoadElimination_AbstractState>::resize_T(
                &raw mut (*this).info_for_node_,
                id.wrapping_add(1),
                &std::ptr::null::<LoadElimination_AbstractState>(),
            );
        }
        *ZoneVector::<*const LoadElimination_AbstractState>::op_index(&raw mut (*this).info_for_node_, id) = state;
    }
}

impl LoadElimination {
    pub unsafe fn ReduceMapGuard(this: *mut Self, node: *mut Node) -> Reduction {
        let maps = MapGuardMapsOf(Node::op(node));
        let object = NodeProperties::GetValueInput(node, 0);
        let effect = NodeProperties::GetEffectInput(node, 0);
        let mut state = LoadElimination_AbstractStateForEffectNodes::Get(&raw const (*this).node_states_, effect);
        if state.is_null() {
            return Reducer::NoChange();
        }
        let mut object_maps = ZoneCompactSet::<MapRef>::new();
        if LoadElimination_AbstractState::LookupMaps(state, object, &raw mut object_maps) {
            if (*maps).contains::<ObjectData>(object_maps) {
                return AdvancedReducer::Replace(effect);
            }
            // TODO(turbofan): Compute the intersection.
        }
        state = LoadElimination_AbstractState::SetMaps(state, object, *maps, Self::zone(this));
        Self::UpdateState(this, node, state)
    }

    pub unsafe fn ReduceCheckMaps(this: *mut Self, node: *mut Node) -> Reduction {
        let p = CheckMapsParametersOf(Node::op(node));
        let maps = CheckMapsParameters::maps(p);
        let object = NodeProperties::GetValueInput(node, 0);
        let effect = NodeProperties::GetEffectInput(node, 0);
        let mut state = LoadElimination_AbstractStateForEffectNodes::Get(&raw const (*this).node_states_, effect);
        if state.is_null() {
            return Reducer::NoChange();
        }
        let mut object_maps = ZoneCompactSet::<MapRef>::new();
        if LoadElimination_AbstractState::LookupMaps(state, object, &raw mut object_maps) {
            if (*maps).contains::<ObjectData>(object_maps) {
                return AdvancedReducer::Replace(effect);
            }
            // TODO(turbofan): Compute the intersection.
        }
        if base_op_and_T_T_19eff(
            CheckMapsParameters::flags(p),
            op_or(check_maps_flag::kTryMigrateInstance, check_maps_flag::kTryMigrateInstanceAndDeopt),
        )
        .base_to_u8_const_a53a3()
            != 0
        {
            state =
                LoadElimination_AbstractState::KillFields(state, object, MaybeHandle::<Name>::new(), Self::zone(this));
            state = LoadElimination_AbstractState::KillConstField(
                state,
                object,
                LoadElimination_IndexRange::new_i32(0, Self::kMaxTrackedFieldsPerObject as i32),
                Self::zone(this),
            );
        }
        state = LoadElimination_AbstractState::SetMaps(state, object, *maps, Self::zone(this));
        Self::UpdateState(this, node, state)
    }

    pub unsafe fn ReduceCompareMaps(this: *mut Self, node: *mut Node) -> Reduction {
        let maps = CompareMapsParametersOf(Node::op(node));
        let object = NodeProperties::GetValueInput(node, 0);
        let effect = NodeProperties::GetEffectInput(node, 0);
        let state = LoadElimination_AbstractStateForEffectNodes::Get(&raw const (*this).node_states_, effect);
        if state.is_null() {
            return Reducer::NoChange();
        }
        let mut object_maps = ZoneCompactSet::<MapRef>::new();
        if LoadElimination_AbstractState::LookupMaps(state, object, &raw mut object_maps) {
            if (*maps).contains::<ObjectData>(object_maps) {
                let value = JSGraph::TrueConstant(Self::jsgraph(this)).to_Node_ptr();
                AdvancedReducer::ReplaceWithValue(
                    this as *mut AdvancedReducer,
                    node,
                    value,
                    effect,
                    std::ptr::null_mut::<Node>(),
                );
                return AdvancedReducer::Replace(value);
            }
            // TODO(turbofan): Compute the intersection.
        }
        Self::UpdateState(this, node, state)
    }

    pub unsafe fn ReduceEnsureWritableFastElements(this: *mut Self, node: *mut Node) -> Reduction {
        let object = NodeProperties::GetValueInput(node, 0);
        let elements = NodeProperties::GetValueInput(node, 1);
        let effect = NodeProperties::GetEffectInput(node, 0);
        let mut state = LoadElimination_AbstractStateForEffectNodes::Get(&raw const (*this).node_states_, effect);
        if state.is_null() {
            return Reducer::NoChange();
        }
        // Check if the {elements} already have the fixed array map.
        let mut elements_maps = ZoneCompactSet::<MapRef>::new();
        let fixed_array_maps = ZoneCompactSet::<MapRef>::new_MapRef(JSHeapBroker::fixed_array_map(Self::broker(this)));
        if LoadElimination_AbstractState::LookupMaps(state, elements, &raw mut elements_maps)
            && fixed_array_maps.contains::<ObjectData>(elements_maps)
        {
            AdvancedReducer::ReplaceWithValue(
                this as *mut AdvancedReducer,
                node,
                elements,
                effect,
                std::ptr::null_mut::<Node>(),
            );
            return AdvancedReducer::Replace(elements);
        }
        // We know that the resulting elements have the fixed array map.
        state = LoadElimination_AbstractState::SetMaps(state, node, fixed_array_maps, Self::zone(this));
        // Kill the previous elements on {object}.
        state = LoadElimination_AbstractState::KillField(
            state,
            object,
            Self::FieldIndexOf_i32(offset_of!(JSObject, elements_) as i32, kTaggedSize),
            MaybeHandle::<Name>::new(),
            Self::zone(this),
        );
        // Add the new elements on {object}.
        state = LoadElimination_AbstractState::AddField(
            state,
            object,
            Self::FieldIndexOf_i32(offset_of!(JSObject, elements_) as i32, kTaggedSize),
            LoadElimination_FieldInfo::new_Node_ptr(
                node,
                machine_representation::kTaggedPointer,
                MaybeHandle::<Name>::new(),
                ConstFieldInfo::None_(),
            ),
            Self::zone(this),
        );
        Self::UpdateState(this, node, state)
    }

    pub unsafe fn ReduceMaybeGrowFastElements(this: *mut Self, node: *mut Node) -> Reduction {
        let params = *GrowFastElementsParametersOf(Node::op(node));
        let object = NodeProperties::GetValueInput(node, 0);
        let effect = NodeProperties::GetEffectInput(node, 0);
        let mut state = LoadElimination_AbstractStateForEffectNodes::Get(&raw const (*this).node_states_, effect);
        if state.is_null() {
            return Reducer::NoChange();
        }
        if GrowFastElementsParameters::mode(&raw const params) == grow_fast_elements_mode::kDoubleElements {
            // We know that the resulting elements have the fixed double array map.
            state = LoadElimination_AbstractState::SetMaps(
                state,
                node,
                ZoneCompactSet::<MapRef>::new_MapRef(JSHeapBroker::fixed_double_array_map(Self::broker(this))),
                Self::zone(this),
            );
        } else {
            // We know that the resulting elements have the fixed array map or the COW
            // version thereof (if we didn't grow and it was already COW before).
            let fixed_array_maps = ZoneCompactSet::<MapRef>::new_initializer_list_MapRef(
                initializer_list::<MapRef> {
                    __begin_: &[
                        JSHeapBroker::fixed_array_map(Self::broker(this)),
                        JSHeapBroker::fixed_cow_array_map(Self::broker(this)),
                    ] as *const [MapRef; 2] as *const MapRef,
                    __size_: 2,
                },
                Self::zone(this),
            );
            state = LoadElimination_AbstractState::SetMaps(state, node, fixed_array_maps, Self::zone(this));
        }
        // Kill the previous elements on {object}.
        state = LoadElimination_AbstractState::KillField(
            state,
            object,
            Self::FieldIndexOf_i32(offset_of!(JSObject, elements_) as i32, kTaggedSize),
            MaybeHandle::<Name>::new(),
            Self::zone(this),
        );
        // Add the new elements on {object}.
        state = LoadElimination_AbstractState::AddField(
            state,
            object,
            Self::FieldIndexOf_i32(offset_of!(JSObject, elements_) as i32, kTaggedSize),
            LoadElimination_FieldInfo::new_Node_ptr(
                node,
                machine_representation::kTaggedPointer,
                MaybeHandle::<Name>::new(),
                ConstFieldInfo::None_(),
            ),
            Self::zone(this),
        );
        Self::UpdateState(this, node, state)
    }

    pub unsafe fn ReduceTransitionElementsKind(this: *mut Self, node: *mut Node) -> Reduction {
        let transition = *ElementsTransitionOf(Node::op(node));
        let object = NodeProperties::GetValueInput(node, 0);
        let source_map = ElementsTransition::source(&raw const transition);
        let target_map = ElementsTransition::target(&raw const transition);
        let effect = NodeProperties::GetEffectInput(node, 0);
        let mut state = LoadElimination_AbstractStateForEffectNodes::Get(&raw const (*this).node_states_, effect);
        if state.is_null() {
            return Reducer::NoChange();
        }
        match ElementsTransition::mode(&raw const transition) {
            ElementsTransition::kFastTransition => {}
            ElementsTransition::kSlowTransition => {
                // Kill the elements as well.
                let alias_info = LoadElimination_AliasStateInfo::new_MapRef(state, object, source_map);
                state = LoadElimination_AbstractState::KillField_AliasStateInfo_ref(
                    state,
                    &raw const alias_info,
                    Self::FieldIndexOf_i32(offset_of!(JSObject, elements_) as i32, kTaggedSize),
                    MaybeHandle::<Name>::new(),
                    Self::zone(this),
                );
            }
            _ => {}
        }
        let mut object_maps = ZoneCompactSet::<MapRef>::new();
        if LoadElimination_AbstractState::LookupMaps(state, object, &raw mut object_maps) {
            if ZoneCompactSet::<MapRef>::new_MapRef(target_map).contains::<ObjectData>(object_maps) {
                // The {object} already has the {target_map}, so this TransitionElements
                // {node} is fully redundant (independent of what {source_map} is).
                return AdvancedReducer::Replace(effect);
            }
            let a_1 = ZoneCompactSet::<MapRef>::new_MapRef(source_map);
            if object_maps.contains::<ObjectData>(a_1) {
                ZoneCompactSet::<MapRef>::remove(&raw mut object_maps, source_map, Self::zone(this));
                ZoneCompactSet::<MapRef>::insert(&raw mut object_maps, target_map, Self::zone(this));
                let alias_info = LoadElimination_AliasStateInfo::new_MapRef(state, object, source_map);
                state = LoadElimination_AbstractState::KillMaps_AliasStateInfo_ref(
                    state,
                    &raw const alias_info,
                    Self::zone(this),
                );
                state = LoadElimination_AbstractState::SetMaps(state, object, object_maps, Self::zone(this));
            }
        } else {
            let alias_info = LoadElimination_AliasStateInfo::new_MapRef(state, object, source_map);
            state = LoadElimination_AbstractState::KillMaps_AliasStateInfo_ref(
                state,
                &raw const alias_info,
                Self::zone(this),
            );
        }
        Self::UpdateState(this, node, state)
    }

    pub unsafe fn ReduceTransitionElementsKindOrCheckMap(this: *mut Self, node: *mut Node) -> Reduction {
        let transition = *ElementsTransitionWithMultipleSourcesOf(Node::op(node));
        let object = NodeProperties::GetValueInput(node, 0);
        let source_maps = ElementsTransitionWithMultipleSources::sources(&raw const transition);
        let target_map = ElementsTransitionWithMultipleSources::target(&raw const transition);
        let effect = NodeProperties::GetEffectInput(node, 0);
        let mut state = LoadElimination_AbstractStateForEffectNodes::Get(&raw const (*this).node_states_, effect);
        if state.is_null() {
            return Reducer::NoChange();
        }
        let mut begin_1 = ZoneCompactSet::<MapRef>::begin(source_maps);
        let end_1 = ZoneCompactSet::<MapRef>::end(source_maps);
        while begin_1.op_ne(end_1) {
            let source_map = begin_1.op_deref();
            if !IsSimpleMapChangeTransition(
                MapRef::elements_kind(&raw const source_map),
                MapRef::elements_kind(&raw const target_map),
            ) {
                // Kill the elements as well.
                let alias_info = LoadElimination_AliasStateInfo::new_MapRef(state, object, source_map);
                state = LoadElimination_AbstractState::KillField_AliasStateInfo_ref(
                    state,
                    &raw const alias_info,
                    Self::FieldIndexOf_i32(offset_of!(JSObject, elements_) as i32, kTaggedSize),
                    MaybeHandle::<Name>::new(),
                    Self::zone(this),
                );
            }
            ZoneCompactSet_MapRef_const_iterator::op_inc(&raw mut begin_1);
        }
        let mut object_maps = ZoneCompactSet::<MapRef>::new();
        if LoadElimination_AbstractState::LookupMaps(state, object, &raw mut object_maps) {
            if ZoneCompactSet::<MapRef>::new_MapRef(target_map).contains::<ObjectData>(object_maps) {
                // The {object} already has the {target_map}, so this TransitionElements
                // {node} is fully redundant (independent of what {source_map} is).
                return AdvancedReducer::Replace(effect);
            }
            let mut begin_2 = ZoneCompactSet::<MapRef>::begin(source_maps);
            let end_2 = ZoneCompactSet::<MapRef>::end(source_maps);
            while begin_2.op_ne(end_2) {
                let source_map = begin_2.op_deref();
                let a_1 = ZoneCompactSet::<MapRef>::new_MapRef(source_map);
                if object_maps.contains::<ObjectData>(a_1) {
                    ZoneCompactSet::<MapRef>::remove(&raw mut object_maps, source_map, Self::zone(this));
                    ZoneCompactSet::<MapRef>::insert(&raw mut object_maps, target_map, Self::zone(this));
                    let alias_info = LoadElimination_AliasStateInfo::new_MapRef(state, object, source_map);
                    state = LoadElimination_AbstractState::KillMaps_AliasStateInfo_ref(
                        state,
                        &raw const alias_info,
                        Self::zone(this),
                    );
                    state = LoadElimination_AbstractState::SetMaps(state, object, object_maps, Self::zone(this));
                }
                ZoneCompactSet_MapRef_const_iterator::op_inc(&raw mut begin_2);
            }
        } else {
            let mut begin_3 = ZoneCompactSet::<MapRef>::begin(source_maps);
            let end_3 = ZoneCompactSet::<MapRef>::end(source_maps);
            while begin_3.op_ne(end_3) {
                let source_map = begin_3.op_deref();
                let alias_info = LoadElimination_AliasStateInfo::new_MapRef(state, object, source_map);
                state = LoadElimination_AbstractState::KillMaps_AliasStateInfo_ref(
                    state,
                    &raw const alias_info,
                    Self::zone(this),
                );
                ZoneCompactSet_MapRef_const_iterator::op_inc(&raw mut begin_3);
            }
        }
        state = LoadElimination_AbstractState::SetMaps(
            state,
            object,
            ZoneCompactSet::<MapRef>::new_MapRef(target_map),
            Self::zone(this),
        );
        Self::UpdateState(this, node, state)
    }

    pub unsafe fn ReduceTransitionAndStoreElement(this: *mut Self, node: *mut Node) -> Reduction {
        let object = NodeProperties::GetValueInput(node, 0);
        let double_map = DoubleMapParameterOf(Node::op(node));
        let fast_map = FastMapParameterOf(Node::op(node));
        let effect = NodeProperties::GetEffectInput(node, 0);
        let mut state = LoadElimination_AbstractStateForEffectNodes::Get(&raw const (*this).node_states_, effect);
        if state.is_null() {
            return Reducer::NoChange();
        }
        // We need to add the double and fast maps to the set of possible maps for
        // this object, because we don't know which of those we'll transition to.
        // Additionally, we should kill all alias information.
        let mut object_maps = ZoneCompactSet::<MapRef>::new();
        if LoadElimination_AbstractState::LookupMaps(state, object, &raw mut object_maps) {
            ZoneCompactSet::<MapRef>::insert(&raw mut object_maps, double_map, Self::zone(this));
            ZoneCompactSet::<MapRef>::insert(&raw mut object_maps, fast_map, Self::zone(this));
            state = LoadElimination_AbstractState::KillMaps(state, object, Self::zone(this));
            state = LoadElimination_AbstractState::SetMaps(state, object, object_maps, Self::zone(this));
        }
        // Kill the elements as well.
        state = LoadElimination_AbstractState::KillField(
            state,
            object,
            Self::FieldIndexOf_i32(offset_of!(JSObject, elements_) as i32, kTaggedSize),
            MaybeHandle::<Name>::new(),
            Self::zone(this),
        );
        Self::UpdateState(this, node, state)
    }

    pub unsafe fn ReduceLoadField(this: *mut Self, node: *mut Node, access: *const FieldAccess) -> Reduction {
        let object = NodeProperties::GetValueInput(node, 0);
        let mut effect = NodeProperties::GetEffectInput(node, 0);
        let control = NodeProperties::GetControlInput(node, 0);
        let mut state = LoadElimination_AbstractStateForEffectNodes::Get(&raw const (*this).node_states_, effect);
        if state.is_null() {
            return Reducer::NoChange();
        }
        if (*access).offset as usize == offset_of!(HeapObject, map_) && (*access).base_is_tagged == kTaggedBase {
            let mut object_maps = ZoneCompactSet::<MapRef>::new();
            if LoadElimination_AbstractState::LookupMaps(state, object, &raw mut object_maps)
                && object_maps.size::<ObjectData>() == 1
            {
                let value = JSGraph::HeapConstantNoHole(
                    Self::jsgraph(this),
                    Handle::<HeapObject>::new_T_172::<Map>(MapRef::object(&object_maps.op_index(0))),
                );
                NodeProperties::SetType(value, Type::OtherInternal());
                AdvancedReducer::ReplaceWithValue(
                    this as *mut AdvancedReducer,
                    node,
                    value,
                    effect,
                    std::ptr::null_mut::<Node>(),
                );
                return AdvancedReducer::Replace(value);
            }
        } else {
            let field_index = Self::FieldIndexOf(access);
            if field_index.op_ne(LoadElimination_IndexRange::Invalid()) {
                let representation = (*access).machine_type.representation();
                let mut lookup_result =
                    LoadElimination_AbstractState::LookupField(state, object, field_index, (*access).const_field_info);
                if lookup_result.is_null() && (*access).const_field_info.IsConst() {
                    // If the access is const and we didn't find anything, also try to look
                    // up information from mutable stores
                    lookup_result =
                        LoadElimination_AbstractState::LookupField(state, object, field_index, ConstFieldInfo::None_());
                }
                if !lookup_result.is_null() {
                    // Make sure we don't reuse values that were recorded with a different
                    // representation or resurrect dead {replacement} nodes.
                    let mut replacement = (*lookup_result).value;
                    if IsCompatible(representation, (*lookup_result).representation) && !Node::IsDead(replacement) {
                        // Introduce a TypeGuard if the type of the {replacement} node is not
                        // a subtype of the original {node}'s type.
                        if !Type::Is(&NodeProperties::GetType(replacement), NodeProperties::GetType(node)) {
                            let replacement_type = Type::Intersect(
                                NodeProperties::GetType(node),
                                NodeProperties::GetType(replacement),
                                TFGraph::zone(Self::graph(this)),
                            );
                            effect = TFGraph::NewNode_Node_ptr_Node_ptr_Node_ptr(
                                Self::graph(this),
                                CommonOperatorBuilder::TypeGuard(Self::common(this), replacement_type),
                                replacement,
                                effect,
                                control,
                            );
                            replacement = effect;
                            NodeProperties::SetType(replacement, replacement_type);
                        }
                        AdvancedReducer::ReplaceWithValue(
                            this as *mut AdvancedReducer,
                            node,
                            replacement,
                            effect,
                            std::ptr::null_mut::<Node>(),
                        );
                        return AdvancedReducer::Replace(replacement);
                    }
                }
                let info = LoadElimination_FieldInfo::new_Node_ptr(
                    node,
                    representation,
                    (*access).name,
                    (*access).const_field_info,
                );
                state = LoadElimination_AbstractState::AddField(state, object, field_index, info, Self::zone(this));
            }
        }
        if (*access).map.has_value() {
            state = LoadElimination_AbstractState::SetMaps(
                state,
                node,
                ZoneCompactSet::<MapRef>::new_MapRef((*access).map.compiler_op_deref_const_071cb()),
                Self::zone(this),
            );
        }
        Self::UpdateState(this, node, state)
    }

    pub unsafe fn ReduceStoreField(this: *mut Self, node: *mut Node, access: *const FieldAccess) -> Reduction {
        let object = NodeProperties::GetValueInput(node, 0);
        let new_value = NodeProperties::GetValueInput(node, 1);
        let effect = NodeProperties::GetEffectInput(node, 0);
        let mut state = LoadElimination_AbstractStateForEffectNodes::Get(&raw const (*this).node_states_, effect);
        if state.is_null() {
            return Reducer::NoChange();
        }
        if (*access).offset as usize == offset_of!(HeapObject, map_) && (*access).base_is_tagged == kTaggedBase {
            // Kill all potential knowledge about the {object}s map.
            state = LoadElimination_AbstractState::KillMaps(state, object, Self::zone(this));
            let new_value_type = NodeProperties::GetType(new_value);
            if new_value_type.IsHeapConstant() {
                // Record the new {object} map information.
                let object_maps = ZoneCompactSet::<MapRef>::new_MapRef(ObjectRef::AsMap(
                    &HeapConstantType::Ref(Type::AsHeapConstant(&raw const new_value_type)).base,
                ));
                state = LoadElimination_AbstractState::SetMaps(state, object, object_maps, Self::zone(this));
            }
        } else {
            let field_index = Self::FieldIndexOf(access);
            if field_index.op_ne(LoadElimination_IndexRange::Invalid()) {
                let is_const_store = (*access).const_field_info.IsConst();
                let representation = (*access).machine_type.representation();
                let lookup_result =
                    LoadElimination_AbstractState::LookupField(state, object, field_index, (*access).const_field_info);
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
                        && !IsCompatible(representation, (*lookup_result).representation);
                    let illegal_double_const_store = is_const_store && !(*access).is_store_in_literal;
                    if incompatible_representation || illegal_double_const_store {
                        let control = NodeProperties::GetControlInput(node, 0);
                        let unreachable = TFGraph::NewNode_Node_ptr_Node_ptr(
                            Self::graph(this),
                            CommonOperatorBuilder::Unreachable(Self::common(this)),
                            effect,
                            control,
                        );
                        return AdvancedReducer::Replace(unreachable);
                    }
                    if (*lookup_result).value == new_value {
                        // This store is fully redundant.
                        return AdvancedReducer::Replace(effect);
                    }
                }
                // Kill all potentially aliasing fields and record the new value.
                let mut new_info = LoadElimination_FieldInfo::new_Node_ptr(
                    new_value,
                    representation,
                    (*access).name,
                    (*access).const_field_info,
                );
                if is_const_store && (*access).is_store_in_literal {
                    // We only kill const information when there is a chance that we
                    // previously stored information about the given const field (namely,
                    // when we observe const stores to literals).
                    state = LoadElimination_AbstractState::KillConstField(state, object, field_index, Self::zone(this));
                }
                state = LoadElimination_AbstractState::KillField(
                    state,
                    object,
                    field_index,
                    (*access).name,
                    Self::zone(this),
                );
                state = LoadElimination_AbstractState::AddField(state, object, field_index, new_info, Self::zone(this));
                if is_const_store {
                    // For const stores, we track information in both the const and the
                    // mutable world to guard against field accesses that should have
                    // been marked const, but were not.
                    new_info.const_field_info = ConstFieldInfo::None_();
                    state =
                        LoadElimination_AbstractState::AddField(state, object, field_index, new_info, Self::zone(this));
                }
            } else {
                // Unsupported StoreField operator.
                state = LoadElimination_AbstractState::KillFields(state, object, (*access).name, Self::zone(this));
            }
        }
        Self::UpdateState(this, node, state)
    }

    pub unsafe fn ReduceLoadElement(this: *mut Self, node: *mut Node) -> Reduction {
        let object = NodeProperties::GetValueInput(node, 0);
        let index = NodeProperties::GetValueInput(node, 1);
        let effect = NodeProperties::GetEffectInput(node, 0);
        let mut state = LoadElimination_AbstractStateForEffectNodes::Get(&raw const (*this).node_states_, effect);
        if state.is_null() {
            return Reducer::NoChange();
        }
        // Only handle loads that do not require truncations.
        let access = ElementAccessOf(Node::op(node));
        match (*access).machine_type.representation() {
            machine_representation::kNone
            | machine_representation::kBit
            | machine_representation::kWord8
            | machine_representation::kWord16
            | machine_representation::kWord32
            | machine_representation::kWord64
            | machine_representation::kFloat16RawBits
            | machine_representation::kFloat16
            | machine_representation::kFloat32
            | machine_representation::kCompressedPointer
            | machine_representation::kCompressed
            | machine_representation::kProtectedPointer
            | machine_representation::kTrustedPointer
            | machine_representation::kSandboxedPointer => {
                // TODO(turbofan): Add support for doing the truncations.
            }
            machine_representation::kFloat64
            | machine_representation::kSimd128
            | machine_representation::kSimd256
            | machine_representation::kTaggedSigned
            | machine_representation::kTaggedPointer
            | machine_representation::kTagged
            | machine_representation::kMapWord => {
                let replacement = LoadElimination_AbstractState::LookupElement(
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
                    if !Node::IsDead(replacement)
                        && Type::Is(&NodeProperties::GetType(replacement), NodeProperties::GetType(node))
                    {
                        AdvancedReducer::ReplaceWithValue(
                            this as *mut AdvancedReducer,
                            node,
                            replacement,
                            effect,
                            std::ptr::null_mut::<Node>(),
                        );
                        return AdvancedReducer::Replace(replacement);
                    }
                }
                state = LoadElimination_AbstractState::AddElement(
                    state,
                    object,
                    index,
                    node,
                    (*access).machine_type.representation(),
                    Self::zone(this),
                );
                return Self::UpdateState(this, node, state);
            }
            _ => {}
        }
        Reducer::NoChange()
    }

    pub unsafe fn ReduceStoreElement(this: *mut Self, node: *mut Node) -> Reduction {
        let access = ElementAccessOf(Node::op(node));
        let object = NodeProperties::GetValueInput(node, 0);
        let index = NodeProperties::GetValueInput(node, 1);
        let new_value = NodeProperties::GetValueInput(node, 2);
        let effect = NodeProperties::GetEffectInput(node, 0);
        let mut state = LoadElimination_AbstractStateForEffectNodes::Get(&raw const (*this).node_states_, effect);
        if state.is_null() {
            return Reducer::NoChange();
        }
        let old_value =
            LoadElimination_AbstractState::LookupElement(state, object, index, (*access).machine_type.representation());
        if old_value == new_value {
            // This store is fully redundant.
            return AdvancedReducer::Replace(effect);
        }
        // Kill all potentially aliasing elements.
        state = LoadElimination_AbstractState::KillElement(state, object, index, Self::zone(this));
        // Only record the new value if the store doesn't have an implicit truncation.
        match (*access).machine_type.representation() {
            machine_representation::kNone
            | machine_representation::kBit
            | machine_representation::kWord8
            | machine_representation::kWord16
            | machine_representation::kWord32
            | machine_representation::kWord64
            | machine_representation::kFloat16RawBits
            | machine_representation::kFloat16
            | machine_representation::kFloat32
            | machine_representation::kCompressedPointer
            | machine_representation::kCompressed
            | machine_representation::kSandboxedPointer
            | machine_representation::kProtectedPointer
            | machine_representation::kTrustedPointer => {
                // TODO(turbofan): Add support for doing the truncations.
            }
            machine_representation::kFloat64
            | machine_representation::kSimd128
            | machine_representation::kSimd256
            | machine_representation::kTaggedSigned
            | machine_representation::kTaggedPointer
            | machine_representation::kTagged
            | machine_representation::kMapWord => {
                state = LoadElimination_AbstractState::AddElement(
                    state,
                    object,
                    index,
                    new_value,
                    (*access).machine_type.representation(),
                    Self::zone(this),
                );
            }
            _ => {}
        }
        Self::UpdateState(this, node, state)
    }

    pub unsafe fn ReduceStoreTypedElement(this: *mut Self, node: *mut Node) -> Reduction {
        let effect = NodeProperties::GetEffectInput(node, 0);
        let state = LoadElimination_AbstractStateForEffectNodes::Get(&raw const (*this).node_states_, effect);
        if state.is_null() {
            return Reducer::NoChange();
        }
        Self::UpdateState(this, node, state)
    }

    pub unsafe fn UpdateStateForPhi(
        this: *mut Self,
        state: *const LoadElimination_AbstractState,
        effect_phi: *mut Node,
        phi: *mut Node,
    ) -> *const LoadElimination_AbstractState {
        let predecessor_count = Node::InputCount(phi).wrapping_sub(1);
        // TODO(jarin) Consider doing a union here. At the moment, we just keep this
        // consistent with AbstractState::Merge.

        // Check if all the inputs have the same maps.
        let mut input_state = LoadElimination_AbstractStateForEffectNodes::Get(
            &raw const (*this).node_states_,
            NodeProperties::GetEffectInput(effect_phi, 0),
        );
        let mut object_maps = ZoneCompactSet::<MapRef>::new();
        if !LoadElimination_AbstractState::LookupMaps(input_state, Node::InputAt(phi, 0), &raw mut object_maps) {
            return state;
        }
        for i in 1..predecessor_count {
            input_state = LoadElimination_AbstractStateForEffectNodes::Get(
                &raw const (*this).node_states_,
                NodeProperties::GetEffectInput(effect_phi, i),
            );
            let mut input_maps = ZoneCompactSet::<MapRef>::new();
            if !LoadElimination_AbstractState::LookupMaps(input_state, Node::InputAt(phi, i), &raw mut input_maps) {
                return state;
            }
            if crate::src::zone::zone_compact_set::op_ne(input_maps, object_maps) {
                return state;
            }
        }
        LoadElimination_AbstractState::SetMaps(state, phi, object_maps, Self::zone(this))
    }

    pub unsafe fn ReduceEffectPhi(this: *mut Self, node: *mut Node) -> Reduction {
        let effect0 = NodeProperties::GetEffectInput(node, 0);
        let control = NodeProperties::GetControlInput(node, 0);
        let state0 = LoadElimination_AbstractStateForEffectNodes::Get(&raw const (*this).node_states_, effect0);
        if state0.is_null() {
            return Reducer::NoChange();
        }
        if Node::opcode(control) == IrOpcode::kLoop {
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
            if LoadElimination_AbstractStateForEffectNodes::Get(&raw const (*this).node_states_, effect).is_null() {
                return Reducer::NoChange();
            }
        }
        // Make a copy of the first input's state and merge with the state
        // from other inputs.
        let state = Zone::internal_New_T_102_d0c89::<LoadElimination_AbstractState>(Self::zone(this), state0);
        for i in 1..input_count {
            let input = NodeProperties::GetEffectInput(node, i);
            LoadElimination_AbstractState::Merge(
                state,
                LoadElimination_AbstractStateForEffectNodes::Get(&raw const (*this).node_states_, input),
                Self::zone(this),
            );
        }
        // For each phi, try to compute the new state for the phi from
        // the inputs.
        let mut state_with_phis = state as *const LoadElimination_AbstractState;
        let range_1 = Node::uses(control);
        let mut begin_1 = range_1.begin();
        let end_1 = range_1.end();
        while begin_1.op_ne(end_1) {
            let use_ = begin_1.op_deref();
            if Node::opcode(use_) == IrOpcode::kPhi {
                state_with_phis = Self::UpdateStateForPhi(this, state_with_phis, node, use_);
            }
            Node_Uses_const_iterator::op_inc(&raw mut begin_1);
        }
        Self::UpdateState(this, node, state_with_phis)
    }

    pub unsafe fn ReduceStart(this: *mut Self, node: *mut Node) -> Reduction {
        Self::UpdateState(this, node, Self::empty_state())
    }

    pub unsafe fn ReduceOtherNode(this: *mut Self, node: *mut Node) -> Reduction {
        if Operator::EffectInputCount(Node::op(node)) == 1 {
            if Operator::EffectOutputCount(Node::op(node)) == 1 {
                let effect = NodeProperties::GetEffectInput(node, 0);
                let mut state =
                    LoadElimination_AbstractStateForEffectNodes::Get(&raw const (*this).node_states_, effect);
                // If we do not know anything about the predecessor, do not propagate
                // just yet because we will have to recompute anyway once we compute
                // the predecessor.
                if state.is_null() {
                    return Reducer::NoChange();
                }
                // Check if this {node} has some uncontrolled side effects.
                if !Operator::HasProperty(Node::op(node), Operator::kNoWrite) {
                    state = LoadElimination_AbstractState::KillAll(state, Self::zone(this));
                }
                return Self::UpdateState(this, node, state);
            } else {
                // Effect terminators should be handled specially.
                return Reducer::NoChange();
            }
        }
        Reducer::NoChange()
    }

    pub unsafe fn UpdateState(
        this: *mut Self,
        node: *mut Node,
        state: *const LoadElimination_AbstractState,
    ) -> Reduction {
        let original = LoadElimination_AbstractStateForEffectNodes::Get(&raw const (*this).node_states_, node);
        // Only signal that the {node} has Changed, if the information about {state}
        // has changed wrt. the {original}.
        if state != original {
            if original.is_null() || !LoadElimination_AbstractState::Equals(state, original) {
                LoadElimination_AbstractStateForEffectNodes::Set(&raw mut (*this).node_states_, node, state);
                return Reducer::Changed(node);
            }
        }
        Reducer::NoChange()
    }

    pub unsafe fn ComputeLoopStateForStoreField(
        this: *const Self,
        current: *mut Node,
        mut state: *const LoadElimination_AbstractState,
        access: *const FieldAccess,
    ) -> *const LoadElimination_AbstractState {
        let object = NodeProperties::GetValueInput(current, 0);
        if (*access).offset as usize == offset_of!(HeapObject, map_) {
            // Invalidate what we know about the {object}s map.
            state = LoadElimination_AbstractState::KillMaps(state, object, Self::zone(this));
        } else {
            let field_index = Self::FieldIndexOf(access);
            if field_index.op_eq(LoadElimination_IndexRange::Invalid()) {
                state = LoadElimination_AbstractState::KillFields(state, object, (*access).name, Self::zone(this));
            } else {
                state = LoadElimination_AbstractState::KillField(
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

    pub unsafe fn ComputeLoopState(
        this: *const Self,
        node: *mut Node,
        mut state: *const LoadElimination_AbstractState,
    ) -> *const LoadElimination_AbstractState {
        let control = NodeProperties::GetControlInput(node, 0);
        // Allocate zone data structures in a temporary zone with a lifetime limited
        // to this function to avoid blowing up the size of the stage-global zone.
        rt::local!(temp_zone, Zone);
        Zone::ctor(temp_zone, Zone::allocator(Self::zone(this)), c"Temporary scoped zone".as_ptr());
        let _temp_zone = rt::guard(temp_zone);
        let mut element_transitions_ =
            ZoneVector::<LoadElimination_ComputeLoopState_TransitionElementsKindInfo>::new(temp_zone);
        let mut queue = ZoneQueue::<*mut Node>::new(temp_zone);
        let _queue = rt::guard(&raw mut queue);
        rt::local!(visited, ZoneSet_Node_ptr);
        ZoneSet_Node_ptr::ctor(visited, temp_zone);
        let _visited = rt::guard(visited);
        set_Node_ptr_085b::__Cr_insert_T_15317(visited as *mut set_Node_ptr_085b, &raw const node);
        {
            let mut i: i32 = 1;
            while i < Node::InputCount(control) {
                queue_Node_ptr_ZoneDeque_Node_ptr::__Cr_push_T_69f69::<64>(
                    &raw mut queue.base,
                    &mut Node::InputAt(node, i),
                );
                i = i.wrapping_add(1);
            }
        }
        while !queue_Node_ptr_ZoneDeque_Node_ptr::__Cr_empty_const_58325(&raw const queue.base) {
            let current = *queue_Node_ptr_ZoneDeque_Node_ptr::__Cr_front_c336d::<64>(&raw mut queue.base);
            queue_Node_ptr_ZoneDeque_Node_ptr::__Cr_pop_d05ad::<64>(&raw mut queue.base);
            if __Cr_op_eq_T_T_750d1::<*mut Node, __Cr___tree_node_c55ed<*mut Node, *mut Node>>(
                set_Node_ptr_085b::find_Node_ptr_ref(visited as *mut set_Node_ptr_085b, &raw const current),
                set_Node_ptr_085b::__Cr_end_fab3b::<__Cr___tree_node_c55ed<*mut Node, *mut Node>>(
                    visited as *mut set_Node_ptr_085b,
                ),
            ) {
                set_Node_ptr_085b::__Cr_insert_T_15317(visited as *mut set_Node_ptr_085b, &raw const current);
                if !Operator::HasProperty(Node::op(current), Operator::kNoWrite) {
                    match Node::opcode(current) {
                        IrOpcode::kEnsureWritableFastElements => {
                            let object = NodeProperties::GetValueInput(current, 0);
                            state = LoadElimination_AbstractState::KillField(
                                state,
                                object,
                                Self::FieldIndexOf_i32(offset_of!(JSObject, elements_) as i32, kTaggedSize),
                                MaybeHandle::<Name>::new(),
                                Self::zone(this),
                            );
                        }
                        IrOpcode::kMaybeGrowFastElements => {
                            let object = NodeProperties::GetValueInput(current, 0);
                            state = LoadElimination_AbstractState::KillField(
                                state,
                                object,
                                Self::FieldIndexOf_i32(offset_of!(JSObject, elements_) as i32, kTaggedSize),
                                MaybeHandle::<Name>::new(),
                                Self::zone(this),
                            );
                        }
                        IrOpcode::kTransitionElementsKind => {
                            let transition = *ElementsTransitionOf(Node::op(current));
                            let object = NodeProperties::GetValueInput(current, 0);
                            let mut object_maps = ZoneCompactSet::<MapRef>::new();
                            if !LoadElimination_AbstractState::LookupMaps(state, object, &raw mut object_maps)
                                || !ZoneCompactSet::<MapRef>::new_MapRef(ElementsTransition::target(
                                    &raw const transition,
                                ))
                                .contains::<ObjectData>(object_maps)
                            {
                                ZoneVector::<LoadElimination_ComputeLoopState_TransitionElementsKindInfo>::internal_push_back_T_ed28d(&raw mut element_transitions_, &mut LoadElimination_ComputeLoopState_TransitionElementsKindInfo { transition, object });
                            }
                        }
                        IrOpcode::kTransitionElementsKindOrCheckMap => {
                            let transition = *ElementsTransitionWithMultipleSourcesOf(Node::op(current));
                            let object = NodeProperties::GetValueInput(current, 0);
                            let mut object_maps = ZoneCompactSet::<MapRef>::new();
                            let target = ElementsTransitionWithMultipleSources::target(&raw const transition);
                            if !LoadElimination_AbstractState::LookupMaps(state, object, &raw mut object_maps)
                                || !ZoneCompactSet::<MapRef>::new_MapRef(target).contains::<ObjectData>(object_maps)
                            {
                                let range_1 = ElementsTransitionWithMultipleSources::sources(&raw const transition);
                                let mut begin_1 = ZoneCompactSet::<MapRef>::begin(range_1);
                                let end_1 = ZoneCompactSet::<MapRef>::end(range_1);
                                while begin_1.op_ne(end_1) {
                                    let source = begin_1.op_deref();
                                    let mode: ElementsTransition_Mode = if IsSimpleMapChangeTransition(
                                        MapRef::elements_kind(&raw const source),
                                        MapRef::elements_kind(&raw const target),
                                    ) {
                                        ElementsTransition::kFastTransition
                                    } else {
                                        ElementsTransition::kSlowTransition
                                    };
                                    ZoneVector::<LoadElimination_ComputeLoopState_TransitionElementsKindInfo>::internal_push_back_T_ed28d(&raw mut element_transitions_, &mut LoadElimination_ComputeLoopState_TransitionElementsKindInfo { transition: ElementsTransition::new(mode, source, target), object });
                                    ZoneCompactSet_MapRef_const_iterator::op_inc(&raw mut begin_1);
                                }
                            }
                        }
                        IrOpcode::kTransitionAndStoreElement => {
                            let object = NodeProperties::GetValueInput(current, 0);
                            // Invalidate what we know about the {object}s map.
                            state = LoadElimination_AbstractState::KillMaps(state, object, Self::zone(this));
                            // Kill the elements as well.
                            state = LoadElimination_AbstractState::KillField(
                                state,
                                object,
                                Self::FieldIndexOf_i32(offset_of!(JSObject, elements_) as i32, kTaggedSize),
                                MaybeHandle::<Name>::new(),
                                Self::zone(this),
                            );
                        }
                        IrOpcode::kStoreField => {
                            let access = *FieldAccessOf(Node::op(current));
                            state = Self::ComputeLoopStateForStoreField(this, current, state, &raw const access);
                        }
                        IrOpcode::kStoreElement => {
                            let object = NodeProperties::GetValueInput(current, 0);
                            let index = NodeProperties::GetValueInput(current, 1);
                            state = LoadElimination_AbstractState::KillElement(state, object, index, Self::zone(this));
                        }
                        IrOpcode::kCheckMaps => {
                            let p = CheckMapsParametersOf(Node::op(current));
                            if base_op_and_T_T_19eff(
                                CheckMapsParameters::flags(p),
                                op_or(
                                    check_maps_flag::kTryMigrateInstance,
                                    check_maps_flag::kTryMigrateInstanceAndDeopt,
                                ),
                            )
                            .base_to_u8_const_a53a3()
                                != 0
                            {
                                let object = NodeProperties::GetValueInput(current, 0);
                                state = LoadElimination_AbstractState::KillFields(
                                    state,
                                    object,
                                    MaybeHandle::<Name>::new(),
                                    Self::zone(this),
                                );
                                state = LoadElimination_AbstractState::KillConstField(
                                    state,
                                    object,
                                    LoadElimination_IndexRange::new_i32(0, Self::kMaxTrackedFieldsPerObject as i32),
                                    Self::zone(this),
                                );
                            }
                        }
                        IrOpcode::kStoreTypedElement => {
                            // Doesn't affect anything we track with the state currently.
                        }
                        _ => return LoadElimination_AbstractState::KillAll(state, Self::zone(this)),
                    }
                }
                let mut i: i32 = 0;
                while i < Operator::EffectInputCount(Node::op(current)) {
                    queue_Node_ptr_ZoneDeque_Node_ptr::__Cr_push_T_69f69::<64>(
                        &raw mut queue.base,
                        &mut NodeProperties::GetEffectInput(current, i),
                    );
                    i = i.wrapping_add(1);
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
                ZoneVector::<LoadElimination_ComputeLoopState_TransitionElementsKindInfo>::begin(
                    &raw mut element_transitions_,
                ),
                ZoneVector::<LoadElimination_ComputeLoopState_TransitionElementsKindInfo>::end(
                    &raw mut element_transitions_,
                ),
            ) {
                let alias_info = LoadElimination_AliasStateInfo::new_MapRef(
                    state,
                    (*t).object,
                    ElementsTransition::source(&raw const (*t).transition),
                );
                state = LoadElimination_AbstractState::KillMaps_AliasStateInfo_ref(
                    state,
                    &raw const alias_info,
                    Self::zone(this),
                );
            }
        }
        for t in rt::each(
            ZoneVector::<LoadElimination_ComputeLoopState_TransitionElementsKindInfo>::begin(
                &raw mut element_transitions_,
            ),
            ZoneVector::<LoadElimination_ComputeLoopState_TransitionElementsKindInfo>::end(
                &raw mut element_transitions_,
            ),
        ) {
            match ElementsTransition::mode(&raw const (*t).transition) {
                ElementsTransition::kFastTransition => {}
                ElementsTransition::kSlowTransition => {
                    let alias_info = LoadElimination_AliasStateInfo::new_MapRef(
                        state,
                        (*t).object,
                        ElementsTransition::source(&raw const (*t).transition),
                    );
                    state = LoadElimination_AbstractState::KillField_AliasStateInfo_ref(
                        state,
                        &raw const alias_info,
                        Self::FieldIndexOf_i32(offset_of!(JSObject, elements_) as i32, kTaggedSize),
                        MaybeHandle::<Name>::new(),
                        Self::zone(this),
                    );
                }
                _ => {}
            }
        }
        state
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadElimination_ComputeLoopState_TransitionElementsKindInfo {
    pub transition: ElementsTransition,
    pub object: *mut Node,
}

impl LoadElimination {
    pub unsafe fn FieldIndexOf_i32(offset: i32, representation_size: i32) -> LoadElimination_IndexRange {
        let field_index = (offset / kTaggedSize).wrapping_sub(1);
        LoadElimination_IndexRange::new_i32(field_index, representation_size / kTaggedSize)
    }

    pub unsafe fn FieldIndexOf(access: *const FieldAccess) -> LoadElimination_IndexRange {
        let rep = (*access).machine_type.representation();
        match rep {
            machine_representation::kNone
            | machine_representation::kBit
            | machine_representation::kSimd128
            | machine_representation::kSimd256
            | machine_representation::kFloat16RawBits => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            machine_representation::kWord8
            | machine_representation::kWord16
            | machine_representation::kFloat16
            | machine_representation::kFloat32 => {
                // Currently untracked.
                return LoadElimination_IndexRange::Invalid();
            }
            machine_representation::kFloat64
            | machine_representation::kWord32
            | machine_representation::kWord64
            | machine_representation::kTaggedSigned
            | machine_representation::kTaggedPointer
            | machine_representation::kTagged
            | machine_representation::kMapWord
            | machine_representation::kCompressedPointer
            | machine_representation::kCompressed
            | machine_representation::kProtectedPointer
            | machine_representation::kTrustedPointer
            | machine_representation::kSandboxedPointer => {}
            _ => {}
        }
        let representation_size = ElementSizeInBytes(rep);
        // We currently only track fields that are at least tagged pointer sized.
        // We assume that indirect pointers are tagged pointer sized if we see them
        // here since they should only ever be used in pointer compression
        // configurations.
        if representation_size < kTaggedSize {
            return LoadElimination_IndexRange::Invalid();
        }
        if (*access).base_is_tagged != kTaggedBase {
            // We currently only track tagged objects.
            return LoadElimination_IndexRange::Invalid();
        }
        Self::FieldIndexOf_i32((*access).offset, representation_size)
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadElimination {
    pub base: AdvancedReducer,
    pub broker_: *mut JSHeapBroker,
    pub node_states_: LoadElimination_AbstractStateForEffectNodes,
    pub jsgraph_: *mut JSGraph,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadElimination_vtable {
    pub destroy: unsafe fn(*mut LoadElimination),
    pub delete: unsafe fn(*mut LoadElimination),
    pub reducer_name: unsafe fn(*const LoadElimination) -> *const i8,
    pub Finalize: unsafe fn(*mut LoadElimination),
    pub Reduce: unsafe fn(*mut LoadElimination, *mut Node) -> Reduction,
}

impl rt::Destroy for LoadElimination {
    #[inline(always)]
    unsafe fn destroy(this: *mut LoadElimination) { LoadElimination::dtor(this) }
}

pub static LoadElimination_VTABLE: rt::Const<(rt::VTable<LoadElimination_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LoadElimination_vtable {
        destroy: LoadElimination::dtor,
        delete: |p0| unsafe {
            LoadElimination::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        reducer_name: LoadElimination::reducer_name,
        Finalize: |p0| unsafe { Reducer::Finalize(p0 as *mut Reducer) },
        Reduce: LoadElimination::Reduce,
    },
},));

impl LoadElimination {
    #[inline]
    pub unsafe fn new(
        editor: *mut AdvancedReducer_Editor,
        broker: *mut JSHeapBroker,
        jsgraph: *mut JSGraph,
        zone: *mut Zone,
    ) -> Self {
        let mut this = Self {
            base: AdvancedReducer::new(editor),
            broker_: broker,
            node_states_: LoadElimination_AbstractStateForEffectNodes::new(zone),
            jsgraph_: jsgraph,
        };
        this.base.base.vptr = &raw const LoadElimination_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { AdvancedReducer::dtor(this as *mut AdvancedReducer); }

    #[inline]
    pub unsafe fn reducer_name(this: *const Self) -> *const i8 { c"LoadElimination".as_ptr() }

    pub const kMaxTrackedElements: usize = 8;
}

/// Abstract state to approximate the current state of an element along the
/// effect paths through the graph.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadElimination_AbstractElements {
    pub elements_: [LoadElimination_AbstractElements_Element; LoadElimination::kMaxTrackedElements],
    pub next_index_: usize,
}

impl LoadElimination_AbstractElements {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        rt::construct_array(
            &raw mut (*this).elements_ as *mut LoadElimination_AbstractElements_Element,
            rt::len(&raw const (*this).elements_),
            |e_1| *e_1 = LoadElimination_AbstractElements_Element::new(),
        );
        (*this).next_index_ = 0;
        let mut i: usize = 0;
        while i < rt::len(&raw const (*this).elements_) {
            *(&raw mut (*this).elements_ as *mut LoadElimination_AbstractElements_Element).add(i) =
                LoadElimination_AbstractElements_Element::new();
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn ctor_Node_ptr(
        this: *mut Self,
        object: *mut Node,
        index: *mut Node,
        value: *mut Node,
        representation: MachineRepresentation,
        zone: *mut Zone,
    ) {
        Self::ctor(this, zone);
        *(&raw mut (*this).elements_ as *mut LoadElimination_AbstractElements_Element).add({
            let v_1 = (*this).next_index_;
            (*this).next_index_ = v_1.wrapping_add(1);
            v_1
        }) = LoadElimination_AbstractElements_Element::new_Node_ptr(object, index, value, representation);
    }

    #[inline]
    pub unsafe fn Extend(
        this: *const Self,
        object: *mut Node,
        index: *mut Node,
        value: *mut Node,
        representation: MachineRepresentation,
        zone: *mut Zone,
    ) -> *const Self {
        let that = Zone::internal_New_T_102_d0c89::<Self>(zone, this);
        *(&raw mut (*that).elements_ as *mut LoadElimination_AbstractElements_Element).add((*that).next_index_) =
            LoadElimination_AbstractElements_Element::new_Node_ptr(object, index, value, representation);
        (*that).next_index_ = (*that).next_index_.wrapping_add(1) % rt::len(&raw const (*this).elements_);
        that
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadElimination_AbstractElements_Element {
    pub object: *mut Node,
    pub index: *mut Node,
    pub value: *mut Node,
    pub representation: MachineRepresentation,
}

impl LoadElimination_AbstractElements_Element {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            object: std::ptr::null_mut::<Node>(),
            index: std::ptr::null_mut::<Node>(),
            value: std::ptr::null_mut::<Node>(),
            representation: machine_representation::kNone,
        }
    }

    #[inline]
    pub unsafe fn new_Node_ptr(
        object: *mut Node,
        index: *mut Node,
        value: *mut Node,
        representation: MachineRepresentation,
    ) -> Self {
        Self { object, index, value, representation }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadElimination_FieldInfo {
    pub value: *mut Node,
    pub representation: MachineRepresentation,
    pub name: MaybeHandle<Name>,
    pub const_field_info: ConstFieldInfo,
}

impl LoadElimination_FieldInfo {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            value: std::ptr::null_mut::<Node>(),
            representation: machine_representation::kNone,
            name: MaybeHandle::<Name>::new(),
            const_field_info: ConstFieldInfo::new(),
        }
    }

    #[inline]
    pub unsafe fn new_Node_ptr(
        value: *mut Node,
        representation: MachineRepresentation,
        name: MaybeHandle<Name>,
        const_field_info: ConstFieldInfo,
    ) -> Self {
        Self { value, representation, name, const_field_info }
    }

    #[inline]
    pub unsafe fn op_eq(this: *const Self, other: *const Self) -> bool {
        (*this).value == (*other).value
            && (*this).representation == (*other).representation
            && (*this).name.base.address() == (*other).name.base.address()
            && op_eq_ConstFieldInfo_ref(&raw const (*this).const_field_info, &raw const (*other).const_field_info)
    }

    #[inline]
    pub unsafe fn op_ne(this: *const Self, other: *const Self) -> bool { !Self::op_eq(this, other) }
}

/// Abstract state to approximate the current state of a certain field along
/// the effect paths through the graph.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadElimination_AbstractField {
    pub info_for_node_: internal_ZoneMap_Node_ptr_FieldInfo_80d7f,
}

impl LoadElimination_AbstractField {
    #[inline]
    pub unsafe fn ctor_AbstractField_ref(this: *mut Self, p1: *const Self) {
        internal_ZoneMap_Node_ptr_FieldInfo_80d7f::ctor_ZoneMap_Node_ptr_FieldInfo_ref(
            &raw mut (*this).info_for_node_,
            &raw const (*p1).info_for_node_,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        internal_ZoneMap_Node_ptr_FieldInfo_80d7f::ctor(&raw mut (*this).info_for_node_, zone);
    }

    #[inline]
    pub unsafe fn ctor_Node_ptr(
        this: *mut Self,
        object: *mut Node,
        mut info: LoadElimination_FieldInfo,
        zone: *mut Zone,
    ) {
        internal_ZoneMap_Node_ptr_FieldInfo_80d7f::ctor(&raw mut (*this).info_for_node_, zone);
        map_Node_ptr_06b6::insert_pair_Node_ptr_FieldInfo_0(
            &raw mut (*this).info_for_node_.base,
            &mut __Cr_make_pair_T_T_525_01d95::<*mut Node, LoadElimination_FieldInfo>(object, &raw mut info),
        );
    }

    #[inline]
    pub unsafe fn Extend(
        this: *const Self,
        object: *mut Node,
        info: LoadElimination_FieldInfo,
        zone: *mut Zone,
        current_field_count: i32,
    ) -> *const Self {
        let that = Zone::New_AbstractField_AbstractField_ref(zone, this);
        if (current_field_count >= LoadElimination::kMaxTrackedFields
            && map_Node_ptr_06b6::size(&raw const (*that).info_for_node_.base) > 0)
            || map_Node_ptr_06b6::size(&raw const (*that).info_for_node_.base) >= LoadElimination::kMaxTrackedObjects
        {
            // We are tracking too many objects, which leads to bad performance.
            // Delete one to avoid the map from becoming bigger.
            map_Node_ptr_06b6::erase(
                &raw mut (*that).info_for_node_.base,
                map_Node_ptr_06b6::begin(&raw mut (*that).info_for_node_.base),
            );
            if (*v8_flags.p()).trace_turbo_bailouts.to_bool() {
                op_shl_char_traits_i8_i8_ptr(
                    cout.p(),
                    c"Bailing out in Load Elimination because of kMaxTrackedFields or kMaxTrackedObjects\n".as_ptr(),
                );
            }
        }
        *map_Node_ptr_06b6::__Cr_op_index_Node_ptr_ref_b5a1c(&raw mut (*that).info_for_node_.base, &raw const object) =
            info;
        that
    }

    #[inline]
    pub unsafe fn Equals(this: *const Self, that: *const Self) -> bool {
        this == that
            || op_eq_Node_ptr_f5e4(&raw const (*this).info_for_node_.base, &raw const (*that).info_for_node_.base)
    }

    #[inline]
    pub unsafe fn Merge(this: *const Self, that: *const Self, zone: *mut Zone, count: *mut i32) -> *const Self {
        if Self::Equals(this, that) {
            return this;
        }
        let copy = Zone::New_AbstractField(zone, zone);
        let mut begin_1 = map_Node_ptr_06b6::begin_const(&raw const (*this).info_for_node_.base);
        let end_1 = map_Node_ptr_06b6::end_const(&raw const (*this).info_for_node_.base);
        while __Cr_op_ne_T_T_02a41::<*mut Node, LoadElimination_FieldInfo, __tree_node_f711>(begin_1, end_1) {
            'next: {
                let mut this_it =
                    *__map_const_iterator::<__tree_const_iterator_5906>::__Cr_op_deref_const_ff0ab(&raw const begin_1);
                let this_object = this_it.first;
                let this_second = this_it.second;
                if Node::IsDead(this_object) {
                    break 'next;
                }
                let that_it = map_Node_ptr_06b6::find_Node_ptr_ref(
                    &raw const (*that).info_for_node_.base,
                    &raw const this_object,
                );
                if __Cr_op_ne_T_T_02a41::<*mut Node, LoadElimination_FieldInfo, __tree_node_f711>(
                    that_it,
                    map_Node_ptr_06b6::end_const(&raw const (*that).info_for_node_.base),
                ) && LoadElimination_FieldInfo::op_eq(
                    &raw const (*__map_const_iterator::<__tree_const_iterator_5906>::__Cr_op_arrow_const_d574b(
                        &raw const that_it,
                    ))
                    .second,
                    &raw const this_second,
                ) {
                    map_Node_ptr_06b6::insert_c0f0(&raw mut (*copy).info_for_node_.base, &raw mut this_it);
                    *count = (*count).wrapping_add(1);
                }
            }
            __map_const_iterator::<__tree_const_iterator_5906>::op_inc(&raw mut begin_1);
        }
        copy
    }

    #[inline]
    pub unsafe fn count(this: *const Self) -> i32 {
        map_Node_ptr_06b6::size(&raw const (*this).info_for_node_.base) as i32
    }
}

impl LoadElimination {
    pub const kMaxTrackedFieldsPerObject: usize = 32;

    pub const kMaxTrackedObjects: usize = 100;

    pub const kMaxTrackedFields: i32 = 300;
}

/// Abstract state to approximate the current map of an object along the
/// effect paths through the graph.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadElimination_AbstractMaps {
    pub info_for_node_: ZoneMap_Node_ptr_ZoneCompactSet_MapRef,
}

impl LoadElimination_AbstractMaps {
    #[inline]
    pub unsafe fn ctor_AbstractMaps_ref(this: *mut Self, p1: *const Self) {
        ZoneMap_Node_ptr_ZoneCompactSet_MapRef::ctor_ZoneMap_Node_ptr_ZoneCompactSet_MapRef_ref(
            &raw mut (*this).info_for_node_,
            &raw const (*p1).info_for_node_,
        );
    }

    #[inline]
    pub unsafe fn Equals(this: *const Self, that: *const Self) -> bool {
        this == that
            || op_eq_Node_ptr_630d(&raw const (*this).info_for_node_.base, &raw const (*that).info_for_node_.base)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadElimination_IndexRange {
    pub begin_: i32,
    pub end_: i32,
}

impl LoadElimination_IndexRange {
    #[inline]
    pub unsafe fn new_i32(begin: i32, size: i32) -> Self {
        let mut this = Self { begin_: begin, end_: begin.wrapping_add(size) };
        if this.end_ > LoadElimination::kMaxTrackedFieldsPerObject as i32 {
            if (*v8_flags.p()).trace_turbo_bailouts.to_bool() {
                op_shl_char_traits_i8_i8_ptr(
                    cout.p(),
                    c"Bailing out in Load Elimination because of kMaxTrackedFieldsPerObject\n".as_ptr(),
                );
            }
            this = Self::Invalid();
        }
        this
    }

    #[inline]
    pub unsafe fn Invalid() -> Self { Self::new() }

    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool { self.begin_ == other.begin_ && self.end_ == other.end_ }

    #[inline]
    pub unsafe fn op_ne(self, other: Self) -> bool { !self.op_eq(other) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadElimination_IndexRange_Iterator_ {
    pub i: i32,
}

impl LoadElimination_IndexRange_Iterator_ {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> i32 { (*this).i }

    #[inline]
    pub unsafe fn op_inc(this: *mut Self) { (*this).i = (*this).i.wrapping_add(1); }

    #[inline]
    pub unsafe fn op_ne(this: *mut Self, other: Self) -> bool { (*this).i != other.i }
}

impl LoadElimination_IndexRange {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> LoadElimination_IndexRange_Iterator_ {
        LoadElimination_IndexRange_Iterator_ { i: (*this).begin_ }
    }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> LoadElimination_IndexRange_Iterator_ {
        LoadElimination_IndexRange_Iterator_ { i: (*this).end_ }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { begin_: -1, end_: -1 } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadElimination_AbstractState {
    pub elements_: *const LoadElimination_AbstractElements,
    pub fields_: __Cr_array_b7f31<*const LoadElimination_AbstractField, 32>,
    pub const_fields_: __Cr_array_b7f31<*const LoadElimination_AbstractField, 32>,
    pub maps_: *const LoadElimination_AbstractMaps,
    pub const_fields_count_: i32,
    /// Note that fields_count_ includes both const_fields and non-const fields.
    /// To get the number of non-const fields, use `fields_count_ -
    /// const_fields_count_`.
    pub fields_count_: i32,
}

impl LoadElimination_AbstractState {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).elements_ = std::ptr::null::<LoadElimination_AbstractElements>();
        (*this).fields_ = __Cr_array_b7f31::<*const LoadElimination_AbstractField, 32> {
            __elems_: [std::ptr::null::<LoadElimination_AbstractField>(); 32],
        };
        (*this).const_fields_ = __Cr_array_b7f31::<*const LoadElimination_AbstractField, 32> {
            __elems_: [std::ptr::null::<LoadElimination_AbstractField>(); 32],
        };
        (*this).maps_ = std::ptr::null::<LoadElimination_AbstractMaps>();
        (*this).const_fields_count_ = 0;
        (*this).fields_count_ = 0;
    }

    #[inline]
    pub unsafe fn empty_state() -> *const Self { LoadElimination_AbstractState_empty_state_.p() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadElimination_AbstractStateForEffectNodes {
    pub info_for_node_: ZoneVector<*const LoadElimination_AbstractState>,
}

impl LoadElimination_AbstractStateForEffectNodes {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        Self { info_for_node_: ZoneVector::<*const LoadElimination_AbstractState>::new(zone) }
    }

    #[inline]
    pub unsafe fn zone(this: *const Self) -> *mut Zone {
        ZoneVector::<*const LoadElimination_AbstractState>::zone(&raw const (*this).info_for_node_)
    }
}

impl LoadElimination {
    #[inline]
    pub unsafe fn empty_state() -> *const LoadElimination_AbstractState { LoadElimination_AbstractState::empty_state() }

    #[inline]
    pub unsafe fn jsgraph(this: *const Self) -> *mut JSGraph { (*this).jsgraph_ }

    #[inline]
    pub unsafe fn broker(this: *const Self) -> *mut JSHeapBroker { (*this).broker_ }

    #[inline]
    pub unsafe fn zone(this: *const Self) -> *mut Zone {
        LoadElimination_AbstractStateForEffectNodes::zone(&raw const (*this).node_states_)
    }
}
