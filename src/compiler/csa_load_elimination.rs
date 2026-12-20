// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/csa-load-elimination.cc, src/compiler/csa-load-elimination.h

use crate::lib::queue::queue_Node_ptr;
use crate::lib::unordered_set::unordered_set_Node_ptr;
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::machine_type::{
    ElementSizeInBytes, IsAnyTagged, IsIntegral, MachineReprToString, MachineRepresentation, MachineType,
    kMaximumReprSizeInBytes, machine_representation,
};
use crate::src::compiler::common_operator::CommonOperatorBuilder;
use crate::src::compiler::graph_reducer::{AdvancedReducer, AdvancedReducer_Editor, Reducer, Reduction};
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::machine_graph::MachineGraph;
use crate::src::compiler::machine_operator::MachineOperatorBuilder;
use crate::src::compiler::node::Node;
use crate::src::compiler::node_aux_data::NodeAuxData;
use crate::src::compiler::node_matchers::{ExternalReferenceMatcher, IntMatcher, ValueMatcher};
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcode;
use crate::src::compiler::operator::Operator;
use crate::src::compiler::persistent_map::{
    PersistentMap_Node_ptr_FieldInfo_iterator, PersistentMap_Node_ptr_aaa8, PersistentMap_Node_ptr_aaa8_iterator,
    PersistentMap_u32_289a, PersistentMap_u32_289a_iterator, compiler_PersistentMap_7e2e3,
};
use crate::src::compiler::simplified_operator::{ObjectAccess, ObjectAccessOf};
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::v8_flags;
use crate::src::utils::utils::PrintF;
use crate::src::zone::zone::Zone;

impl CsaLoadElimination {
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
                        NodeAuxData::<*const CsaLoadElimination_AbstractState>::compiler_Get_Node_ptr_const_0fbe5(
                            &raw const (*this).node_states_,
                            effect,
                        );
                    if !state.is_null() {
                        PrintF(
                            c"  state[%i]: #%d:%s\n".as_ptr(),
                            rt::va!(i, Node::id(effect), Operator::mnemonic(Node::op(effect))),
                        );
                        CsaLoadElimination_HalfState::Print(&raw const (*state).mutable_state);
                        CsaLoadElimination_HalfState::Print(&raw const (*state).immutable_state);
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
            IrOpcode::kLoadFromObject | IrOpcode::kLoadImmutableFromObject => {
                Self::ReduceLoadFromObject(this, node, ObjectAccessOf(Node::op(node)))
            }
            IrOpcode::kStoreToObject | IrOpcode::kInitializeImmutableInObject => {
                Self::ReduceStoreToObject(this, node, ObjectAccessOf(Node::op(node)))
            }
            IrOpcode::kDebugBreak | IrOpcode::kAbortCSADcheck => {
                // Avoid changing optimizations in the presence of debug instructions.
                Self::PropagateInputState(this, node)
            }
            IrOpcode::kCall => Self::ReduceCall(this, node),
            IrOpcode::kEffectPhi => Self::ReduceEffectPhi(this, node),
            IrOpcode::kDead => Reducer::NoChange(),
            IrOpcode::kStart => Self::ReduceStart(this, node),
            _ => Self::ReduceOtherNode(this, node),
        }
    }
}

pub unsafe fn Subsumes(from: MachineRepresentation, to: MachineRepresentation) -> bool {
    if from == to {
        return true;
    }
    if IsAnyTagged(from) {
        return IsAnyTagged(to);
    }
    if IsIntegral(from) {
        return IsIntegral(to) && ElementSizeInBytes(from) >= ElementSizeInBytes(to);
    }
    false
}

pub unsafe fn IsConstantObject(object: *mut Node) -> bool {
    Node::opcode(object) == IrOpcode::kParameter
        || Node::opcode(object) == IrOpcode::kLoadImmutable
        || NodeProperties::IsConstant(object)
}

pub unsafe fn IsFreshObject(object: *mut Node) -> bool {
    Node::opcode(object) == IrOpcode::kAllocate || Node::opcode(object) == IrOpcode::kAllocateRaw
}

impl CsaLoadElimination_HalfState {
    pub unsafe fn IntersectWith_u32(to: *mut PersistentMap_u32_289a, from: *const PersistentMap_u32_289a) {
        let empty_info = CsaLoadElimination_FieldInfo::new();
        let mut begin_1 = PersistentMap_u32_289a::compiler_begin_const_6279d(to);
        let end_1 = PersistentMap_u32_289a::end(to);
        while PersistentMap_u32_289a_iterator::compiler_op_ne_iterator_ref_const_73452(
            &raw const begin_1,
            &raw const end_1,
        ) {
            let to_map = PersistentMap_u32_289a_iterator::compiler_op_deref_const_91d5d(&raw const begin_1);
            let mut to_map_copy = to_map.second;
            let key = to_map.first;
            let current_map = *PersistentMap_u32_289a::Get_u32_ref(from, &raw const key);
            let mut begin_2 =
                compiler_PersistentMap_7e2e3::<*mut Node, CsaLoadElimination_FieldInfo>::compiler_begin_const_ca302(
                    &raw const to_map.second,
                );
            let end_2 =
                compiler_PersistentMap_7e2e3::<*mut Node, CsaLoadElimination_FieldInfo>::end(&raw const to_map.second);
            while PersistentMap_Node_ptr_FieldInfo_iterator::compiler_op_ne_iterator_ref_const_75a25(
                &raw const begin_2,
                &raw const end_2,
            ) {
                let info = PersistentMap_Node_ptr_FieldInfo_iterator::compiler_op_deref_const_91d5d(&raw const begin_2);
                if (*compiler_PersistentMap_7e2e3::<*mut Node, CsaLoadElimination_FieldInfo>::Get_Node_ptr_ref(
                    &raw const current_map,
                    &raw const info.first,
                ))
                .op_ne(info.second)
                {
                    compiler_PersistentMap_7e2e3::<*mut Node, CsaLoadElimination_FieldInfo>::Set_Node_ptr_FieldInfo(
                        &raw mut to_map_copy,
                        info.first,
                        empty_info,
                    );
                }
                PersistentMap_Node_ptr_FieldInfo_iterator::compiler_op_inc_2147d(&raw mut begin_2);
            }
            PersistentMap_u32_289a::Set_u32(to, key, to_map_copy);
            PersistentMap_u32_289a_iterator::compiler_op_inc_4c929(&raw mut begin_1);
        }
    }

    pub unsafe fn IntersectWith_Node_ptr(
        to: *mut PersistentMap_Node_ptr_aaa8,
        from: *const PersistentMap_Node_ptr_aaa8,
    ) {
        let empty_info = CsaLoadElimination_FieldInfo::new();
        let mut begin_1 = PersistentMap_Node_ptr_aaa8::compiler_begin_const_6279d(to);
        let end_1 = PersistentMap_Node_ptr_aaa8::end(to);
        while PersistentMap_Node_ptr_aaa8_iterator::compiler_op_ne_iterator_ref_const_75a25(
            &raw const begin_1,
            &raw const end_1,
        ) {
            let to_map = PersistentMap_Node_ptr_aaa8_iterator::compiler_op_deref_const_91d5d(&raw const begin_1);
            let mut to_map_copy = to_map.second;
            let key = to_map.first;
            let current_map = *PersistentMap_Node_ptr_aaa8::Get_Node_ptr_ref(from, &raw const key);
            let mut begin_2 =
                compiler_PersistentMap_7e2e3::<*mut Node, CsaLoadElimination_FieldInfo>::compiler_begin_const_ca302(
                    &raw const to_map.second,
                );
            let end_2 =
                compiler_PersistentMap_7e2e3::<*mut Node, CsaLoadElimination_FieldInfo>::end(&raw const to_map.second);
            while PersistentMap_Node_ptr_FieldInfo_iterator::compiler_op_ne_iterator_ref_const_75a25(
                &raw const begin_2,
                &raw const end_2,
            ) {
                let info = PersistentMap_Node_ptr_FieldInfo_iterator::compiler_op_deref_const_91d5d(&raw const begin_2);
                if (*compiler_PersistentMap_7e2e3::<*mut Node, CsaLoadElimination_FieldInfo>::Get_Node_ptr_ref(
                    &raw const current_map,
                    &raw const info.first,
                ))
                .op_ne(info.second)
                {
                    compiler_PersistentMap_7e2e3::<*mut Node, CsaLoadElimination_FieldInfo>::Set_Node_ptr_FieldInfo(
                        &raw mut to_map_copy,
                        info.first,
                        empty_info,
                    );
                }
                PersistentMap_Node_ptr_FieldInfo_iterator::compiler_op_inc_2147d(&raw mut begin_2);
            }
            PersistentMap_Node_ptr_aaa8::Set_Node_ptr_PersistentMap_Node_ptr_FieldInfo(to, key, to_map_copy);
            PersistentMap_Node_ptr_aaa8_iterator::compiler_op_inc_4c929(&raw mut begin_1);
        }
    }

    pub unsafe fn IntersectWith(this: *mut Self, that: *const Self) {
        Self::IntersectWith_u32(&raw mut (*this).fresh_entries_, &raw const (*that).fresh_entries_);
        Self::IntersectWith_u32(&raw mut (*this).constant_entries_, &raw const (*that).constant_entries_);
        Self::IntersectWith_u32(&raw mut (*this).arbitrary_entries_, &raw const (*that).arbitrary_entries_);
        Self::IntersectWith_Node_ptr(
            &raw mut (*this).fresh_unknown_entries_,
            &raw const (*that).fresh_unknown_entries_,
        );
        Self::IntersectWith_Node_ptr(
            &raw mut (*this).constant_unknown_entries_,
            &raw const (*that).constant_unknown_entries_,
        );
        Self::IntersectWith_Node_ptr(
            &raw mut (*this).arbitrary_unknown_entries_,
            &raw const (*that).arbitrary_unknown_entries_,
        );
    }

    pub unsafe fn KillField(
        this: *const Self,
        object: *mut Node,
        offset: *mut Node,
        repr: MachineRepresentation,
    ) -> *const Self {
        let result = Zone::internal_New_T_102_d0c89::<Self>((*this).zone_, this);
        let empty_unknown = PersistentMap_Node_ptr_aaa8::new(
            (*this).zone_,
            compiler_PersistentMap_7e2e3::<*mut Node, CsaLoadElimination_FieldInfo>::new(
                (*this).zone_,
                CsaLoadElimination_FieldInfo::new(),
            ),
        );
        let m = IntMatcher::<isize, 28>::compiler_new_Node_ptr_407c1(offset);
        if ValueMatcher::<isize, 28>::compiler_HasResolvedValue_const_eb855(&raw const m.base) {
            let num_offset = *ValueMatcher::<isize, 28>::compiler_ResolvedValue_const_3004d(&raw const m.base) as u32;
            if IsFreshObject(object) {
                // May alias with:
                // - The same object/offset
                // - Arbitrary objects with the same offset
                // - The same object, unkwown offset
                // - Arbitrary objects with unkwown offset
                Self::KillOffsetInFresh(result, object, num_offset, repr);
                Self::KillOffset(&raw mut (*result).arbitrary_entries_, num_offset, repr, (*this).zone_);
                PersistentMap_Node_ptr_aaa8::Set_Node_ptr_PersistentMap_Node_ptr_FieldInfo(
                    &raw mut (*result).fresh_unknown_entries_,
                    object,
                    compiler_PersistentMap_7e2e3::<*mut Node, CsaLoadElimination_FieldInfo>::new(
                        (*this).zone_,
                        CsaLoadElimination_FieldInfo::new(),
                    ),
                );
                (*result).arbitrary_unknown_entries_ = empty_unknown;
            } else if IsConstantObject(object) {
                // May alias with:
                // - Constant/arbitrary objects with the same offset
                // - Constant/arbitrary objects with unkwown offset
                Self::KillOffset(&raw mut (*result).constant_entries_, num_offset, repr, (*this).zone_);
                Self::KillOffset(&raw mut (*result).arbitrary_entries_, num_offset, repr, (*this).zone_);
                (*result).constant_unknown_entries_ = empty_unknown;
                (*result).arbitrary_unknown_entries_ = empty_unknown;
            } else {
                // May alias with:
                // - Any object with the same or unknown offset
                Self::KillOffset(&raw mut (*result).fresh_entries_, num_offset, repr, (*this).zone_);
                Self::KillOffset(&raw mut (*result).constant_entries_, num_offset, repr, (*this).zone_);
                Self::KillOffset(&raw mut (*result).arbitrary_entries_, num_offset, repr, (*this).zone_);
                (*result).fresh_unknown_entries_ = empty_unknown;
                (*result).constant_unknown_entries_ = empty_unknown;
                (*result).arbitrary_unknown_entries_ = empty_unknown;
            }
        } else {
            let empty_constant = PersistentMap_u32_289a::new(
                (*this).zone_,
                compiler_PersistentMap_7e2e3::<*mut Node, CsaLoadElimination_FieldInfo>::new(
                    (*this).zone_,
                    CsaLoadElimination_FieldInfo::new(),
                ),
            );
            if IsFreshObject(object) {
                // May alias with:
                // - The same object with any known/unknown offset
                // - Arbitrary objects with any known/unknown offset
                let mut begin_1 =
                    PersistentMap_u32_289a::compiler_begin_const_6279d(&raw const (*result).fresh_entries_);
                let end_1 = PersistentMap_u32_289a::end(&raw const (*result).fresh_entries_);
                while PersistentMap_u32_289a_iterator::compiler_op_ne_iterator_ref_const_73452(
                    &raw const begin_1,
                    &raw const end_1,
                ) {
                    let map = PersistentMap_u32_289a_iterator::compiler_op_deref_const_91d5d(&raw const begin_1);
                    // TODO(manoskouk): Consider adding a map from fresh objects to offsets
                    // to implement this efficiently.
                    let mut map_copy = map.second;
                    compiler_PersistentMap_7e2e3::<*mut Node, CsaLoadElimination_FieldInfo>::Set_Node_ptr_FieldInfo(
                        &raw mut map_copy,
                        object,
                        CsaLoadElimination_FieldInfo::new(),
                    );
                    PersistentMap_u32_289a::Set_u32(&raw mut (*result).fresh_entries_, map.first, map_copy);
                    PersistentMap_u32_289a_iterator::compiler_op_inc_4c929(&raw mut begin_1);
                }
                PersistentMap_Node_ptr_aaa8::Set_Node_ptr_PersistentMap_Node_ptr_FieldInfo(
                    &raw mut (*result).fresh_unknown_entries_,
                    object,
                    compiler_PersistentMap_7e2e3::<*mut Node, CsaLoadElimination_FieldInfo>::new(
                        (*this).zone_,
                        CsaLoadElimination_FieldInfo::new(),
                    ),
                );
                (*result).arbitrary_entries_ = empty_constant;
                (*result).arbitrary_unknown_entries_ = empty_unknown;
            } else if IsConstantObject(object) {
                // May alias with:
                // - Constant/arbitrary objects with the any known/unknown offset
                (*result).constant_entries_ = empty_constant;
                (*result).constant_unknown_entries_ = empty_unknown;
                (*result).arbitrary_entries_ = empty_constant;
                (*result).arbitrary_unknown_entries_ = empty_unknown;
            } else {
                // May alias with anything. Clear the state.
                return Zone::New_HalfState((*this).zone_, (*this).zone_);
            }
        }
        result
    }

    pub unsafe fn AddField(
        this: *const Self,
        object: *mut Node,
        offset: *mut Node,
        value: *mut Node,
        repr: MachineRepresentation,
    ) -> *const Self {
        let new_state = Zone::internal_New_T_102_d0c89::<Self>((*this).zone_, this);
        let m = IntMatcher::<isize, 28>::compiler_new_Node_ptr_407c1(offset);
        if ValueMatcher::<isize, 28>::compiler_HasResolvedValue_const_eb855(&raw const m.base) {
            let offset_num = *ValueMatcher::<isize, 28>::compiler_ResolvedValue_const_3004d(&raw const m.base) as u32;
            let infos: *mut PersistentMap_u32_289a = if IsFreshObject(object) {
                &raw mut (*new_state).fresh_entries_
            } else if IsConstantObject(object) {
                &raw mut (*new_state).constant_entries_
            } else {
                &raw mut (*new_state).arbitrary_entries_
            };
            Self::Update_u32(infos, offset_num, object, CsaLoadElimination_FieldInfo::new_Node_ptr(value, repr));
        } else {
            let infos: *mut PersistentMap_Node_ptr_aaa8 = if IsFreshObject(object) {
                &raw mut (*new_state).fresh_unknown_entries_
            } else if IsConstantObject(object) {
                &raw mut (*new_state).constant_unknown_entries_
            } else {
                &raw mut (*new_state).arbitrary_unknown_entries_
            };
            Self::Update_Node_ptr(infos, object, offset, CsaLoadElimination_FieldInfo::new_Node_ptr(value, repr));
        }
        new_state
    }

    pub unsafe fn Lookup(this: *const Self, object: *mut Node, offset: *mut Node) -> CsaLoadElimination_FieldInfo {
        let m = IntMatcher::<isize, 28>::compiler_new_Node_ptr_407c1(offset);
        if ValueMatcher::<isize, 28>::compiler_HasResolvedValue_const_eb855(&raw const m.base) {
            let num_offset = *ValueMatcher::<isize, 28>::compiler_ResolvedValue_const_3004d(&raw const m.base) as u32;
            let infos: *const PersistentMap_u32_289a = if IsFreshObject(object) {
                &raw const (*this).fresh_entries_
            } else if IsConstantObject(object) {
                &raw const (*this).constant_entries_
            } else {
                &raw const (*this).arbitrary_entries_
            };
            *compiler_PersistentMap_7e2e3::<*mut Node, CsaLoadElimination_FieldInfo>::Get_Node_ptr_ref(
                PersistentMap_u32_289a::Get_u32_ref(infos, &raw const num_offset),
                &raw const object,
            )
        } else {
            let infos: *const PersistentMap_Node_ptr_aaa8 = if IsFreshObject(object) {
                &raw const (*this).fresh_unknown_entries_
            } else if IsConstantObject(object) {
                &raw const (*this).constant_unknown_entries_
            } else {
                &raw const (*this).arbitrary_unknown_entries_
            };
            *compiler_PersistentMap_7e2e3::<*mut Node, CsaLoadElimination_FieldInfo>::Get_Node_ptr_ref(
                PersistentMap_Node_ptr_aaa8::Get_Node_ptr_ref(infos, &raw const object),
                &raw const offset,
            )
        }
    }

    /// Kill all elements in {infos} which may alias with offset.
    /// static
    /// Kill all elements in {infos} that overlap with an element with {offset} and
    /// size {ElementSizeInBytes(repr)}.
    pub unsafe fn KillOffset(
        infos: *mut PersistentMap_u32_289a,
        offset: u32,
        repr: MachineRepresentation,
        zone: *mut Zone,
    ) {
        // All elements in the range [{offset}, {offset + ElementSizeInBytes(repr)})
        // are in the killed range. We do not need to traverse the inner maps, we can
        // just clear them.
        let mut i: i32 = 0;
        while i < ElementSizeInBytes(repr) {
            PersistentMap_u32_289a::Set_u32(
                infos,
                offset.wrapping_add(i as u32),
                compiler_PersistentMap_7e2e3::<*mut Node, CsaLoadElimination_FieldInfo>::new(
                    zone,
                    CsaLoadElimination_FieldInfo::new(),
                ),
            );
            i = i.wrapping_add(1);
        }
        // Now we have to remove all elements in earlier offsets that overlap with an
        // element in {offset}.
        // The earliest offset that may overlap with {offset} is
        // {kMaximumReprSizeInBytes - 1} before.
        let initial_offset: u32 = if offset >= (kMaximumReprSizeInBytes - 1) as u32 {
            offset.wrapping_sub((kMaximumReprSizeInBytes - 1) as u32)
        } else {
            0
        };
        // For all offsets from {initial_offset} to {offset}, we traverse the
        // respective inner map, and reset all elements that are large enough to
        // overlap with {offset}.
        let mut i = initial_offset;
        while i < offset {
            let mut map_copy = *PersistentMap_u32_289a::Get_u32_ref(infos, &raw const i);
            let range_1 = PersistentMap_u32_289a::Get_u32_ref(infos, &raw const i);
            let mut begin_1 =
                compiler_PersistentMap_7e2e3::<*mut Node, CsaLoadElimination_FieldInfo>::compiler_begin_const_ca302(
                    range_1,
                );
            let end_1 = compiler_PersistentMap_7e2e3::<*mut Node, CsaLoadElimination_FieldInfo>::end(range_1);
            while PersistentMap_Node_ptr_FieldInfo_iterator::compiler_op_ne_iterator_ref_const_75a25(
                &raw const begin_1,
                &raw const end_1,
            ) {
                let info = PersistentMap_Node_ptr_FieldInfo_iterator::compiler_op_deref_const_91d5d(&raw const begin_1);
                if info.second.representation != machine_representation::kNone
                    && ElementSizeInBytes(info.second.representation) > offset.wrapping_sub(i) as i32
                {
                    compiler_PersistentMap_7e2e3::<*mut Node, CsaLoadElimination_FieldInfo>::Set_Node_ptr_FieldInfo(
                        &raw mut map_copy,
                        info.first,
                        CsaLoadElimination_FieldInfo::new(),
                    );
                }
                PersistentMap_Node_ptr_FieldInfo_iterator::compiler_op_inc_2147d(&raw mut begin_1);
            }
            PersistentMap_u32_289a::Set_u32(infos, i, map_copy);
            i = i.wrapping_add(1);
        }
    }

    pub unsafe fn KillOffsetInFresh(this: *mut Self, object: *mut Node, offset: u32, repr: MachineRepresentation) {
        let mut i: i32 = 0;
        while i < ElementSizeInBytes(repr) {
            Self::Update_u32(
                &raw mut (*this).fresh_entries_,
                offset.wrapping_add(i as u32),
                object,
                CsaLoadElimination_FieldInfo::new(),
            );
            i = i.wrapping_add(1);
        }
        let initial_offset: u32 = if offset >= (kMaximumReprSizeInBytes - 1) as u32 {
            offset.wrapping_sub((kMaximumReprSizeInBytes - 1) as u32)
        } else {
            0
        };
        let mut i = initial_offset;
        while i < offset {
            let info = compiler_PersistentMap_7e2e3::<*mut Node, CsaLoadElimination_FieldInfo>::Get_Node_ptr_ref(
                PersistentMap_u32_289a::Get_u32_ref(&raw const (*this).fresh_entries_, &raw const i),
                &raw const object,
            );
            if (*info).representation != machine_representation::kNone
                && ElementSizeInBytes((*info).representation) > offset.wrapping_sub(i) as i32
            {
                Self::Update_u32(&raw mut (*this).fresh_entries_, i, object, CsaLoadElimination_FieldInfo::new());
            }
            i = i.wrapping_add(1);
        }
    }

    pub unsafe fn Print_PersistentMap_u32_289a_ref(infos: *const PersistentMap_u32_289a) {
        let mut begin_1 = PersistentMap_u32_289a::compiler_begin_const_6279d(infos);
        let end_1 = PersistentMap_u32_289a::end(infos);
        while PersistentMap_u32_289a_iterator::compiler_op_ne_iterator_ref_const_73452(
            &raw const begin_1,
            &raw const end_1,
        ) {
            let outer_entry = PersistentMap_u32_289a_iterator::compiler_op_deref_const_91d5d(&raw const begin_1);
            let mut begin_2 =
                compiler_PersistentMap_7e2e3::<*mut Node, CsaLoadElimination_FieldInfo>::compiler_begin_const_ca302(
                    &raw const outer_entry.second,
                );
            let end_2 = compiler_PersistentMap_7e2e3::<*mut Node, CsaLoadElimination_FieldInfo>::end(
                &raw const outer_entry.second,
            );
            while PersistentMap_Node_ptr_FieldInfo_iterator::compiler_op_ne_iterator_ref_const_75a25(
                &raw const begin_2,
                &raw const end_2,
            ) {
                let inner_entry =
                    PersistentMap_Node_ptr_FieldInfo_iterator::compiler_op_deref_const_91d5d(&raw const begin_2);
                let object = inner_entry.first;
                let offset = outer_entry.first;
                let info = inner_entry.second;
                PrintF(
                    c"    #%d:%s+(%d) -> #%d:%s [repr=%s]\n".as_ptr(),
                    rt::va!(
                        Node::id(object),
                        Operator::mnemonic(Node::op(object)),
                        offset,
                        Node::id(info.value),
                        Operator::mnemonic(Node::op(info.value)),
                        MachineReprToString(info.representation)
                    ),
                );
                PersistentMap_Node_ptr_FieldInfo_iterator::compiler_op_inc_2147d(&raw mut begin_2);
            }
            PersistentMap_u32_289a_iterator::compiler_op_inc_4c929(&raw mut begin_1);
        }
    }

    pub unsafe fn Print_PersistentMap_Node_ptr_aaa8_ref(infos: *const PersistentMap_Node_ptr_aaa8) {
        let mut begin_1 = PersistentMap_Node_ptr_aaa8::compiler_begin_const_6279d(infos);
        let end_1 = PersistentMap_Node_ptr_aaa8::end(infos);
        while PersistentMap_Node_ptr_aaa8_iterator::compiler_op_ne_iterator_ref_const_75a25(
            &raw const begin_1,
            &raw const end_1,
        ) {
            let outer_entry = PersistentMap_Node_ptr_aaa8_iterator::compiler_op_deref_const_91d5d(&raw const begin_1);
            let mut begin_2 =
                compiler_PersistentMap_7e2e3::<*mut Node, CsaLoadElimination_FieldInfo>::compiler_begin_const_ca302(
                    &raw const outer_entry.second,
                );
            let end_2 = compiler_PersistentMap_7e2e3::<*mut Node, CsaLoadElimination_FieldInfo>::end(
                &raw const outer_entry.second,
            );
            while PersistentMap_Node_ptr_FieldInfo_iterator::compiler_op_ne_iterator_ref_const_75a25(
                &raw const begin_2,
                &raw const end_2,
            ) {
                let inner_entry =
                    PersistentMap_Node_ptr_FieldInfo_iterator::compiler_op_deref_const_91d5d(&raw const begin_2);
                let object = outer_entry.first;
                let offset = inner_entry.first;
                let info = inner_entry.second;
                PrintF(
                    c"    #%d:%s+#%d:%s -> #%d:%s [repr=%s]\n".as_ptr(),
                    rt::va!(
                        Node::id(object),
                        Operator::mnemonic(Node::op(object)),
                        Node::id(offset),
                        Operator::mnemonic(Node::op(offset)),
                        Node::id(info.value),
                        Operator::mnemonic(Node::op(info.value)),
                        MachineReprToString(info.representation)
                    ),
                );
                PersistentMap_Node_ptr_FieldInfo_iterator::compiler_op_inc_2147d(&raw mut begin_2);
            }
            PersistentMap_Node_ptr_aaa8_iterator::compiler_op_inc_4c929(&raw mut begin_1);
        }
    }

    pub unsafe fn Print(this: *const Self) {
        Self::Print_PersistentMap_u32_289a_ref(&raw const (*this).fresh_entries_);
        Self::Print_PersistentMap_u32_289a_ref(&raw const (*this).constant_entries_);
        Self::Print_PersistentMap_u32_289a_ref(&raw const (*this).arbitrary_entries_);
        Self::Print_PersistentMap_Node_ptr_aaa8_ref(&raw const (*this).fresh_unknown_entries_);
        Self::Print_PersistentMap_Node_ptr_aaa8_ref(&raw const (*this).constant_unknown_entries_);
        Self::Print_PersistentMap_Node_ptr_aaa8_ref(&raw const (*this).arbitrary_unknown_entries_);
    }
}

impl CsaLoadElimination {
    /// We may encounter a mutable/immutable inconsistency if the same field offset
    /// is loaded/stored from the same object both as mutable and immutable. This can
    /// only happen in code where the object has been cast to two different
    /// incompatible types, i.e. in unreachable code. For safety, we introduce an
    /// Unreachable node before the load/store.
    pub unsafe fn AssertUnreachable(this: *mut Self, node: *mut Node) -> Reduction {
        let effect = NodeProperties::GetEffectInput(node, 0);
        let control = NodeProperties::GetControlInput(node, 0);
        let unreachable = TFGraph::NewNode_Node_ptr_Node_ptr(
            Self::graph(this),
            CommonOperatorBuilder::Unreachable(MachineGraph::common(Self::jsgraph(this) as *const MachineGraph)),
            effect,
            control,
        );
        AdvancedReducer::Replace(unreachable)
    }

    pub unsafe fn ReduceLoadFromObject(this: *mut Self, node: *mut Node, access: *const ObjectAccess) -> Reduction {
        let object = NodeProperties::GetValueInput(node, 0);
        let offset = NodeProperties::GetValueInput(node, 1);
        let effect = NodeProperties::GetEffectInput(node, 0);
        let state = NodeAuxData::<*const CsaLoadElimination_AbstractState>::compiler_Get_Node_ptr_const_0fbe5(
            &raw const (*this).node_states_,
            effect,
        );
        if state.is_null() {
            return Reducer::NoChange();
        }
        let is_mutable = Node::opcode(node) == IrOpcode::kLoadFromObject;
        // We can only find the field in the wrong half-state in unreachable code.
        if !CsaLoadElimination_HalfState::Lookup(
            if is_mutable { &raw const (*state).immutable_state } else { &raw const (*state).mutable_state },
            object,
            offset,
        )
        .IsEmpty()
        {
            let control = NodeProperties::GetControlInput(node, 0);
            let unreachable = TFGraph::NewNode_Node_ptr_Node_ptr(
                Self::graph(this),
                CommonOperatorBuilder::Unreachable(MachineGraph::common(Self::jsgraph(this) as *const MachineGraph)),
                effect,
                control,
            );
            let rep = (*ObjectAccessOf(Node::op(node))).machine_type.representation();
            let dead_value = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                CommonOperatorBuilder::DeadValue(
                    MachineGraph::common(Self::jsgraph(this) as *const MachineGraph),
                    rep,
                    1,
                ),
                unreachable,
            );
            AdvancedReducer::ReplaceWithValue(this as *mut AdvancedReducer, node, dead_value, unreachable, control);
            Node::Kill(node);
            return AdvancedReducer::Replace(dead_value);
        }
        let mut half_state: *const CsaLoadElimination_HalfState =
            if is_mutable { &raw const (*state).mutable_state } else { &raw const (*state).immutable_state };
        let representation = (*access).machine_type.representation();
        let lookup_result = CsaLoadElimination_HalfState::Lookup(half_state, object, offset);
        if !lookup_result.IsEmpty() {
            // Make sure we don't reuse values that were recorded with a different
            // representation or resurrect dead {replacement} nodes.
            let from = lookup_result.representation;
            if Subsumes(from, representation) && !Node::IsDead(lookup_result.value) {
                let replacement = Self::TruncateAndExtend(this, lookup_result.value, from, (*access).machine_type);
                AdvancedReducer::ReplaceWithValue(
                    this as *mut AdvancedReducer,
                    node,
                    replacement,
                    effect,
                    std::ptr::null_mut::<Node>(),
                );
                // This might have opened an opportunity for escape analysis to eliminate
                // the object altogether.
                AdvancedReducer::Revisit(this as *mut AdvancedReducer, object);
                return AdvancedReducer::Replace(replacement);
            }
        }
        half_state = CsaLoadElimination_HalfState::AddField(half_state, object, offset, node, representation);
        let new_state = if is_mutable {
            Zone::internal_New_AbstractState_HalfState_HalfState_102_26abe(
                Self::zone(this),
                *half_state,
                (*state).immutable_state,
            )
        } else {
            Zone::internal_New_AbstractState_HalfState_HalfState_102_26abe(
                Self::zone(this),
                (*state).mutable_state,
                *half_state,
            )
        } as *const CsaLoadElimination_AbstractState;
        Self::UpdateState(this, node, new_state)
    }

    pub unsafe fn ReduceStoreToObject(this: *mut Self, node: *mut Node, access: *const ObjectAccess) -> Reduction {
        let object = NodeProperties::GetValueInput(node, 0);
        let offset = NodeProperties::GetValueInput(node, 1);
        let value = NodeProperties::GetValueInput(node, 2);
        let effect = NodeProperties::GetEffectInput(node, 0);
        let state = NodeAuxData::<*const CsaLoadElimination_AbstractState>::compiler_Get_Node_ptr_const_0fbe5(
            &raw const (*this).node_states_,
            effect,
        );
        if state.is_null() {
            return Reducer::NoChange();
        }
        let repr = (*access).machine_type.representation();
        if Node::opcode(node) == IrOpcode::kStoreToObject {
            // We can only find the field in the wrong half-state in unreachable code.
            if !CsaLoadElimination_HalfState::Lookup(&raw const (*state).immutable_state, object, offset).IsEmpty() {
                return Self::AssertUnreachable(this, node);
            }
            let mut mutable_state =
                CsaLoadElimination_HalfState::KillField(&raw const (*state).mutable_state, object, offset, repr);
            mutable_state = CsaLoadElimination_HalfState::AddField(mutable_state, object, offset, value, repr);
            let new_state = Zone::internal_New_AbstractState_HalfState_HalfState_102_26abe(
                Self::zone(this),
                *mutable_state,
                (*state).immutable_state,
            ) as *const CsaLoadElimination_AbstractState;
            Self::UpdateState(this, node, new_state)
        } else {
            // We can only find the field in the wrong half-state in unreachable code.
            if !CsaLoadElimination_HalfState::Lookup(&raw const (*state).mutable_state, object, offset).IsEmpty() {
                return Self::AssertUnreachable(this, node);
            }
            // We should not initialize the same immutable field twice.
            let immutable_state = CsaLoadElimination_HalfState::AddField(
                &raw const (*state).immutable_state,
                object,
                offset,
                value,
                repr,
            );
            let new_state = Zone::internal_New_AbstractState_HalfState_HalfState_102_26abe(
                Self::zone(this),
                (*state).mutable_state,
                *immutable_state,
            ) as *const CsaLoadElimination_AbstractState;
            Self::UpdateState(this, node, new_state)
        }
    }

    pub unsafe fn ReduceEffectPhi(this: *mut Self, node: *mut Node) -> Reduction {
        let effect0 = NodeProperties::GetEffectInput(node, 0);
        let control = NodeProperties::GetControlInput(node, 0);
        let state0 = NodeAuxData::<*const CsaLoadElimination_AbstractState>::compiler_Get_Node_ptr_const_0fbe5(
            &raw const (*this).node_states_,
            effect0,
        );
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
            if NodeAuxData::<*const CsaLoadElimination_AbstractState>::compiler_Get_Node_ptr_const_0fbe5(
                &raw const (*this).node_states_,
                effect,
            )
            .is_null()
            {
                return Reducer::NoChange();
            }
        }
        // Make a copy of the first input's state and intersect it with the state
        // from other inputs.
        // TODO(manoskouk): Consider computing phis for at least a subset of the
        // state.
        let state = Zone::internal_New_T_102_d0c89::<CsaLoadElimination_AbstractState>(Self::zone(this), state0);
        for i in 1..input_count {
            let input = NodeProperties::GetEffectInput(node, i);
            CsaLoadElimination_AbstractState::IntersectWith(
                state,
                NodeAuxData::<*const CsaLoadElimination_AbstractState>::compiler_Get_Node_ptr_const_0fbe5(
                    &raw const (*this).node_states_,
                    input,
                ),
            );
        }
        Self::UpdateState(this, node, state)
    }

    pub unsafe fn ReduceStart(this: *mut Self, node: *mut Node) -> Reduction {
        Self::UpdateState(this, node, Self::empty_state(this))
    }

    pub unsafe fn ReduceCall(this: *mut Self, node: *mut Node) -> Reduction {
        let value = NodeProperties::GetValueInput(node, 0);
        let m = ExternalReferenceMatcher::new(value);
        if ExternalReferenceMatcher::Is(&raw const m, &ExternalReference::check_object_type()) {
            return Self::PropagateInputState(this, node);
        }
        Self::ReduceOtherNode(this, node)
    }

    pub unsafe fn ReduceOtherNode(this: *mut Self, node: *mut Node) -> Reduction {
        if Operator::EffectInputCount(Node::op(node)) == 1 && Operator::EffectOutputCount(Node::op(node)) == 1 {
            let effect = NodeProperties::GetEffectInput(node, 0);
            let state = NodeAuxData::<*const CsaLoadElimination_AbstractState>::compiler_Get_Node_ptr_const_0fbe5(
                &raw const (*this).node_states_,
                effect,
            );
            // If we do not know anything about the predecessor, do not propagate just
            // yet because we will have to recompute anyway once we compute the
            // predecessor.
            if state.is_null() {
                return Reducer::NoChange();
            }
            // If this {node} has some uncontrolled side effects, set its state to
            // the immutable half-state of its input state, otherwise to its input
            // state.
            return Self::UpdateState(
                this,
                node,
                if Operator::HasProperty(Node::op(node), Operator::kNoWrite) {
                    state
                } else {
                    Zone::internal_New_AbstractState_HalfState_HalfState_102_26abe(
                        Self::zone(this),
                        {
                            rt::local!(v_1, CsaLoadElimination_HalfState);
                            CsaLoadElimination_HalfState::ctor(v_1, Self::zone(this));
                            *v_1
                        },
                        (*state).immutable_state,
                    )
                },
            );
        }
        Reducer::NoChange()
    }

    pub unsafe fn UpdateState(
        this: *mut Self,
        node: *mut Node,
        state: *const CsaLoadElimination_AbstractState,
    ) -> Reduction {
        let original = NodeAuxData::<*const CsaLoadElimination_AbstractState>::compiler_Get_Node_ptr_const_0fbe5(
            &raw const (*this).node_states_,
            node,
        );
        // Only signal that the {node} has Changed, if the information about {state}
        // has changed wrt. the {original}.
        if state != original {
            if original.is_null() || !CsaLoadElimination_AbstractState::Equals(state, original) {
                NodeAuxData::<*const CsaLoadElimination_AbstractState>::Set_Node_ptr_AbstractState_ptr_ref(
                    &raw mut (*this).node_states_,
                    node,
                    &raw const state,
                );
                return Reducer::Changed(node);
            }
        }
        Reducer::NoChange()
    }

    pub unsafe fn PropagateInputState(this: *mut Self, node: *mut Node) -> Reduction {
        let effect = NodeProperties::GetEffectInput(node, 0);
        let state = NodeAuxData::<*const CsaLoadElimination_AbstractState>::compiler_Get_Node_ptr_const_0fbe5(
            &raw const (*this).node_states_,
            effect,
        );
        if state.is_null() {
            return Reducer::NoChange();
        }
        Self::UpdateState(this, node, state)
    }

    pub unsafe fn ComputeLoopState(
        this: *const Self,
        node: *mut Node,
        mut state: *const CsaLoadElimination_AbstractState,
    ) -> *const CsaLoadElimination_AbstractState {
        let mut queue = queue_Node_ptr::new();
        let _queue = rt::guard(&raw mut queue);
        let mut visited = unordered_set_Node_ptr::new();
        let _visited = rt::guard(&raw mut visited);
        unordered_set_Node_ptr::__Cr_insert_T_f4005(&raw mut visited, &raw const node);
        let mut i: i32 = 1;
        while i < Node::InputCount(node).wrapping_sub(1) {
            queue_Node_ptr::__Cr_push_T_6fcc7::<64>(&raw mut queue, &mut Node::InputAt(node, i));
            i = i.wrapping_add(1);
        }
        while !queue_Node_ptr::__Cr_empty_const_db18b(&raw const queue) {
            let current = *queue_Node_ptr::__Cr_front_b235f::<64>(&raw mut queue);
            queue_Node_ptr::__Cr_pop_14023::<64>(&raw mut queue);
            if unordered_set_Node_ptr::__Cr_insert_T_f4005(&raw mut visited, &raw const current).second {
                if Node::opcode(current) == IrOpcode::kStoreToObject {
                    let object = NodeProperties::GetValueInput(current, 0);
                    let offset = NodeProperties::GetValueInput(current, 1);
                    let repr = (*ObjectAccessOf(Node::op(current))).machine_type.representation();
                    let new_mutable_state = CsaLoadElimination_HalfState::KillField(
                        &raw const (*state).mutable_state,
                        object,
                        offset,
                        repr,
                    );
                    state = Zone::internal_New_AbstractState_HalfState_HalfState_102_26abe(
                        Self::zone(this),
                        *new_mutable_state,
                        (*state).immutable_state,
                    );
                } else if Node::opcode(current) != IrOpcode::kInitializeImmutableInObject {
                    if !Operator::HasProperty(Node::op(current), Operator::kNoWrite) {
                        return Zone::internal_New_AbstractState_HalfState_HalfState_102_26abe(
                            Self::zone(this),
                            {
                                rt::local!(v_1, CsaLoadElimination_HalfState);
                                CsaLoadElimination_HalfState::ctor(v_1, Self::zone(this));
                                *v_1
                            },
                            (*state).immutable_state,
                        );
                    }
                }
                let mut i: i32 = 0;
                while i < Operator::EffectInputCount(Node::op(current)) {
                    queue_Node_ptr::__Cr_push_T_6fcc7::<64>(
                        &raw mut queue,
                        &mut NodeProperties::GetEffectInput(current, i),
                    );
                    i = i.wrapping_add(1);
                }
            }
        }
        state
    }

    pub unsafe fn TruncateAndExtend(
        this: *mut Self,
        mut node: *mut Node,
        from: MachineRepresentation,
        to: MachineType,
    ) -> *mut Node {
        if to.op_eq(MachineType::Int8()) || to.op_eq(MachineType::Int16()) {
            // 1st case: We want to eliminate a signed 8/16-bit load using the value
            // from a previous subsuming load or store. Since that value might be
            // outside 8/16-bit range, we first truncate it accordingly. Then we
            // sign-extend the result to 32-bit.
            if from == machine_representation::kWord64 {
                node = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                    Self::graph(this),
                    MachineOperatorBuilder::TruncateInt64ToInt32(Self::machine(this)),
                    node,
                );
            }
            let shift: i32 = 32i32.wrapping_sub(8i32.wrapping_mul(ElementSizeInBytes(to.representation())));
            TFGraph::NewNode_Node_ptr_Node_ptr(
                Self::graph(this),
                MachineOperatorBuilder::Word32Sar(Self::machine(this)),
                TFGraph::NewNode_Node_ptr_Node_ptr(
                    Self::graph(this),
                    MachineOperatorBuilder::Word32Shl(Self::machine(this)),
                    node,
                    MachineGraph::Int32Constant(Self::jsgraph(this) as *mut MachineGraph, shift),
                ),
                MachineGraph::Int32Constant(Self::jsgraph(this) as *mut MachineGraph, shift),
            )
        } else if to.op_eq(MachineType::Uint8()) || to.op_eq(MachineType::Uint16()) {
            // 2nd case: We want to eliminate an unsigned 8/16-bit load using the value
            // from a previous subsuming load or store. Since that value might be
            // outside 8/16-bit range, we first truncate it accordingly.
            if from == machine_representation::kWord64 {
                node = TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                    Self::graph(this),
                    MachineOperatorBuilder::TruncateInt64ToInt32(Self::machine(this)),
                    node,
                );
            }
            let mask: i32 =
                1i32.wrapping_shl(8i32.wrapping_mul(ElementSizeInBytes(to.representation())) as u32).wrapping_sub(1);
            TFGraph::NewNode_Node_ptr_Node_ptr(
                Self::graph(this),
                MachineOperatorBuilder::Word32And(Self::machine(this)),
                node,
                MachineGraph::Int32Constant(Self::jsgraph(this) as *mut MachineGraph, mask),
            )
        } else if from == machine_representation::kWord64 && to.representation() == machine_representation::kWord32 {
            // 3rd case: Truncate 64-bits into 32-bits.
            TFGraph::NewNode_Node_ptr_Operator_ptr_Node_ptr_70(
                Self::graph(this),
                MachineOperatorBuilder::TruncateInt64ToInt32(Self::machine(this)),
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CsaLoadElimination {
    pub base: AdvancedReducer,
    pub empty_state_: CsaLoadElimination_AbstractState,
    pub node_states_: NodeAuxData<*const CsaLoadElimination_AbstractState>,
    pub jsgraph_: *mut JSGraph,
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CsaLoadElimination_vtable {
    pub destroy: unsafe fn(*mut CsaLoadElimination),
    pub delete: unsafe fn(*mut CsaLoadElimination),
    pub reducer_name: unsafe fn(*const CsaLoadElimination) -> *const i8,
    pub Finalize: unsafe fn(*mut CsaLoadElimination),
    pub Reduce: unsafe fn(*mut CsaLoadElimination, *mut Node) -> Reduction,
}

impl rt::Destroy for CsaLoadElimination {
    #[inline(always)]
    unsafe fn destroy(this: *mut CsaLoadElimination) { CsaLoadElimination::dtor(this) }
}

pub static CsaLoadElimination_VTABLE: rt::Const<(rt::VTable<CsaLoadElimination_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CsaLoadElimination_vtable {
            destroy: CsaLoadElimination::dtor,
            delete: |p0| unsafe {
                CsaLoadElimination::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            reducer_name: CsaLoadElimination::reducer_name,
            Finalize: |p0| unsafe { Reducer::Finalize(p0 as *mut Reducer) },
            Reduce: CsaLoadElimination::Reduce,
        },
    },));

impl CsaLoadElimination {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, editor: *mut AdvancedReducer_Editor, jsgraph: *mut JSGraph, zone: *mut Zone) {
        *(this as *mut AdvancedReducer) = AdvancedReducer::new(editor);
        (*this).base.base.vptr = &raw const CsaLoadElimination_VTABLE.0.0.slots as *const rt::Table;
        CsaLoadElimination_AbstractState::ctor(&raw mut (*this).empty_state_, zone);
        (*this).node_states_ =
            NodeAuxData::<*const CsaLoadElimination_AbstractState>::compiler_new_usize_Zone_ptr_a0e49(
                TFGraph::NodeCount(MachineGraph::graph(jsgraph as *const MachineGraph)),
                zone,
            );
        (*this).jsgraph_ = jsgraph;
        (*this).zone_ = zone;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { AdvancedReducer::dtor(this as *mut AdvancedReducer); }

    #[inline]
    pub unsafe fn reducer_name(this: *const Self) -> *const i8 { c"CsaLoadElimination".as_ptr() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CsaLoadElimination_FieldInfo {
    pub value: *mut Node,
    pub representation: MachineRepresentation,
}

impl CsaLoadElimination_FieldInfo {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        (*this).value = (*p1).value;
        (*this).representation = (*p1).representation;
        this
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self { value: std::ptr::null_mut::<Node>(), representation: machine_representation::kNone }
    }

    #[inline]
    pub unsafe fn new_Node_ptr(value: *mut Node, representation: MachineRepresentation) -> Self {
        Self { value, representation }
    }

    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool {
        self.value == other.value && self.representation == other.representation
    }

    #[inline]
    pub unsafe fn op_ne(self, other: Self) -> bool { !self.op_eq(other) }

    #[inline]
    pub unsafe fn IsEmpty(self) -> bool { self.value.is_null() }
}

/// Design doc: https://bit.ly/36MfD6Y
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CsaLoadElimination_HalfState {
    pub zone_: *mut Zone,
    pub fresh_entries_: PersistentMap_u32_289a,
    pub constant_entries_: PersistentMap_u32_289a,
    pub arbitrary_entries_: PersistentMap_u32_289a,
    pub fresh_unknown_entries_: PersistentMap_Node_ptr_aaa8,
    pub constant_unknown_entries_: PersistentMap_Node_ptr_aaa8,
    pub arbitrary_unknown_entries_: PersistentMap_Node_ptr_aaa8,
}

impl CsaLoadElimination_HalfState {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        (*this).zone_ = zone;
        (*this).fresh_entries_ = PersistentMap_u32_289a::new(
            zone,
            compiler_PersistentMap_7e2e3::<*mut Node, CsaLoadElimination_FieldInfo>::new(
                zone,
                CsaLoadElimination_FieldInfo::new(),
            ),
        );
        (*this).constant_entries_ = PersistentMap_u32_289a::new(
            zone,
            compiler_PersistentMap_7e2e3::<*mut Node, CsaLoadElimination_FieldInfo>::new(
                zone,
                CsaLoadElimination_FieldInfo::new(),
            ),
        );
        (*this).arbitrary_entries_ = PersistentMap_u32_289a::new(
            zone,
            compiler_PersistentMap_7e2e3::<*mut Node, CsaLoadElimination_FieldInfo>::new(
                zone,
                CsaLoadElimination_FieldInfo::new(),
            ),
        );
        (*this).fresh_unknown_entries_ = PersistentMap_Node_ptr_aaa8::new(
            zone,
            compiler_PersistentMap_7e2e3::<*mut Node, CsaLoadElimination_FieldInfo>::new(
                zone,
                CsaLoadElimination_FieldInfo::new(),
            ),
        );
        (*this).constant_unknown_entries_ = PersistentMap_Node_ptr_aaa8::new(
            zone,
            compiler_PersistentMap_7e2e3::<*mut Node, CsaLoadElimination_FieldInfo>::new(
                zone,
                CsaLoadElimination_FieldInfo::new(),
            ),
        );
        (*this).arbitrary_unknown_entries_ = PersistentMap_Node_ptr_aaa8::new(
            zone,
            compiler_PersistentMap_7e2e3::<*mut Node, CsaLoadElimination_FieldInfo>::new(
                zone,
                CsaLoadElimination_FieldInfo::new(),
            ),
        );
    }

    #[inline]
    pub unsafe fn Equals(this: *const Self, that: *const Self) -> bool {
        PersistentMap_u32_289a::op_eq_PersistentMap_u32_289a_ref(
            &raw const (*this).fresh_entries_,
            &raw const (*that).fresh_entries_,
        ) && PersistentMap_u32_289a::op_eq_PersistentMap_u32_289a_ref(
            &raw const (*this).constant_entries_,
            &raw const (*that).constant_entries_,
        ) && PersistentMap_u32_289a::op_eq_PersistentMap_u32_289a_ref(
            &raw const (*this).arbitrary_entries_,
            &raw const (*that).arbitrary_entries_,
        ) && PersistentMap_Node_ptr_aaa8::op_eq_PersistentMap_Node_ptr_aaa8_ref(
            &raw const (*this).fresh_unknown_entries_,
            &raw const (*that).fresh_unknown_entries_,
        ) && PersistentMap_Node_ptr_aaa8::op_eq_PersistentMap_Node_ptr_aaa8_ref(
            &raw const (*this).constant_unknown_entries_,
            &raw const (*that).constant_unknown_entries_,
        ) && PersistentMap_Node_ptr_aaa8::op_eq_PersistentMap_Node_ptr_aaa8_ref(
            &raw const (*this).arbitrary_unknown_entries_,
            &raw const (*that).arbitrary_unknown_entries_,
        )
    }

    /// Update {map} so that {map.Get(outer_key).Get(inner_key)} returns {info}.
    #[inline]
    pub unsafe fn Update_u32(
        map: *mut PersistentMap_u32_289a,
        outer_key: u32,
        inner_key: *mut Node,
        info: CsaLoadElimination_FieldInfo,
    ) {
        let mut map_copy = *PersistentMap_u32_289a::Get_u32_ref(map, &raw const outer_key);
        compiler_PersistentMap_7e2e3::<*mut Node, CsaLoadElimination_FieldInfo>::Set_Node_ptr_FieldInfo(
            &raw mut map_copy,
            inner_key,
            info,
        );
        PersistentMap_u32_289a::Set_u32(map, outer_key, map_copy);
    }

    #[inline]
    pub unsafe fn Update_Node_ptr(
        map: *mut PersistentMap_Node_ptr_aaa8,
        outer_key: *mut Node,
        inner_key: *mut Node,
        info: CsaLoadElimination_FieldInfo,
    ) {
        let mut map_copy = *PersistentMap_Node_ptr_aaa8::Get_Node_ptr_ref(map, &raw const outer_key);
        compiler_PersistentMap_7e2e3::<*mut Node, CsaLoadElimination_FieldInfo>::Set_Node_ptr_FieldInfo(
            &raw mut map_copy,
            inner_key,
            info,
        );
        PersistentMap_Node_ptr_aaa8::Set_Node_ptr_PersistentMap_Node_ptr_FieldInfo(map, outer_key, map_copy);
    }
}

/// An {AbstractState} consists of two {HalfState}s, representing the mutable
/// and immutable sets of known fields, respectively. These sets correspond to
/// LoadFromObject/StoreToObject and LoadImmutableFromObject/
/// InitializeImmutableInObject respectively. The two half-states should not
/// overlap.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CsaLoadElimination_AbstractState {
    pub _empty: [u8; 8],
    pub mutable_state: CsaLoadElimination_HalfState,
    pub immutable_state: CsaLoadElimination_HalfState,
}

impl CsaLoadElimination_AbstractState {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        CsaLoadElimination_HalfState::ctor(&raw mut (*this).mutable_state, zone);
        CsaLoadElimination_HalfState::ctor(&raw mut (*this).immutable_state, zone);
    }

    #[inline]
    pub unsafe fn ctor_HalfState(
        this: *mut Self,
        mutable_state: CsaLoadElimination_HalfState,
        immutable_state: CsaLoadElimination_HalfState,
    ) {
        (*this).mutable_state = mutable_state;
        (*this).immutable_state = immutable_state;
    }

    #[inline]
    pub unsafe fn Equals(this: *const Self, that: *const Self) -> bool {
        CsaLoadElimination_HalfState::Equals(&raw const (*this).immutable_state, &raw const (*that).immutable_state)
            && CsaLoadElimination_HalfState::Equals(&raw const (*this).mutable_state, &raw const (*that).mutable_state)
    }

    #[inline]
    pub unsafe fn IntersectWith(this: *mut Self, that: *const Self) {
        CsaLoadElimination_HalfState::IntersectWith(&raw mut (*this).mutable_state, &raw const (*that).mutable_state);
        CsaLoadElimination_HalfState::IntersectWith(
            &raw mut (*this).immutable_state,
            &raw const (*that).immutable_state,
        );
    }
}

impl CsaLoadElimination {
    #[inline]
    pub unsafe fn jsgraph(this: *const Self) -> *mut JSGraph { (*this).jsgraph_ }

    #[inline]
    pub unsafe fn zone(this: *const Self) -> *mut Zone { (*this).zone_ }

    #[inline]
    pub unsafe fn empty_state(this: *const Self) -> *const CsaLoadElimination_AbstractState {
        &raw const (*this).empty_state_
    }
}
