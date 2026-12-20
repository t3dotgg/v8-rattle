// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/zone/zone-containers.h

use crate::lib::__functional::operations::less_i32;
use crate::src::ast::modules::SourceTextModuleDescriptor_Entry;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::memcopy::{MemCopy, MemMove};
use crate::src::compiler::backend::instruction::{Instruction, RpoNumber};
use crate::src::compiler::loop_analysis::LoopTree_Loop;
use crate::src::compiler::turboshaft::operations::SwitchOp_Case;
use crate::src::copies::lib::map::{map_b801, map_i32_i32_less_i32_9142};
use crate::src::copies::lib::set::set_84e0;
use crate::src::copies::lib::unordered_map::{
    unordered_map_i32_Constant_58c4, unordered_map_i32_Node_ptr_6f58, unordered_map_i32_a718,
    unordered_map_isize_Node_ptr_dfcb, unordered_map_pair_i32_i8_0fc6, unordered_map_pair_isize_i8_38fc,
    unordered_map_u32_i32_hash_u32_6d8c,
};
use crate::src::copies::lib::unordered_set::unordered_set_d5ea;
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::wasm::wasm_module_builder::WasmModuleBuilder_RecGroup;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{
    ConstantMap, IntVector, ZoneAbslFlatHashMap_ae9c, ZoneAbslFlatHashSet_u32_Hash_u32_equal_to_u32, ZoneMap_a9e2,
    ZoneMap_i32_i32, ZoneSet_9b87, ZoneUnorderedMap_i32_Node_ptr, ZoneUnorderedMap_i32_ScheduleGraphNode_ptr,
    ZoneUnorderedMap_isize_Node_ptr, ZoneUnorderedMap_pair_i32_i8_Node_ptr, ZoneUnorderedMap_pair_isize_i8_Node_ptr,
    ZoneUnorderedMap_u32_i32, ZoneUnorderedSet_12a3, ZoneVector_InstructionBlock_ptr, ZoneVector_Instruction_ptr,
    ZoneVector_Loop_ptr, ZoneVector_RecGroup, ZoneVector_RpoNumber, ZoneVector_const_Entry_ptr, ZoneVector_usize,
    internal_ZoneVector_BasicBlock_ptr_8d3f0, internal_ZoneVector_Variable_8b273,
};
use crate::test_::unittests::copies::lib::__iterator::reverse_iterator::{
    __Cr_make_reverse_iterator_SnapshotData_ptr_ptr_SnapshotData_ptr_ptr_306_312bf,
    __Cr_make_reverse_iterator_SnapshotData_ptr_ptr_SnapshotData_ptr_ptr_306_579f4,
    __Cr_reverse_iterator_SnapshotData_ptr_ptr_7b149, __Cr_reverse_iterator_SnapshotData_ptr_ptr_9bcf6,
};
use crate::test_::unittests::copies::lib::deque::{
    deque_54c6, deque_64c9, deque_SnapshotData_5e71, deque_SnapshotData_8e98, deque_SnapshotData_c5c1, deque_fa0c,
};
use crate::test_::unittests::copies::lib::initializer_list::{
    initializer_list_CopyAssignable, initializer_list_MoveAssignable, initializer_list_NotAssignable,
    initializer_list_Trivial,
};
use crate::test_::unittests::copies::lib::map::map_i32_u32_less_i32_e5b8;
use crate::test_::unittests::copies::src::base::intrusive_set::{
    IntrusiveSet_Variable_14fb, IntrusiveSet_Variable_229d, IntrusiveSet_Variable_3c00, IntrusiveSet_Variable_43bc,
    IntrusiveSet_Variable_4429, IntrusiveSet_Variable_53cb, IntrusiveSet_Variable_5e5a, IntrusiveSet_Variable_92ed,
    IntrusiveSet_Variable_94b6, IntrusiveSet_Variable_989c, IntrusiveSet_Variable_999d, IntrusiveSet_Variable_bb63,
    IntrusiveSet_Variable_c882, IntrusiveSet_Variable_ca20, IntrusiveSet_Variable_f279,
};
use crate::test_::unittests::copies::src::compiler::turboshaft::copying_phase::{
    GraphVisitor_161e_BlockToClone, GraphVisitor_24f2_BlockToClone, GraphVisitor_2609_BlockToClone,
    GraphVisitor_2a23_BlockToClone, GraphVisitor_3294_BlockToClone, GraphVisitor_4c4c_BlockToClone,
    GraphVisitor_4e79_BlockToClone, GraphVisitor_a230_BlockToClone, GraphVisitor_a699_BlockToClone,
    GraphVisitor_cea6_BlockToClone, GraphVisitor_d639_BlockToClone, GraphVisitor_e067_BlockToClone,
    GraphVisitor_eef9_BlockToClone, GraphVisitor_f4f1_BlockToClone,
};
use crate::test_::unittests::copies::src::compiler::turboshaft::layered_hash_map::{
    turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_73d97,
    turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_eedc8,
};
use crate::test_::unittests::copies::src::compiler::turboshaft::snapshot_table::{
    SnapshotTableEntry_bool_KeyData, SnapshotTableEntry_i32_Data, SnapshotTableEntry_i32_NoKeyData,
    SnapshotTable_bool_KeyData_LogEntry, SnapshotTable_bool_KeyData_SnapshotData, SnapshotTable_i32_Data_LogEntry,
    SnapshotTable_i32_Data_SnapshotData, SnapshotTable_i32_LogEntry, SnapshotTable_i32_SnapshotData,
};
use crate::test_::unittests::copies::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducer_c194_Entry;
use crate::test_::unittests::copies::src::compiler::turboshaft::variable_reducer::{
    VariableReducer_0224_GetActiveLoopVariablesIndex, VariableReducer_1869_GetActiveLoopVariablesIndex,
    VariableReducer_1a2e_GetActiveLoopVariablesIndex, VariableReducer_2860_GetActiveLoopVariablesIndex,
    VariableReducer_2c3b_GetActiveLoopVariablesIndex, VariableReducer_417c_GetActiveLoopVariablesIndex,
    VariableReducer_52a2_GetActiveLoopVariablesIndex, VariableReducer_6216_GetActiveLoopVariablesIndex,
    VariableReducer_8f4a_GetActiveLoopVariablesIndex, VariableReducer_9aaa_GetActiveLoopVariablesIndex,
    VariableReducer_b1f0_GetActiveLoopVariablesIndex, VariableReducer_c366_GetActiveLoopVariablesIndex,
    VariableReducer_c677_GetActiveLoopVariablesIndex, VariableReducer_ec7f_GetActiveLoopVariablesIndex,
    VariableReducer_fb8b_GetActiveLoopVariablesIndex,
};
use crate::test_::unittests::copies::src::zone::zone_allocator::{
    RecyclingZoneAllocator_SnapshotTableEntry_bool_KeyData, RecyclingZoneAllocator_SnapshotTableEntry_i32_Data,
    RecyclingZoneAllocator_SnapshotTableEntry_i32_NoKeyData, ZoneAllocator_pair_const_i32_u32,
    internal_RecyclingZoneAllocator_SnapshotData_afc60, internal_RecyclingZoneAllocator_SnapshotData_c3ea9,
    internal_RecyclingZoneAllocator_SnapshotData_c6dd6,
};
use crate::test_::unittests::zone::zone_vector_unittest::{CopyAssignable, MoveAssignable, NotAssignable, Trivial};
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::flat_hash_map_dae9;
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::flat_hash_set_u32_Hash_u32_bae3;

// A drop-in replacement for std::vector that uses a Zone for its allocations,
// and (contrary to a std::vector subclass with custom allocator) gives us
// precise control over its implementation and performance characteristics.
//
// When working on this code, keep the following rules of thumb in mind:
// - Everything between {data_} and {end_} (exclusive) is a live instance of T.
//   When writing to these slots, use the {CopyingOverwrite} or
//   {MovingOverwrite} helpers.
// - Everything between {end_} (inclusive) and {capacity_} (exclusive) is
//   considered uninitialized memory. When writing to these slots, use the
//   {CopyToNewStorage} or {MoveToNewStorage} helpers. Obviously, also use
//   these helpers to initialize slots in newly allocated backing stores.
// - When shrinking, call ~T on all slots between the new and the old position
//   of {end_} to maintain the above invariant. Also call ~T on all slots in
//   discarded backing stores.
// - The interface offered by {ZoneVector} should be a subset of
//   {std::vector}'s API, so that calling code doesn't need to be aware of
//   ZoneVector's implementation details and can assume standard C++ behavior.
//   (It's okay if we don't support everything that std::vector supports; we
//   can fill such gaps when use cases arise.)
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneVector_CopyAssignable {
    pub zone_: *mut Zone,
    pub data_: *mut CopyAssignable,
    pub end_: *mut CopyAssignable,
    pub capacity_: *mut CopyAssignable,
}

impl rt::Destroy for ZoneVector_CopyAssignable {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneVector_CopyAssignable) { ZoneVector_CopyAssignable::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneVector_MoveAssignable {
    pub zone_: *mut Zone,
    pub data_: *mut MoveAssignable,
    pub end_: *mut MoveAssignable,
    pub capacity_: *mut MoveAssignable,
}

impl rt::Destroy for ZoneVector_MoveAssignable {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneVector_MoveAssignable) { ZoneVector_MoveAssignable::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneVector_NotAssignable {
    pub zone_: *mut Zone,
    pub data_: *mut NotAssignable,
    pub end_: *mut NotAssignable,
    pub capacity_: *mut NotAssignable,
}

impl rt::Destroy for ZoneVector_NotAssignable {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneVector_NotAssignable) { ZoneVector_NotAssignable::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneVector_Trivial {
    pub zone_: *mut Zone,
    pub data_: *mut Trivial,
    pub end_: *mut Trivial,
    pub capacity_: *mut Trivial,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_ZoneVector_BlockToClone_0a150 {
    pub zone_: *mut Zone,
    pub data_: *mut GraphVisitor_cea6_BlockToClone,
    pub end_: *mut GraphVisitor_cea6_BlockToClone,
    pub capacity_: *mut GraphVisitor_cea6_BlockToClone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_ZoneVector_BlockToClone_af556 {
    pub zone_: *mut Zone,
    pub data_: *mut GraphVisitor_e067_BlockToClone,
    pub end_: *mut GraphVisitor_e067_BlockToClone,
    pub capacity_: *mut GraphVisitor_e067_BlockToClone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_ZoneVector_BlockToClone_8076e {
    pub zone_: *mut Zone,
    pub data_: *mut GraphVisitor_a699_BlockToClone,
    pub end_: *mut GraphVisitor_a699_BlockToClone,
    pub capacity_: *mut GraphVisitor_a699_BlockToClone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_ZoneVector_BlockToClone_5536e {
    pub zone_: *mut Zone,
    pub data_: *mut GraphVisitor_2609_BlockToClone,
    pub end_: *mut GraphVisitor_2609_BlockToClone,
    pub capacity_: *mut GraphVisitor_2609_BlockToClone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_ZoneVector_BlockToClone_a111a {
    pub zone_: *mut Zone,
    pub data_: *mut GraphVisitor_4e79_BlockToClone,
    pub end_: *mut GraphVisitor_4e79_BlockToClone,
    pub capacity_: *mut GraphVisitor_4e79_BlockToClone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_ZoneVector_BlockToClone_1422c {
    pub zone_: *mut Zone,
    pub data_: *mut GraphVisitor_2a23_BlockToClone,
    pub end_: *mut GraphVisitor_2a23_BlockToClone,
    pub capacity_: *mut GraphVisitor_2a23_BlockToClone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_ZoneVector_BlockToClone_58dc4 {
    pub zone_: *mut Zone,
    pub data_: *mut GraphVisitor_a230_BlockToClone,
    pub end_: *mut GraphVisitor_a230_BlockToClone,
    pub capacity_: *mut GraphVisitor_a230_BlockToClone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_ZoneVector_BlockToClone_e074e {
    pub zone_: *mut Zone,
    pub data_: *mut GraphVisitor_3294_BlockToClone,
    pub end_: *mut GraphVisitor_3294_BlockToClone,
    pub capacity_: *mut GraphVisitor_3294_BlockToClone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_ZoneVector_BlockToClone_e531f {
    pub zone_: *mut Zone,
    pub data_: *mut GraphVisitor_d639_BlockToClone,
    pub end_: *mut GraphVisitor_d639_BlockToClone,
    pub capacity_: *mut GraphVisitor_d639_BlockToClone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_ZoneVector_BlockToClone_42353 {
    pub zone_: *mut Zone,
    pub data_: *mut GraphVisitor_24f2_BlockToClone,
    pub end_: *mut GraphVisitor_24f2_BlockToClone,
    pub capacity_: *mut GraphVisitor_24f2_BlockToClone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_ZoneVector_BlockToClone_f5f61 {
    pub zone_: *mut Zone,
    pub data_: *mut GraphVisitor_161e_BlockToClone,
    pub end_: *mut GraphVisitor_161e_BlockToClone,
    pub capacity_: *mut GraphVisitor_161e_BlockToClone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_ZoneVector_BlockToClone_f1411 {
    pub zone_: *mut Zone,
    pub data_: *mut GraphVisitor_f4f1_BlockToClone,
    pub end_: *mut GraphVisitor_f4f1_BlockToClone,
    pub capacity_: *mut GraphVisitor_f4f1_BlockToClone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_ZoneVector_BlockToClone_1f963 {
    pub zone_: *mut Zone,
    pub data_: *mut GraphVisitor_eef9_BlockToClone,
    pub end_: *mut GraphVisitor_eef9_BlockToClone,
    pub capacity_: *mut GraphVisitor_eef9_BlockToClone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_ZoneVector_BlockToClone_0b1d1 {
    pub zone_: *mut Zone,
    pub data_: *mut GraphVisitor_4c4c_BlockToClone,
    pub end_: *mut GraphVisitor_4c4c_BlockToClone,
    pub capacity_: *mut GraphVisitor_4c4c_BlockToClone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_ZoneVector_Entry_ptr_707ad {
    pub zone_: *mut Zone,
    pub data_: *mut *mut turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_73d97,
    pub end_: *mut *mut turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_73d97,
    pub capacity_: *mut *mut turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_73d97,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_ZoneVector_Entry_ptr_3aaf9 {
    pub zone_: *mut Zone,
    pub data_: *mut *mut turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_eedc8,
    pub end_: *mut *mut turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_eedc8,
    pub capacity_: *mut *mut turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_eedc8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_ZoneVector_LogEntry_518d0 {
    pub zone_: *mut Zone,
    pub data_: *mut SnapshotTable_bool_KeyData_LogEntry,
    pub end_: *mut SnapshotTable_bool_KeyData_LogEntry,
    pub capacity_: *mut SnapshotTable_bool_KeyData_LogEntry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_ZoneVector_SnapshotData_ptr_23e63 {
    pub zone_: *mut Zone,
    pub data_: *mut *mut SnapshotTable_bool_KeyData_SnapshotData,
    pub end_: *mut *mut SnapshotTable_bool_KeyData_SnapshotData,
    pub capacity_: *mut *mut SnapshotTable_bool_KeyData_SnapshotData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_ZoneVector_LogEntry_dc227 {
    pub zone_: *mut Zone,
    pub data_: *mut SnapshotTable_i32_Data_LogEntry,
    pub end_: *mut SnapshotTable_i32_Data_LogEntry,
    pub capacity_: *mut SnapshotTable_i32_Data_LogEntry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_ZoneVector_SnapshotData_ptr_545ac {
    pub zone_: *mut Zone,
    pub data_: *mut *mut SnapshotTable_i32_Data_SnapshotData,
    pub end_: *mut *mut SnapshotTable_i32_Data_SnapshotData,
    pub capacity_: *mut *mut SnapshotTable_i32_Data_SnapshotData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_ZoneVector_LogEntry_7166d {
    pub zone_: *mut Zone,
    pub data_: *mut SnapshotTable_i32_LogEntry,
    pub end_: *mut SnapshotTable_i32_LogEntry,
    pub capacity_: *mut SnapshotTable_i32_LogEntry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_ZoneVector_SnapshotData_ptr_7f860 {
    pub zone_: *mut Zone,
    pub data_: *mut *mut SnapshotTable_i32_SnapshotData,
    pub end_: *mut *mut SnapshotTable_i32_SnapshotData,
    pub capacity_: *mut *mut SnapshotTable_i32_SnapshotData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneVector_2cf1 {
    pub zone_: *mut Zone,
    pub data_: *mut *mut SnapshotTableEntry_bool_KeyData,
    pub end_: *mut *mut SnapshotTableEntry_bool_KeyData,
    pub capacity_: *mut *mut SnapshotTableEntry_bool_KeyData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneVector_SnapshotTableEntry_i32_Data_ptr {
    pub zone_: *mut Zone,
    pub data_: *mut *mut SnapshotTableEntry_i32_Data,
    pub end_: *mut *mut SnapshotTableEntry_i32_Data,
    pub capacity_: *mut *mut SnapshotTableEntry_i32_Data,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneVector_a38c {
    pub zone_: *mut Zone,
    pub data_: *mut *mut SnapshotTableEntry_i32_NoKeyData,
    pub end_: *mut *mut SnapshotTableEntry_i32_NoKeyData,
    pub capacity_: *mut *mut SnapshotTableEntry_i32_NoKeyData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneVector_Case {
    pub zone_: *mut Zone,
    pub data_: *mut SwitchOp_Case,
    pub end_: *mut SwitchOp_Case,
    pub capacity_: *mut SwitchOp_Case,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_ZoneVector_Entry_ptr_8392b {
    pub zone_: *mut Zone,
    pub data_: *mut *mut ValueNumberingReducer_c194_Entry,
    pub end_: *mut *mut ValueNumberingReducer_c194_Entry,
    pub capacity_: *mut *mut ValueNumberingReducer_c194_Entry,
}

impl ZoneVector_usize {
    // Constructs an empty vector.
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        Self {
            zone_: zone,
            data_: std::ptr::null_mut::<usize>(),
            end_: std::ptr::null_mut::<usize>(),
            capacity_: std::ptr::null_mut::<usize>(),
        }
    }
}

impl ZoneVector_CopyAssignable {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        Self {
            zone_: zone,
            data_: std::ptr::null_mut::<CopyAssignable>(),
            end_: std::ptr::null_mut::<CopyAssignable>(),
            capacity_: std::ptr::null_mut::<CopyAssignable>(),
        }
    }
}

impl ZoneVector_MoveAssignable {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        Self {
            zone_: zone,
            data_: std::ptr::null_mut::<MoveAssignable>(),
            end_: std::ptr::null_mut::<MoveAssignable>(),
            capacity_: std::ptr::null_mut::<MoveAssignable>(),
        }
    }
}

impl ZoneVector_NotAssignable {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        Self {
            zone_: zone,
            data_: std::ptr::null_mut::<NotAssignable>(),
            end_: std::ptr::null_mut::<NotAssignable>(),
            capacity_: std::ptr::null_mut::<NotAssignable>(),
        }
    }
}

impl ZoneVector_Trivial {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        Self {
            zone_: zone,
            data_: std::ptr::null_mut::<Trivial>(),
            end_: std::ptr::null_mut::<Trivial>(),
            capacity_: std::ptr::null_mut::<Trivial>(),
        }
    }
}

impl internal_ZoneVector_BlockToClone_0a150 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        Self {
            zone_: zone,
            data_: std::ptr::null_mut::<GraphVisitor_cea6_BlockToClone>(),
            end_: std::ptr::null_mut::<GraphVisitor_cea6_BlockToClone>(),
            capacity_: std::ptr::null_mut::<GraphVisitor_cea6_BlockToClone>(),
        }
    }
}

impl internal_ZoneVector_BlockToClone_af556 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        Self {
            zone_: zone,
            data_: std::ptr::null_mut::<GraphVisitor_e067_BlockToClone>(),
            end_: std::ptr::null_mut::<GraphVisitor_e067_BlockToClone>(),
            capacity_: std::ptr::null_mut::<GraphVisitor_e067_BlockToClone>(),
        }
    }
}

impl internal_ZoneVector_BlockToClone_8076e {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        Self {
            zone_: zone,
            data_: std::ptr::null_mut::<GraphVisitor_a699_BlockToClone>(),
            end_: std::ptr::null_mut::<GraphVisitor_a699_BlockToClone>(),
            capacity_: std::ptr::null_mut::<GraphVisitor_a699_BlockToClone>(),
        }
    }
}

impl internal_ZoneVector_BlockToClone_5536e {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        Self {
            zone_: zone,
            data_: std::ptr::null_mut::<GraphVisitor_2609_BlockToClone>(),
            end_: std::ptr::null_mut::<GraphVisitor_2609_BlockToClone>(),
            capacity_: std::ptr::null_mut::<GraphVisitor_2609_BlockToClone>(),
        }
    }
}

impl internal_ZoneVector_BlockToClone_a111a {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        Self {
            zone_: zone,
            data_: std::ptr::null_mut::<GraphVisitor_4e79_BlockToClone>(),
            end_: std::ptr::null_mut::<GraphVisitor_4e79_BlockToClone>(),
            capacity_: std::ptr::null_mut::<GraphVisitor_4e79_BlockToClone>(),
        }
    }
}

impl internal_ZoneVector_BlockToClone_1422c {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        Self {
            zone_: zone,
            data_: std::ptr::null_mut::<GraphVisitor_2a23_BlockToClone>(),
            end_: std::ptr::null_mut::<GraphVisitor_2a23_BlockToClone>(),
            capacity_: std::ptr::null_mut::<GraphVisitor_2a23_BlockToClone>(),
        }
    }
}

impl internal_ZoneVector_BlockToClone_58dc4 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        Self {
            zone_: zone,
            data_: std::ptr::null_mut::<GraphVisitor_a230_BlockToClone>(),
            end_: std::ptr::null_mut::<GraphVisitor_a230_BlockToClone>(),
            capacity_: std::ptr::null_mut::<GraphVisitor_a230_BlockToClone>(),
        }
    }
}

impl internal_ZoneVector_BlockToClone_e074e {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        Self {
            zone_: zone,
            data_: std::ptr::null_mut::<GraphVisitor_3294_BlockToClone>(),
            end_: std::ptr::null_mut::<GraphVisitor_3294_BlockToClone>(),
            capacity_: std::ptr::null_mut::<GraphVisitor_3294_BlockToClone>(),
        }
    }
}

impl internal_ZoneVector_BlockToClone_e531f {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        Self {
            zone_: zone,
            data_: std::ptr::null_mut::<GraphVisitor_d639_BlockToClone>(),
            end_: std::ptr::null_mut::<GraphVisitor_d639_BlockToClone>(),
            capacity_: std::ptr::null_mut::<GraphVisitor_d639_BlockToClone>(),
        }
    }
}

impl internal_ZoneVector_BlockToClone_42353 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        Self {
            zone_: zone,
            data_: std::ptr::null_mut::<GraphVisitor_24f2_BlockToClone>(),
            end_: std::ptr::null_mut::<GraphVisitor_24f2_BlockToClone>(),
            capacity_: std::ptr::null_mut::<GraphVisitor_24f2_BlockToClone>(),
        }
    }
}

impl internal_ZoneVector_BlockToClone_f5f61 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        Self {
            zone_: zone,
            data_: std::ptr::null_mut::<GraphVisitor_161e_BlockToClone>(),
            end_: std::ptr::null_mut::<GraphVisitor_161e_BlockToClone>(),
            capacity_: std::ptr::null_mut::<GraphVisitor_161e_BlockToClone>(),
        }
    }
}

impl internal_ZoneVector_BlockToClone_f1411 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        Self {
            zone_: zone,
            data_: std::ptr::null_mut::<GraphVisitor_f4f1_BlockToClone>(),
            end_: std::ptr::null_mut::<GraphVisitor_f4f1_BlockToClone>(),
            capacity_: std::ptr::null_mut::<GraphVisitor_f4f1_BlockToClone>(),
        }
    }
}

impl internal_ZoneVector_BlockToClone_1f963 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        Self {
            zone_: zone,
            data_: std::ptr::null_mut::<GraphVisitor_eef9_BlockToClone>(),
            end_: std::ptr::null_mut::<GraphVisitor_eef9_BlockToClone>(),
            capacity_: std::ptr::null_mut::<GraphVisitor_eef9_BlockToClone>(),
        }
    }
}

impl internal_ZoneVector_BlockToClone_0b1d1 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        Self {
            zone_: zone,
            data_: std::ptr::null_mut::<GraphVisitor_4c4c_BlockToClone>(),
            end_: std::ptr::null_mut::<GraphVisitor_4c4c_BlockToClone>(),
            capacity_: std::ptr::null_mut::<GraphVisitor_4c4c_BlockToClone>(),
        }
    }
}

impl internal_ZoneVector_Entry_ptr_707ad {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        Self {
            zone_: zone,
            data_: std::ptr::null_mut::<*mut turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_73d97>(),
            end_: std::ptr::null_mut::<*mut turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_73d97>(),
            capacity_: std::ptr::null_mut::<*mut turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_73d97>(),
        }
    }
}

impl internal_ZoneVector_Entry_ptr_3aaf9 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        Self {
            zone_: zone,
            data_: std::ptr::null_mut::<*mut turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_eedc8>(),
            end_: std::ptr::null_mut::<*mut turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_eedc8>(),
            capacity_: std::ptr::null_mut::<*mut turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_eedc8>(),
        }
    }
}

impl internal_ZoneVector_LogEntry_518d0 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        Self {
            zone_: zone,
            data_: std::ptr::null_mut::<SnapshotTable_bool_KeyData_LogEntry>(),
            end_: std::ptr::null_mut::<SnapshotTable_bool_KeyData_LogEntry>(),
            capacity_: std::ptr::null_mut::<SnapshotTable_bool_KeyData_LogEntry>(),
        }
    }
}

impl internal_ZoneVector_SnapshotData_ptr_23e63 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        Self {
            zone_: zone,
            data_: std::ptr::null_mut::<*mut SnapshotTable_bool_KeyData_SnapshotData>(),
            end_: std::ptr::null_mut::<*mut SnapshotTable_bool_KeyData_SnapshotData>(),
            capacity_: std::ptr::null_mut::<*mut SnapshotTable_bool_KeyData_SnapshotData>(),
        }
    }
}

impl internal_ZoneVector_LogEntry_dc227 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        Self {
            zone_: zone,
            data_: std::ptr::null_mut::<SnapshotTable_i32_Data_LogEntry>(),
            end_: std::ptr::null_mut::<SnapshotTable_i32_Data_LogEntry>(),
            capacity_: std::ptr::null_mut::<SnapshotTable_i32_Data_LogEntry>(),
        }
    }
}

impl internal_ZoneVector_SnapshotData_ptr_545ac {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        Self {
            zone_: zone,
            data_: std::ptr::null_mut::<*mut SnapshotTable_i32_Data_SnapshotData>(),
            end_: std::ptr::null_mut::<*mut SnapshotTable_i32_Data_SnapshotData>(),
            capacity_: std::ptr::null_mut::<*mut SnapshotTable_i32_Data_SnapshotData>(),
        }
    }
}

impl internal_ZoneVector_LogEntry_7166d {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        Self {
            zone_: zone,
            data_: std::ptr::null_mut::<SnapshotTable_i32_LogEntry>(),
            end_: std::ptr::null_mut::<SnapshotTable_i32_LogEntry>(),
            capacity_: std::ptr::null_mut::<SnapshotTable_i32_LogEntry>(),
        }
    }
}

impl internal_ZoneVector_SnapshotData_ptr_7f860 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        Self {
            zone_: zone,
            data_: std::ptr::null_mut::<*mut SnapshotTable_i32_SnapshotData>(),
            end_: std::ptr::null_mut::<*mut SnapshotTable_i32_SnapshotData>(),
            capacity_: std::ptr::null_mut::<*mut SnapshotTable_i32_SnapshotData>(),
        }
    }
}

impl ZoneVector_2cf1 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        Self {
            zone_: zone,
            data_: std::ptr::null_mut::<*mut SnapshotTableEntry_bool_KeyData>(),
            end_: std::ptr::null_mut::<*mut SnapshotTableEntry_bool_KeyData>(),
            capacity_: std::ptr::null_mut::<*mut SnapshotTableEntry_bool_KeyData>(),
        }
    }
}

impl ZoneVector_SnapshotTableEntry_i32_Data_ptr {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        Self {
            zone_: zone,
            data_: std::ptr::null_mut::<*mut SnapshotTableEntry_i32_Data>(),
            end_: std::ptr::null_mut::<*mut SnapshotTableEntry_i32_Data>(),
            capacity_: std::ptr::null_mut::<*mut SnapshotTableEntry_i32_Data>(),
        }
    }
}

impl ZoneVector_a38c {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        Self {
            zone_: zone,
            data_: std::ptr::null_mut::<*mut SnapshotTableEntry_i32_NoKeyData>(),
            end_: std::ptr::null_mut::<*mut SnapshotTableEntry_i32_NoKeyData>(),
            capacity_: std::ptr::null_mut::<*mut SnapshotTableEntry_i32_NoKeyData>(),
        }
    }
}

impl ZoneVector_Case {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        Self {
            zone_: zone,
            data_: std::ptr::null_mut::<SwitchOp_Case>(),
            end_: std::ptr::null_mut::<SwitchOp_Case>(),
            capacity_: std::ptr::null_mut::<SwitchOp_Case>(),
        }
    }
}

impl internal_ZoneVector_Entry_ptr_8392b {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        Self {
            zone_: zone,
            data_: std::ptr::null_mut::<*mut ValueNumberingReducer_c194_Entry>(),
            end_: std::ptr::null_mut::<*mut ValueNumberingReducer_c194_Entry>(),
            capacity_: std::ptr::null_mut::<*mut ValueNumberingReducer_c194_Entry>(),
        }
    }
}

impl ZoneVector_CopyAssignable {
    // Constructs a new vector and fills it with {size} elements, each
    // having the value {def}.
    #[inline]
    pub unsafe fn new_usize(size: usize, def: *mut CopyAssignable, zone: *mut Zone) -> Self {
        let mut this = Self {
            zone_: zone,
            data_: if size > 0 {
                Zone::AllocateArray_CopyAssignable_9e1c(zone, size)
            } else {
                std::ptr::null_mut::<CopyAssignable>()
            },
            end_: std::ptr::null_mut::<CopyAssignable>(),
            capacity_: std::ptr::null_mut::<CopyAssignable>(),
        };
        this.capacity_ = this.data_.add(size);
        this.end_ = this.capacity_;
        let mut p = this.data_;
        while p < this.end_ {
            Self::internal_emplace_at_CopyAssignable_ref_CopyAssignable_ptr_CopyAssignable_ref_594_0a76b(
                &raw mut this,
                p,
                def,
            );
            p = p.add(1);
        }
        this
    }
}

impl ZoneVector_MoveAssignable {
    #[inline]
    pub unsafe fn new_usize(size: usize, def: *mut MoveAssignable, zone: *mut Zone) -> Self {
        let mut this = Self {
            zone_: zone,
            data_: if size > 0 {
                Zone::AllocateArray_MoveAssignable_a22f(zone, size)
            } else {
                std::ptr::null_mut::<MoveAssignable>()
            },
            end_: std::ptr::null_mut::<MoveAssignable>(),
            capacity_: std::ptr::null_mut::<MoveAssignable>(),
        };
        this.capacity_ = this.data_.add(size);
        this.end_ = this.capacity_;
        let mut p = this.data_;
        while p < this.end_ {
            Self::internal_emplace_at_MoveAssignable_ref_MoveAssignable_ptr_MoveAssignable_ref_594_973c9(
                &raw mut this,
                p,
                def,
            );
            p = p.add(1);
        }
        this
    }
}

impl ZoneVector_NotAssignable {
    #[inline]
    pub unsafe fn new_usize(size: usize, def: *mut NotAssignable, zone: *mut Zone) -> Self {
        let mut this = Self {
            zone_: zone,
            data_: if size > 0 {
                Zone::AllocateArray_NotAssignable_ac57(zone, size)
            } else {
                std::ptr::null_mut::<NotAssignable>()
            },
            end_: std::ptr::null_mut::<NotAssignable>(),
            capacity_: std::ptr::null_mut::<NotAssignable>(),
        };
        this.capacity_ = this.data_.add(size);
        this.end_ = this.capacity_;
        let mut p = this.data_;
        while p < this.end_ {
            Self::internal_emplace_at_NotAssignable_ref_NotAssignable_ptr_NotAssignable_ref_594_3915f(
                &raw mut this,
                p,
                def,
            );
            p = p.add(1);
        }
        this
    }
}

impl ZoneVector_Trivial {
    #[inline]
    pub unsafe fn new_usize(size: usize, def: Trivial, zone: *mut Zone) -> Self {
        let mut this = Self {
            zone_: zone,
            data_: if size > 0 {
                Zone::AllocateArray_Trivial_Trivial_array(zone, size)
            } else {
                std::ptr::null_mut::<Trivial>()
            },
            end_: std::ptr::null_mut::<Trivial>(),
            capacity_: std::ptr::null_mut::<Trivial>(),
        };
        this.capacity_ = this.data_.add(size);
        this.end_ = this.capacity_;
        let mut p = this.data_;
        while p < this.end_ {
            Self::internal_emplace_at_Trivial_ref_Trivial_ptr_Trivial_ref_594_a43fc(&raw mut this, p, def);
            p = p.add(1);
        }
        this
    }
}

impl ZoneVector_CopyAssignable {
    // Constructs a new vector and fills it with the contents of the given
    // initializer list.
    #[inline]
    pub unsafe fn new_initializer_list_CopyAssignable(list: initializer_list_CopyAssignable, zone: *mut Zone) -> Self {
        let mut this = Self {
            zone_: zone,
            data_: std::ptr::null_mut::<CopyAssignable>(),
            end_: std::ptr::null_mut::<CopyAssignable>(),
            capacity_: std::ptr::null_mut::<CopyAssignable>(),
        };
        let size: usize = list.size();
        if size > 0 {
            this.data_ = Zone::AllocateArray_CopyAssignable_9e1c(zone, size);
            Self::CopyToNewStorage_CopyAssignable_ptr(&raw mut this, this.data_, list.begin(), list.end());
        } else {
            this.data_ = std::ptr::null_mut::<CopyAssignable>();
        }
        this.capacity_ = this.data_.add(size);
        this.end_ = this.capacity_;
        this
    }
}

impl ZoneVector_MoveAssignable {
    #[inline]
    pub unsafe fn new_initializer_list_MoveAssignable(list: initializer_list_MoveAssignable, zone: *mut Zone) -> Self {
        let mut this = Self {
            zone_: zone,
            data_: std::ptr::null_mut::<MoveAssignable>(),
            end_: std::ptr::null_mut::<MoveAssignable>(),
            capacity_: std::ptr::null_mut::<MoveAssignable>(),
        };
        let size: usize = list.size();
        if size > 0 {
            this.data_ = Zone::AllocateArray_MoveAssignable_a22f(zone, size);
            Self::CopyToNewStorage_MoveAssignable_ptr(&raw mut this, this.data_, list.begin(), list.end());
        } else {
            this.data_ = std::ptr::null_mut::<MoveAssignable>();
        }
        this.capacity_ = this.data_.add(size);
        this.end_ = this.capacity_;
        this
    }
}

impl ZoneVector_NotAssignable {
    #[inline]
    pub unsafe fn new_initializer_list_NotAssignable(list: initializer_list_NotAssignable, zone: *mut Zone) -> Self {
        let mut this = Self {
            zone_: zone,
            data_: std::ptr::null_mut::<NotAssignable>(),
            end_: std::ptr::null_mut::<NotAssignable>(),
            capacity_: std::ptr::null_mut::<NotAssignable>(),
        };
        let size: usize = list.size();
        if size > 0 {
            this.data_ = Zone::AllocateArray_NotAssignable_ac57(zone, size);
            Self::CopyToNewStorage_NotAssignable_ptr(&raw mut this, this.data_, list.begin(), list.end());
        } else {
            this.data_ = std::ptr::null_mut::<NotAssignable>();
        }
        this.capacity_ = this.data_.add(size);
        this.end_ = this.capacity_;
        this
    }
}

impl ZoneVector_Trivial {
    #[inline]
    pub unsafe fn new_initializer_list_Trivial(list: initializer_list_Trivial, zone: *mut Zone) -> Self {
        let mut this = Self {
            zone_: zone,
            data_: std::ptr::null_mut::<Trivial>(),
            end_: std::ptr::null_mut::<Trivial>(),
            capacity_: std::ptr::null_mut::<Trivial>(),
        };
        let size: usize = list.size();
        if size > 0 {
            this.data_ = Zone::AllocateArray_Trivial_Trivial_array(zone, size);
            Self::CopyToNewStorage_Trivial_ptr(&raw mut this, this.data_, list.begin(), list.end());
        } else {
            this.data_ = std::ptr::null_mut::<Trivial>();
        }
        this.capacity_ = this.data_.add(size);
        this.end_ = this.capacity_;
        this
    }
}

impl ZoneVector_CopyAssignable {
    #[inline]
    pub unsafe fn internal_ctor_ZoneVector_CopyAssignable_ref_41915(this: *mut Self, other: *const Self) {
        (*this).zone_ = (*other).zone_;
        (*this).data_ = std::ptr::null_mut::<CopyAssignable>();
        (*this).end_ = std::ptr::null_mut::<CopyAssignable>();
        (*this).capacity_ = std::ptr::null_mut::<CopyAssignable>();
        Self::internal_op_assign_ZoneVector_CopyAssignable_ref_29260(this, other);
    }
}

impl ZoneVector_MoveAssignable {
    #[inline]
    pub unsafe fn internal_ctor_ZoneVector_MoveAssignable_ref_64e6d(this: *mut Self, other: *const Self) {
        (*this).zone_ = (*other).zone_;
        (*this).data_ = std::ptr::null_mut::<MoveAssignable>();
        (*this).end_ = std::ptr::null_mut::<MoveAssignable>();
        (*this).capacity_ = std::ptr::null_mut::<MoveAssignable>();
        Self::internal_op_assign_ZoneVector_MoveAssignable_ref_d0bc3(this, other);
    }
}

impl ZoneVector_NotAssignable {
    #[inline]
    pub unsafe fn internal_ctor_ZoneVector_NotAssignable_ref_3cd75(this: *mut Self, other: *const Self) {
        (*this).zone_ = (*other).zone_;
        (*this).data_ = std::ptr::null_mut::<NotAssignable>();
        (*this).end_ = std::ptr::null_mut::<NotAssignable>();
        (*this).capacity_ = std::ptr::null_mut::<NotAssignable>();
        Self::internal_op_assign_ZoneVector_NotAssignable_ref_4edc8(this, other);
    }
}

impl ZoneVector_Trivial {
    #[inline]
    pub unsafe fn internal_ctor_ZoneVector_Trivial_ref_8ab9c(this: *mut Self, other: *const Self) {
        (*this).zone_ = (*other).zone_;
        (*this).data_ = std::ptr::null_mut::<Trivial>();
        (*this).end_ = std::ptr::null_mut::<Trivial>();
        (*this).capacity_ = std::ptr::null_mut::<Trivial>();
        Self::internal_op_assign_ZoneVector_Trivial_ref_752a5(this, other);
    }
}

impl ZoneVector_CopyAssignable {
    #[inline]
    pub unsafe fn internal_ctor_ZoneVector_CopyAssignable_ref_c078c(this: *mut Self, other: *mut Self) {
        (*this).zone_ = std::ptr::null_mut::<Zone>();
        (*this).data_ = std::ptr::null_mut::<CopyAssignable>();
        (*this).end_ = std::ptr::null_mut::<CopyAssignable>();
        (*this).capacity_ = std::ptr::null_mut::<CopyAssignable>();
        Self::internal_op_assign_ZoneVector_CopyAssignable_ref_3df7b(this, other);
    }
}

impl ZoneVector_MoveAssignable {
    #[inline]
    pub unsafe fn internal_ctor_ZoneVector_MoveAssignable_ref_74a36(this: *mut Self, other: *mut Self) {
        (*this).zone_ = std::ptr::null_mut::<Zone>();
        (*this).data_ = std::ptr::null_mut::<MoveAssignable>();
        (*this).end_ = std::ptr::null_mut::<MoveAssignable>();
        (*this).capacity_ = std::ptr::null_mut::<MoveAssignable>();
        Self::internal_op_assign_ZoneVector_MoveAssignable_ref_885d2(this, other);
    }
}

impl ZoneVector_NotAssignable {
    #[inline]
    pub unsafe fn internal_ctor_ZoneVector_NotAssignable_ref_0335b(this: *mut Self, other: *mut Self) {
        (*this).zone_ = std::ptr::null_mut::<Zone>();
        (*this).data_ = std::ptr::null_mut::<NotAssignable>();
        (*this).end_ = std::ptr::null_mut::<NotAssignable>();
        (*this).capacity_ = std::ptr::null_mut::<NotAssignable>();
        Self::internal_op_assign_ZoneVector_NotAssignable_ref_ee501(this, other);
    }
}

impl ZoneVector_Trivial {
    #[inline]
    pub unsafe fn internal_ctor_ZoneVector_Trivial_ref_0f33c(this: *mut Self, other: *mut Self) {
        (*this).zone_ = std::ptr::null_mut::<Zone>();
        (*this).data_ = std::ptr::null_mut::<Trivial>();
        (*this).end_ = std::ptr::null_mut::<Trivial>();
        (*this).capacity_ = std::ptr::null_mut::<Trivial>();
        Self::internal_op_assign_ZoneVector_Trivial_ref_79908(this, other);
    }
}

impl ZoneVector_CopyAssignable {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        let mut p = (*this).data_;
        while p < (*this).end_ {
            CopyAssignable::dtor(p);
            p = p.add(1);
        }
        if !(*this).data_.is_null() {}
    }
}

impl ZoneVector_MoveAssignable {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        let mut p = (*this).data_;
        while p < (*this).end_ {
            MoveAssignable::dtor(p);
            p = p.add(1);
        }
        if !(*this).data_.is_null() {}
    }
}

impl ZoneVector_NotAssignable {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        let mut p = (*this).data_;
        while p < (*this).end_ {
            NotAssignable::dtor(p);
            p = p.add(1);
        }
        if !(*this).data_.is_null() {}
    }
}

impl ZoneVector_CopyAssignable {
    // Assignment operators.
    #[inline]
    pub unsafe fn internal_op_assign_ZoneVector_CopyAssignable_ref_29260(
        this: *mut Self,
        other: *const Self,
    ) -> *mut Self {
        let mut src = (*other).data_;
        if Self::capacity(this) >= Self::size(other) && (*this).zone_ == (*other).zone_ {
            let mut dst = (*this).data_;
            while dst < (*this).end_ && src < (*other).end_ {
                *dst = *src;
                src = src.add(1);
                dst = dst.add(1);
            }
            while src < (*other).end_ {
                Self::internal_emplace_at_CopyAssignable_ref_CopyAssignable_ptr_CopyAssignable_ref_594_0a76b(
                    this, dst, src,
                );
                dst = dst.add(1);
                src = src.add(1);
            }
            let old_end = (*this).end_;
            (*this).end_ = dst;
            let mut p = (*this).end_;
            while p < old_end {
                CopyAssignable::dtor(p);
                p = p.add(1);
            }
        } else {
            let mut p = (*this).data_;
            while p < (*this).end_ {
                CopyAssignable::dtor(p);
                p = p.add(1);
            }
            if !(*this).data_.is_null() {}
            let new_cap = Self::capacity(other);
            if new_cap > 0 {
                (*this).data_ = Zone::AllocateArray_CopyAssignable_9e1c((*this).zone_, new_cap);
                Self::CopyToNewStorage_CopyAssignable_ptr(this, (*this).data_, (*other).data_, (*other).end_);
            } else {
                (*this).data_ = std::ptr::null_mut::<CopyAssignable>();
            }
            (*this).capacity_ = (*this).data_.add(new_cap);
            (*this).end_ = (*this).data_.add(Self::size(other));
        }
        this
    }
}

impl ZoneVector_MoveAssignable {
    #[inline]
    pub unsafe fn internal_op_assign_ZoneVector_MoveAssignable_ref_d0bc3(
        this: *mut Self,
        other: *const Self,
    ) -> *mut Self {
        let mut src = (*other).data_;
        if Self::capacity(this) >= Self::size(other) && (*this).zone_ == (*other).zone_ {
            let mut dst = (*this).data_;
            let mut p = (*this).data_;
            while p < (*this).end_ {
                MoveAssignable::dtor(p);
                p = p.add(1);
            }
            while src < (*other).end_ {
                Self::internal_emplace_at_MoveAssignable_ref_MoveAssignable_ptr_MoveAssignable_ref_594_973c9(
                    this, dst, src,
                );
                dst = dst.add(1);
                src = src.add(1);
            }
            (*this).end_ = dst;
        } else {
            let mut p = (*this).data_;
            while p < (*this).end_ {
                MoveAssignable::dtor(p);
                p = p.add(1);
            }
            if !(*this).data_.is_null() {}
            let new_cap = Self::capacity(other);
            if new_cap > 0 {
                (*this).data_ = Zone::AllocateArray_MoveAssignable_a22f((*this).zone_, new_cap);
                Self::CopyToNewStorage_MoveAssignable_ptr(this, (*this).data_, (*other).data_, (*other).end_);
            } else {
                (*this).data_ = std::ptr::null_mut::<MoveAssignable>();
            }
            (*this).capacity_ = (*this).data_.add(new_cap);
            (*this).end_ = (*this).data_.add(Self::size(other));
        }
        this
    }
}

impl ZoneVector_NotAssignable {
    #[inline]
    pub unsafe fn internal_op_assign_ZoneVector_NotAssignable_ref_4edc8(
        this: *mut Self,
        other: *const Self,
    ) -> *mut Self {
        let mut src = (*other).data_;
        if Self::capacity(this) >= Self::size(other) && (*this).zone_ == (*other).zone_ {
            let mut dst = (*this).data_;
            let mut p = (*this).data_;
            while p < (*this).end_ {
                NotAssignable::dtor(p);
                p = p.add(1);
            }
            while src < (*other).end_ {
                Self::internal_emplace_at_NotAssignable_ref_NotAssignable_ptr_NotAssignable_ref_594_3915f(
                    this, dst, src,
                );
                dst = dst.add(1);
                src = src.add(1);
            }
            (*this).end_ = dst;
        } else {
            let mut p = (*this).data_;
            while p < (*this).end_ {
                NotAssignable::dtor(p);
                p = p.add(1);
            }
            if !(*this).data_.is_null() {}
            let new_cap = Self::capacity(other);
            if new_cap > 0 {
                (*this).data_ = Zone::AllocateArray_NotAssignable_ac57((*this).zone_, new_cap);
                Self::CopyToNewStorage_NotAssignable_ptr(this, (*this).data_, (*other).data_, (*other).end_);
            } else {
                (*this).data_ = std::ptr::null_mut::<NotAssignable>();
            }
            (*this).capacity_ = (*this).data_.add(new_cap);
            (*this).end_ = (*this).data_.add(Self::size(other));
        }
        this
    }
}

impl ZoneVector_Trivial {
    #[inline]
    pub unsafe fn internal_op_assign_ZoneVector_Trivial_ref_752a5(this: *mut Self, other: *const Self) -> *mut Self {
        let src = (*other).data_;
        if Self::capacity(this) >= Self::size(other) && (*this).zone_ == (*other).zone_ {
            let dst = (*this).data_;
            let size = Self::size(other);
            if size != 0 {
                MemCopy(dst as *mut rt::c_void, src as *const rt::c_void, size.wrapping_mul(size_of::<Trivial>()));
            }
            (*this).end_ = dst.add(size);
        } else {
            if !(*this).data_.is_null() {}
            let new_cap = Self::capacity(other);
            if new_cap > 0 {
                (*this).data_ = Zone::AllocateArray_Trivial_Trivial_array((*this).zone_, new_cap);
                Self::CopyToNewStorage_Trivial_ptr(this, (*this).data_, (*other).data_, (*other).end_);
            } else {
                (*this).data_ = std::ptr::null_mut::<Trivial>();
            }
            (*this).capacity_ = (*this).data_.add(new_cap);
            (*this).end_ = (*this).data_.add(Self::size(other));
        }
        this
    }
}

impl ZoneVector_CopyAssignable {
    #[inline]
    pub unsafe fn internal_op_assign_ZoneVector_CopyAssignable_ref_3df7b(
        this: *mut Self,
        other: *mut Self,
    ) -> *mut Self {
        // Move-assigning vectors from different zones would have surprising
        // lifetime semantics regardless of how we choose to implement it (keep
        // the old zone? Take the new zone?).
        if (*this).zone_.is_null() {
            (*this).zone_ = (*other).zone_;
        }
        let mut p = (*this).data_;
        while p < (*this).end_ {
            CopyAssignable::dtor(p);
            p = p.add(1);
        }
        if !(*this).data_.is_null() {}
        (*this).data_ = (*other).data_;
        (*this).end_ = (*other).end_;
        (*this).capacity_ = (*other).capacity_;
        // {other.zone_} may stay.
        (*other).capacity_ = std::ptr::null_mut::<CopyAssignable>();
        (*other).end_ = std::ptr::null_mut::<CopyAssignable>();
        (*other).data_ = (*other).end_;
        this
    }
}

impl ZoneVector_MoveAssignable {
    #[inline]
    pub unsafe fn internal_op_assign_ZoneVector_MoveAssignable_ref_885d2(
        this: *mut Self,
        other: *mut Self,
    ) -> *mut Self {
        // Move-assigning vectors from different zones would have surprising
        // lifetime semantics regardless of how we choose to implement it (keep
        // the old zone? Take the new zone?).
        if (*this).zone_.is_null() {
            (*this).zone_ = (*other).zone_;
        }
        let mut p = (*this).data_;
        while p < (*this).end_ {
            MoveAssignable::dtor(p);
            p = p.add(1);
        }
        if !(*this).data_.is_null() {}
        (*this).data_ = (*other).data_;
        (*this).end_ = (*other).end_;
        (*this).capacity_ = (*other).capacity_;
        // {other.zone_} may stay.
        (*other).capacity_ = std::ptr::null_mut::<MoveAssignable>();
        (*other).end_ = std::ptr::null_mut::<MoveAssignable>();
        (*other).data_ = (*other).end_;
        this
    }
}

impl ZoneVector_NotAssignable {
    #[inline]
    pub unsafe fn internal_op_assign_ZoneVector_NotAssignable_ref_ee501(
        this: *mut Self,
        other: *mut Self,
    ) -> *mut Self {
        // Move-assigning vectors from different zones would have surprising
        // lifetime semantics regardless of how we choose to implement it (keep
        // the old zone? Take the new zone?).
        if (*this).zone_.is_null() {
            (*this).zone_ = (*other).zone_;
        }
        let mut p = (*this).data_;
        while p < (*this).end_ {
            NotAssignable::dtor(p);
            p = p.add(1);
        }
        if !(*this).data_.is_null() {}
        (*this).data_ = (*other).data_;
        (*this).end_ = (*other).end_;
        (*this).capacity_ = (*other).capacity_;
        // {other.zone_} may stay.
        (*other).capacity_ = std::ptr::null_mut::<NotAssignable>();
        (*other).end_ = std::ptr::null_mut::<NotAssignable>();
        (*other).data_ = (*other).end_;
        this
    }
}

impl ZoneVector_Trivial {
    #[inline]
    pub unsafe fn internal_op_assign_ZoneVector_Trivial_ref_79908(this: *mut Self, other: *mut Self) -> *mut Self {
        // Move-assigning vectors from different zones would have surprising
        // lifetime semantics regardless of how we choose to implement it (keep
        // the old zone? Take the new zone?).
        if (*this).zone_.is_null() {
            (*this).zone_ = (*other).zone_;
        }
        if !(*this).data_.is_null() {}
        (*this).data_ = (*other).data_;
        (*this).end_ = (*other).end_;
        (*this).capacity_ = (*other).capacity_;
        // {other.zone_} may stay.
        (*other).capacity_ = std::ptr::null_mut::<Trivial>();
        (*other).end_ = std::ptr::null_mut::<Trivial>();
        (*other).data_ = (*other).end_;
        this
    }
}

impl ZoneVector_usize {
    #[inline]
    pub unsafe fn resize(this: *mut Self, new_size: usize) {
        Self::EnsureCapacity(this, new_size);
        let new_end: *mut usize = (*this).data_.add(new_size);
        let mut p = (*this).end_;
        while p < new_end {
            Self::emplace_at(this, p);
            p = p.add(1);
        }
        (*this).end_ = new_end;
    }
}

impl ZoneVector_RpoNumber {
    #[inline]
    pub unsafe fn resize(this: *mut Self, new_size: usize) {
        Self::EnsureCapacity(this, new_size);
        let new_end: *mut RpoNumber = (*this).data_.add(new_size);
        let mut p = (*this).end_;
        while p < new_end {
            Self::emplace_at(this, p);
            p = p.add(1);
        }
        (*this).end_ = new_end;
    }
}

impl ZoneVector_CopyAssignable {
    #[inline]
    pub unsafe fn assign(this: *mut Self, new_size: usize, value: *const CopyAssignable) {
        if Self::capacity(this) >= new_size {
            let new_end: *mut CopyAssignable = (*this).data_.add(new_size);
            let assignable: *mut CopyAssignable = (*this).data_.add(Self::size(this).min(new_size));
            let mut p = (*this).data_;
            while p < assignable {
                Self::CopyingOverwrite(this, p, value);
                p = p.add(1);
            }
            let mut p = assignable;
            while p < new_end {
                Self::CopyToNewStorage(this, p, value);
                p = p.add(1);
            }
            let mut p = new_end;
            while p < (*this).end_ {
                CopyAssignable::dtor(p);
                p = p.add(1);
            }
            (*this).end_ = new_end;
        } else {
            Self::clear(this);
            Self::EnsureCapacity(this, new_size);
            let new_end: *mut CopyAssignable = (*this).data_.add(new_size);
            let mut p = (*this).data_;
            while p < new_end {
                Self::internal_emplace_at_CopyAssignable_ref_CopyAssignable_ptr_CopyAssignable_ref_594_94d30(
                    this, p, value,
                );
                p = p.add(1);
            }
            (*this).end_ = new_end;
        }
    }
}

impl ZoneVector_MoveAssignable {
    #[inline]
    pub unsafe fn assign(this: *mut Self, new_size: usize, value: *const MoveAssignable) {
        if Self::capacity(this) >= new_size {
            let new_end: *mut MoveAssignable = (*this).data_.add(new_size);
            let assignable: *mut MoveAssignable = (*this).data_.add(Self::size(this).min(new_size));
            let mut p = (*this).data_;
            while p < assignable {
                Self::CopyingOverwrite(this, p, value);
                p = p.add(1);
            }
            let mut p = assignable;
            while p < new_end {
                Self::CopyToNewStorage(this, p, value);
                p = p.add(1);
            }
            let mut p = new_end;
            while p < (*this).end_ {
                MoveAssignable::dtor(p);
                p = p.add(1);
            }
            (*this).end_ = new_end;
        } else {
            Self::clear(this);
            Self::EnsureCapacity(this, new_size);
            let new_end: *mut MoveAssignable = (*this).data_.add(new_size);
            let mut p = (*this).data_;
            while p < new_end {
                Self::internal_emplace_at_MoveAssignable_ref_MoveAssignable_ptr_MoveAssignable_ref_594_44bef(
                    this, p, value,
                );
                p = p.add(1);
            }
            (*this).end_ = new_end;
        }
    }
}

impl ZoneVector_NotAssignable {
    #[inline]
    pub unsafe fn assign(this: *mut Self, new_size: usize, value: *const NotAssignable) {
        if Self::capacity(this) >= new_size {
            let new_end: *mut NotAssignable = (*this).data_.add(new_size);
            let assignable: *mut NotAssignable = (*this).data_.add(Self::size(this).min(new_size));
            let mut p = (*this).data_;
            while p < assignable {
                Self::CopyingOverwrite(this, p, value);
                p = p.add(1);
            }
            let mut p = assignable;
            while p < new_end {
                Self::CopyToNewStorage(this, p, value);
                p = p.add(1);
            }
            let mut p = new_end;
            while p < (*this).end_ {
                NotAssignable::dtor(p);
                p = p.add(1);
            }
            (*this).end_ = new_end;
        } else {
            Self::clear(this);
            Self::EnsureCapacity(this, new_size);
            let new_end: *mut NotAssignable = (*this).data_.add(new_size);
            let mut p = (*this).data_;
            while p < new_end {
                Self::internal_emplace_at_NotAssignable_ref_NotAssignable_ptr_NotAssignable_ref_594_ff6b8(
                    this, p, value,
                );
                p = p.add(1);
            }
            (*this).end_ = new_end;
        }
    }
}

impl ZoneVector_Trivial {
    #[inline]
    pub unsafe fn assign(this: *mut Self, new_size: usize, value: *const Trivial) {
        if Self::capacity(this) >= new_size {
            let new_end: *mut Trivial = (*this).data_.add(new_size);
            let assignable: *mut Trivial = (*this).data_.add(Self::size(this).min(new_size));
            let mut p = (*this).data_;
            while p < assignable {
                Self::CopyingOverwrite(this, p, value);
                p = p.add(1);
            }
            let mut p = assignable;
            while p < new_end {
                Self::CopyToNewStorage(this, p, value);
                p = p.add(1);
            }
            (*this).end_ = new_end;
        } else {
            Self::clear(this);
            Self::EnsureCapacity(this, new_size);
            let new_end: *mut Trivial = (*this).data_.add(new_size);
            let mut p = (*this).data_;
            while p < new_end {
                Self::internal_emplace_at_Trivial_ref_Trivial_ptr_Trivial_ref_594_d157c(this, p, *value);
                p = p.add(1);
            }
            (*this).end_ = new_end;
        }
    }
}

impl ZoneVector_CopyAssignable {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let mut p = (*this).data_;
        while p < (*this).end_ {
            CopyAssignable::dtor(p);
            p = p.add(1);
        }
        (*this).end_ = (*this).data_;
    }
}

impl ZoneVector_MoveAssignable {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let mut p = (*this).data_;
        while p < (*this).end_ {
            MoveAssignable::dtor(p);
            p = p.add(1);
        }
        (*this).end_ = (*this).data_;
    }
}

impl ZoneVector_NotAssignable {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let mut p = (*this).data_;
        while p < (*this).end_ {
            NotAssignable::dtor(p);
            p = p.add(1);
        }
        (*this).end_ = (*this).data_;
    }
}

impl ZoneVector_Trivial {
    #[inline]
    pub unsafe fn clear(this: *mut Self) { (*this).end_ = (*this).data_; }
}

impl internal_ZoneVector_SnapshotData_ptr_23e63 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) { (*this).end_ = (*this).data_; }
}

impl internal_ZoneVector_SnapshotData_ptr_7f860 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) { (*this).end_ = (*this).data_; }
}

impl ZoneVector_2cf1 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) { (*this).end_ = (*this).data_; }
}

impl ZoneVector_a38c {
    #[inline]
    pub unsafe fn clear(this: *mut Self) { (*this).end_ = (*this).data_; }
}

impl ZoneVector_usize {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).data_) as usize }
}

impl ZoneVector_CopyAssignable {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).data_) as usize }
}

impl ZoneVector_MoveAssignable {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).data_) as usize }
}

impl ZoneVector_NotAssignable {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).data_) as usize }
}

impl ZoneVector_Trivial {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).data_) as usize }
}

impl internal_ZoneVector_BlockToClone_0a150 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).data_) as usize }
}

impl internal_ZoneVector_BlockToClone_af556 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).data_) as usize }
}

impl internal_ZoneVector_Entry_ptr_707ad {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).data_) as usize }
}

impl internal_ZoneVector_Entry_ptr_3aaf9 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).data_) as usize }
}

impl internal_ZoneVector_LogEntry_518d0 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).data_) as usize }
}

impl internal_ZoneVector_SnapshotData_ptr_23e63 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).data_) as usize }
}

impl internal_ZoneVector_LogEntry_dc227 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).data_) as usize }
}

impl internal_ZoneVector_LogEntry_7166d {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).data_) as usize }
}

impl internal_ZoneVector_SnapshotData_ptr_7f860 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).data_) as usize }
}

impl ZoneVector_2cf1 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).data_) as usize }
}

impl ZoneVector_a38c {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).data_) as usize }
}

impl ZoneVector_Case {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).data_) as usize }
}

impl internal_ZoneVector_Entry_ptr_8392b {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).data_) as usize }
}

impl ZoneVector_InstructionBlock_ptr {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).end_ == (*this).data_ }
}

impl internal_ZoneVector_BlockToClone_0a150 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).end_ == (*this).data_ }
}

impl internal_ZoneVector_BlockToClone_af556 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).end_ == (*this).data_ }
}

impl internal_ZoneVector_BlockToClone_8076e {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).end_ == (*this).data_ }
}

impl internal_ZoneVector_BlockToClone_5536e {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).end_ == (*this).data_ }
}

impl internal_ZoneVector_BlockToClone_a111a {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).end_ == (*this).data_ }
}

impl internal_ZoneVector_BlockToClone_1422c {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).end_ == (*this).data_ }
}

impl internal_ZoneVector_BlockToClone_58dc4 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).end_ == (*this).data_ }
}

impl internal_ZoneVector_BlockToClone_e074e {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).end_ == (*this).data_ }
}

impl internal_ZoneVector_BlockToClone_e531f {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).end_ == (*this).data_ }
}

impl internal_ZoneVector_BlockToClone_42353 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).end_ == (*this).data_ }
}

impl internal_ZoneVector_BlockToClone_f5f61 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).end_ == (*this).data_ }
}

impl internal_ZoneVector_BlockToClone_f1411 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).end_ == (*this).data_ }
}

impl internal_ZoneVector_BlockToClone_1f963 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).end_ == (*this).data_ }
}

impl internal_ZoneVector_BlockToClone_0b1d1 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).end_ == (*this).data_ }
}

impl internal_ZoneVector_BasicBlock_ptr_8d3f0 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).end_ == (*this).data_ }
}

impl ZoneVector_usize {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { rt::ptr_diff((*this).capacity_, (*this).data_) as usize }
}

impl ZoneVector_CopyAssignable {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { rt::ptr_diff((*this).capacity_, (*this).data_) as usize }
}

impl ZoneVector_MoveAssignable {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { rt::ptr_diff((*this).capacity_, (*this).data_) as usize }
}

impl ZoneVector_NotAssignable {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { rt::ptr_diff((*this).capacity_, (*this).data_) as usize }
}

impl ZoneVector_Trivial {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { rt::ptr_diff((*this).capacity_, (*this).data_) as usize }
}

impl internal_ZoneVector_BlockToClone_0a150 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { rt::ptr_diff((*this).capacity_, (*this).data_) as usize }
}

impl internal_ZoneVector_BlockToClone_af556 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { rt::ptr_diff((*this).capacity_, (*this).data_) as usize }
}

impl internal_ZoneVector_Entry_ptr_707ad {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { rt::ptr_diff((*this).capacity_, (*this).data_) as usize }
}

impl internal_ZoneVector_Entry_ptr_3aaf9 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { rt::ptr_diff((*this).capacity_, (*this).data_) as usize }
}

impl internal_ZoneVector_LogEntry_518d0 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { rt::ptr_diff((*this).capacity_, (*this).data_) as usize }
}

impl internal_ZoneVector_SnapshotData_ptr_23e63 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { rt::ptr_diff((*this).capacity_, (*this).data_) as usize }
}

impl internal_ZoneVector_LogEntry_7166d {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { rt::ptr_diff((*this).capacity_, (*this).data_) as usize }
}

impl internal_ZoneVector_SnapshotData_ptr_7f860 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { rt::ptr_diff((*this).capacity_, (*this).data_) as usize }
}

impl ZoneVector_2cf1 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { rt::ptr_diff((*this).capacity_, (*this).data_) as usize }
}

impl ZoneVector_a38c {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { rt::ptr_diff((*this).capacity_, (*this).data_) as usize }
}

impl ZoneVector_Case {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { rt::ptr_diff((*this).capacity_, (*this).data_) as usize }
}

impl internal_ZoneVector_Entry_ptr_8392b {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { rt::ptr_diff((*this).capacity_, (*this).data_) as usize }
}

impl ZoneVector_CopyAssignable {
    #[inline]
    pub unsafe fn reserve(this: *mut Self, new_cap: usize) { Self::EnsureCapacity(this, new_cap); }
}

impl ZoneVector_MoveAssignable {
    #[inline]
    pub unsafe fn reserve(this: *mut Self, new_cap: usize) { Self::EnsureCapacity(this, new_cap); }
}

impl ZoneVector_NotAssignable {
    #[inline]
    pub unsafe fn reserve(this: *mut Self, new_cap: usize) { Self::EnsureCapacity(this, new_cap); }
}

impl ZoneVector_Trivial {
    #[inline]
    pub unsafe fn reserve(this: *mut Self, new_cap: usize) { Self::EnsureCapacity(this, new_cap); }
}

impl ZoneVector_Case {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut SwitchOp_Case { (*this).data_ }
}

impl ZoneVector_CopyAssignable {
    #[inline]
    pub unsafe fn at(this: *mut Self, pos: usize) -> *mut CopyAssignable { (*this).data_.add(pos) }
}

impl ZoneVector_MoveAssignable {
    #[inline]
    pub unsafe fn at(this: *mut Self, pos: usize) -> *mut MoveAssignable { (*this).data_.add(pos) }
}

impl ZoneVector_NotAssignable {
    #[inline]
    pub unsafe fn at(this: *mut Self, pos: usize) -> *mut NotAssignable { (*this).data_.add(pos) }
}

impl ZoneVector_Trivial {
    #[inline]
    pub unsafe fn at(this: *mut Self, pos: usize) -> *mut Trivial { (*this).data_.add(pos) }
}

impl internal_ZoneVector_Entry_ptr_707ad {
    #[inline]
    pub unsafe fn at(
        this: *mut Self,
        pos: usize,
    ) -> *mut *mut turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_73d97 {
        (*this).data_.add(pos)
    }
}

impl internal_ZoneVector_Entry_ptr_3aaf9 {
    #[inline]
    pub unsafe fn at(
        this: *mut Self,
        pos: usize,
    ) -> *mut *mut turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_eedc8 {
        (*this).data_.add(pos)
    }
}

impl internal_ZoneVector_LogEntry_518d0 {
    #[inline]
    pub unsafe fn at(this: *mut Self, pos: usize) -> *mut SnapshotTable_bool_KeyData_LogEntry { (*this).data_.add(pos) }
}

impl internal_ZoneVector_LogEntry_7166d {
    #[inline]
    pub unsafe fn at(this: *mut Self, pos: usize) -> *mut SnapshotTable_i32_LogEntry { (*this).data_.add(pos) }
}

impl internal_ZoneVector_Entry_ptr_8392b {
    #[inline]
    pub unsafe fn at(this: *mut Self, pos: usize) -> *mut *mut ValueNumberingReducer_c194_Entry {
        (*this).data_.add(pos)
    }
}

impl ZoneVector_const_Entry_ptr {
    #[inline]
    pub unsafe fn at(this: *const Self, pos: usize) -> *const *const SourceTextModuleDescriptor_Entry {
        (*this).data_.add(pos)
    }
}

impl ZoneVector_Loop_ptr {
    #[inline]
    pub unsafe fn at(this: *const Self, pos: usize) -> *const *mut LoopTree_Loop { (*this).data_.add(pos) }
}

impl ZoneVector_CopyAssignable {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, pos: usize) -> *mut CopyAssignable { Self::at(this, pos) }
}

impl ZoneVector_MoveAssignable {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, pos: usize) -> *mut MoveAssignable { Self::at(this, pos) }
}

impl ZoneVector_NotAssignable {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, pos: usize) -> *mut NotAssignable { Self::at(this, pos) }
}

impl ZoneVector_Trivial {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, pos: usize) -> *mut Trivial { Self::at(this, pos) }
}

impl internal_ZoneVector_Entry_ptr_707ad {
    #[inline]
    pub unsafe fn op_index(
        this: *mut Self,
        pos: usize,
    ) -> *mut *mut turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_73d97 {
        Self::at(this, pos)
    }
}

impl internal_ZoneVector_Entry_ptr_3aaf9 {
    #[inline]
    pub unsafe fn op_index(
        this: *mut Self,
        pos: usize,
    ) -> *mut *mut turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_eedc8 {
        Self::at(this, pos)
    }
}

impl internal_ZoneVector_LogEntry_518d0 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, pos: usize) -> *mut SnapshotTable_bool_KeyData_LogEntry {
        Self::at(this, pos)
    }
}

impl internal_ZoneVector_LogEntry_7166d {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, pos: usize) -> *mut SnapshotTable_i32_LogEntry { Self::at(this, pos) }
}

impl internal_ZoneVector_Entry_ptr_8392b {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, pos: usize) -> *mut *mut ValueNumberingReducer_c194_Entry {
        Self::at(this, pos)
    }
}

impl ZoneVector_Loop_ptr {
    #[inline]
    pub unsafe fn op_index(this: *const Self, pos: usize) -> *const *mut LoopTree_Loop { Self::at(this, pos) }
}

impl internal_ZoneVector_BlockToClone_0a150 {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut GraphVisitor_cea6_BlockToClone { (*this).end_.sub(1) }
}

impl internal_ZoneVector_BlockToClone_af556 {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut GraphVisitor_e067_BlockToClone { (*this).end_.sub(1) }
}

impl internal_ZoneVector_BlockToClone_8076e {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut GraphVisitor_a699_BlockToClone { (*this).end_.sub(1) }
}

impl internal_ZoneVector_BlockToClone_5536e {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut GraphVisitor_2609_BlockToClone { (*this).end_.sub(1) }
}

impl internal_ZoneVector_BlockToClone_a111a {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut GraphVisitor_4e79_BlockToClone { (*this).end_.sub(1) }
}

impl internal_ZoneVector_BlockToClone_1422c {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut GraphVisitor_2a23_BlockToClone { (*this).end_.sub(1) }
}

impl internal_ZoneVector_BlockToClone_58dc4 {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut GraphVisitor_a230_BlockToClone { (*this).end_.sub(1) }
}

impl internal_ZoneVector_BlockToClone_e074e {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut GraphVisitor_3294_BlockToClone { (*this).end_.sub(1) }
}

impl internal_ZoneVector_BlockToClone_e531f {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut GraphVisitor_d639_BlockToClone { (*this).end_.sub(1) }
}

impl internal_ZoneVector_BlockToClone_42353 {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut GraphVisitor_24f2_BlockToClone { (*this).end_.sub(1) }
}

impl internal_ZoneVector_BlockToClone_f5f61 {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut GraphVisitor_161e_BlockToClone { (*this).end_.sub(1) }
}

impl internal_ZoneVector_BlockToClone_f1411 {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut GraphVisitor_f4f1_BlockToClone { (*this).end_.sub(1) }
}

impl internal_ZoneVector_BlockToClone_1f963 {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut GraphVisitor_eef9_BlockToClone { (*this).end_.sub(1) }
}

impl internal_ZoneVector_BlockToClone_0b1d1 {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut GraphVisitor_4c4c_BlockToClone { (*this).end_.sub(1) }
}

impl internal_ZoneVector_Entry_ptr_707ad {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut *mut turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_73d97 {
        (*this).end_.sub(1)
    }
}

impl internal_ZoneVector_Entry_ptr_3aaf9 {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut *mut turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_eedc8 {
        (*this).end_.sub(1)
    }
}

impl internal_ZoneVector_Entry_ptr_8392b {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut *mut ValueNumberingReducer_c194_Entry { (*this).end_.sub(1) }
}

impl internal_ZoneVector_BasicBlock_ptr_8d3f0 {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut *mut BasicBlock { (*this).end_.sub(1) }
}

impl ZoneVector_Instruction_ptr {
    #[inline]
    pub unsafe fn back_const(this: *const Self) -> *const *mut Instruction { (*this).end_.sub(1) }
}

impl ZoneVector_CopyAssignable {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut CopyAssignable { (*this).data_ }
}

impl ZoneVector_MoveAssignable {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut MoveAssignable { (*this).data_ }
}

impl ZoneVector_NotAssignable {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut NotAssignable { (*this).data_ }
}

impl ZoneVector_Trivial {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut Trivial { (*this).data_ }
}

impl internal_ZoneVector_SnapshotData_ptr_23e63 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut *mut SnapshotTable_bool_KeyData_SnapshotData { (*this).data_ }
}

impl internal_ZoneVector_SnapshotData_ptr_7f860 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut *mut SnapshotTable_i32_SnapshotData { (*this).data_ }
}

impl ZoneVector_2cf1 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut *mut SnapshotTableEntry_bool_KeyData { (*this).data_ }
}

impl ZoneVector_a38c {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut *mut SnapshotTableEntry_i32_NoKeyData { (*this).data_ }
}

impl ZoneVector_CopyAssignable {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut CopyAssignable { (*this).end_ }
}

impl ZoneVector_MoveAssignable {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut MoveAssignable { (*this).end_ }
}

impl ZoneVector_NotAssignable {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut NotAssignable { (*this).end_ }
}

impl ZoneVector_Trivial {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut Trivial { (*this).end_ }
}

impl internal_ZoneVector_SnapshotData_ptr_23e63 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut *mut SnapshotTable_bool_KeyData_SnapshotData { (*this).end_ }
}

impl internal_ZoneVector_SnapshotData_ptr_7f860 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut *mut SnapshotTable_i32_SnapshotData { (*this).end_ }
}

impl ZoneVector_2cf1 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut *mut SnapshotTableEntry_bool_KeyData { (*this).end_ }
}

impl ZoneVector_a38c {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut *mut SnapshotTableEntry_i32_NoKeyData { (*this).end_ }
}

impl internal_ZoneVector_SnapshotData_ptr_23e63 {
    #[inline]
    pub unsafe fn rbegin(this: *mut Self) -> __Cr_reverse_iterator_SnapshotData_ptr_ptr_7b149 {
        __Cr_make_reverse_iterator_SnapshotData_ptr_ptr_SnapshotData_ptr_ptr_306_312bf(Self::end(this))
    }
}

impl internal_ZoneVector_SnapshotData_ptr_7f860 {
    #[inline]
    pub unsafe fn rbegin(this: *mut Self) -> __Cr_reverse_iterator_SnapshotData_ptr_ptr_9bcf6 {
        __Cr_make_reverse_iterator_SnapshotData_ptr_ptr_SnapshotData_ptr_ptr_306_579f4(Self::end(this))
    }
}

impl internal_ZoneVector_SnapshotData_ptr_23e63 {
    #[inline]
    pub unsafe fn rend(this: *mut Self) -> __Cr_reverse_iterator_SnapshotData_ptr_ptr_7b149 {
        __Cr_make_reverse_iterator_SnapshotData_ptr_ptr_SnapshotData_ptr_ptr_306_312bf(Self::begin(this))
    }
}

impl internal_ZoneVector_SnapshotData_ptr_7f860 {
    #[inline]
    pub unsafe fn rend(this: *mut Self) -> __Cr_reverse_iterator_SnapshotData_ptr_ptr_9bcf6 {
        __Cr_make_reverse_iterator_SnapshotData_ptr_ptr_SnapshotData_ptr_ptr_306_579f4(Self::begin(this))
    }
}

impl internal_ZoneVector_SnapshotData_ptr_23e63 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, value: *const *mut SnapshotTable_bool_KeyData_SnapshotData) {
        Self::EnsureOneMoreCapacity(this);
        let v_1 = (*this).end_;
        (*this).end_ = v_1.add(1);
        Self::emplace_at_SnapshotData_ptr_ref(this, v_1, *value);
    }
}

impl internal_ZoneVector_SnapshotData_ptr_7f860 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, value: *const *mut SnapshotTable_i32_SnapshotData) {
        Self::EnsureOneMoreCapacity(this);
        let v_1 = (*this).end_;
        (*this).end_ = v_1.add(1);
        Self::emplace_at_SnapshotData_ptr_ref(this, v_1, *value);
    }
}

impl internal_ZoneVector_BlockToClone_0a150 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, value: *mut GraphVisitor_cea6_BlockToClone) {
        Self::emplace_back_BlockToClone(this, value);
    }
}

impl internal_ZoneVector_BlockToClone_af556 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, value: *mut GraphVisitor_e067_BlockToClone) {
        Self::emplace_back_BlockToClone(this, value);
    }
}

impl internal_ZoneVector_Entry_ptr_707ad {
    #[inline]
    pub unsafe fn push_back(
        this: *mut Self,
        value: *mut *mut turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_73d97,
    ) {
        Self::emplace_back_Entry_ptr(this, value);
    }
}

impl internal_ZoneVector_Entry_ptr_3aaf9 {
    #[inline]
    pub unsafe fn push_back(
        this: *mut Self,
        value: *mut *mut turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_eedc8,
    ) {
        Self::emplace_back_Entry_ptr(this, value);
    }
}

impl internal_ZoneVector_LogEntry_518d0 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, value: *mut SnapshotTable_bool_KeyData_LogEntry) {
        Self::emplace_back_LogEntry(this, value);
    }
}

impl internal_ZoneVector_LogEntry_7166d {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, value: *mut SnapshotTable_i32_LogEntry) {
        Self::emplace_back_LogEntry(this, value);
    }
}

impl ZoneVector_2cf1 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, value: *mut *mut SnapshotTableEntry_bool_KeyData) {
        Self::emplace_back_faca(this, value);
    }
}

impl ZoneVector_a38c {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, value: *mut *mut SnapshotTableEntry_i32_NoKeyData) {
        Self::emplace_back_2306(this, value);
    }
}

impl ZoneVector_Case {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, value: *mut SwitchOp_Case) { Self::emplace_back_Case(this, value); }
}

impl internal_ZoneVector_Entry_ptr_8392b {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, value: *mut *mut ValueNumberingReducer_c194_Entry) {
        Self::emplace_back_Entry_ptr(this, value);
    }
}

impl internal_ZoneVector_BlockToClone_0a150 {
    #[inline]
    pub unsafe fn pop_back(this: *mut Self) {
        (*this).end_ = (*this).end_.sub(1);
        (*this).end_;
    }
}

impl internal_ZoneVector_BlockToClone_af556 {
    #[inline]
    pub unsafe fn pop_back(this: *mut Self) {
        (*this).end_ = (*this).end_.sub(1);
        (*this).end_;
    }
}

impl internal_ZoneVector_BlockToClone_8076e {
    #[inline]
    pub unsafe fn pop_back(this: *mut Self) {
        (*this).end_ = (*this).end_.sub(1);
        (*this).end_;
    }
}

impl internal_ZoneVector_BlockToClone_5536e {
    #[inline]
    pub unsafe fn pop_back(this: *mut Self) {
        (*this).end_ = (*this).end_.sub(1);
        (*this).end_;
    }
}

impl internal_ZoneVector_BlockToClone_a111a {
    #[inline]
    pub unsafe fn pop_back(this: *mut Self) {
        (*this).end_ = (*this).end_.sub(1);
        (*this).end_;
    }
}

impl internal_ZoneVector_BlockToClone_1422c {
    #[inline]
    pub unsafe fn pop_back(this: *mut Self) {
        (*this).end_ = (*this).end_.sub(1);
        (*this).end_;
    }
}

impl internal_ZoneVector_BlockToClone_58dc4 {
    #[inline]
    pub unsafe fn pop_back(this: *mut Self) {
        (*this).end_ = (*this).end_.sub(1);
        (*this).end_;
    }
}

impl internal_ZoneVector_BlockToClone_e074e {
    #[inline]
    pub unsafe fn pop_back(this: *mut Self) {
        (*this).end_ = (*this).end_.sub(1);
        (*this).end_;
    }
}

impl internal_ZoneVector_BlockToClone_e531f {
    #[inline]
    pub unsafe fn pop_back(this: *mut Self) {
        (*this).end_ = (*this).end_.sub(1);
        (*this).end_;
    }
}

impl internal_ZoneVector_BlockToClone_42353 {
    #[inline]
    pub unsafe fn pop_back(this: *mut Self) {
        (*this).end_ = (*this).end_.sub(1);
        (*this).end_;
    }
}

impl internal_ZoneVector_BlockToClone_f5f61 {
    #[inline]
    pub unsafe fn pop_back(this: *mut Self) {
        (*this).end_ = (*this).end_.sub(1);
        (*this).end_;
    }
}

impl internal_ZoneVector_BlockToClone_f1411 {
    #[inline]
    pub unsafe fn pop_back(this: *mut Self) {
        (*this).end_ = (*this).end_.sub(1);
        (*this).end_;
    }
}

impl internal_ZoneVector_BlockToClone_1f963 {
    #[inline]
    pub unsafe fn pop_back(this: *mut Self) {
        (*this).end_ = (*this).end_.sub(1);
        (*this).end_;
    }
}

impl internal_ZoneVector_BlockToClone_0b1d1 {
    #[inline]
    pub unsafe fn pop_back(this: *mut Self) {
        (*this).end_ = (*this).end_.sub(1);
        (*this).end_;
    }
}

impl internal_ZoneVector_Entry_ptr_707ad {
    #[inline]
    pub unsafe fn pop_back(this: *mut Self) { (*this).end_ = (*this).end_.sub(1); }
}

impl internal_ZoneVector_Entry_ptr_3aaf9 {
    #[inline]
    pub unsafe fn pop_back(this: *mut Self) { (*this).end_ = (*this).end_.sub(1); }
}

impl internal_ZoneVector_Entry_ptr_8392b {
    #[inline]
    pub unsafe fn pop_back(this: *mut Self) { (*this).end_ = (*this).end_.sub(1); }
}

impl internal_ZoneVector_BlockToClone_0a150 {
    #[inline]
    pub unsafe fn emplace_back_BlockToClone(
        this: *mut Self,
        args: *mut GraphVisitor_cea6_BlockToClone,
    ) -> *mut GraphVisitor_cea6_BlockToClone {
        Self::EnsureOneMoreCapacity(this);
        let ptr: *mut GraphVisitor_cea6_BlockToClone = (*this).end_;
        (*this).end_ = ptr.add(1);
        rt::new_at(ptr, *args);
        ptr
    }
}

impl internal_ZoneVector_BlockToClone_af556 {
    #[inline]
    pub unsafe fn emplace_back_BlockToClone(
        this: *mut Self,
        args: *mut GraphVisitor_e067_BlockToClone,
    ) -> *mut GraphVisitor_e067_BlockToClone {
        Self::EnsureOneMoreCapacity(this);
        let ptr: *mut GraphVisitor_e067_BlockToClone = (*this).end_;
        (*this).end_ = ptr.add(1);
        rt::new_at(ptr, *args);
        ptr
    }
}

impl internal_ZoneVector_Entry_ptr_707ad {
    #[inline]
    pub unsafe fn emplace_back_Entry_ptr(
        this: *mut Self,
        args: *mut *mut turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_73d97,
    ) -> *mut *mut turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_73d97 {
        Self::EnsureOneMoreCapacity(this);
        let ptr: *mut *mut turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_73d97 = (*this).end_;
        (*this).end_ = ptr.add(1);
        rt::new_at(ptr, *args);
        ptr
    }
}

impl internal_ZoneVector_Entry_ptr_3aaf9 {
    #[inline]
    pub unsafe fn emplace_back_Entry_ptr(
        this: *mut Self,
        args: *mut *mut turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_eedc8,
    ) -> *mut *mut turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_eedc8 {
        Self::EnsureOneMoreCapacity(this);
        let ptr: *mut *mut turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_eedc8 = (*this).end_;
        (*this).end_ = ptr.add(1);
        rt::new_at(ptr, *args);
        ptr
    }
}

impl internal_ZoneVector_LogEntry_518d0 {
    #[inline]
    pub unsafe fn emplace_back_LogEntry(
        this: *mut Self,
        args: *mut SnapshotTable_bool_KeyData_LogEntry,
    ) -> *mut SnapshotTable_bool_KeyData_LogEntry {
        Self::EnsureOneMoreCapacity(this);
        let ptr: *mut SnapshotTable_bool_KeyData_LogEntry = (*this).end_;
        (*this).end_ = ptr.add(1);
        rt::new_at(ptr, *args);
        ptr
    }
}

impl internal_ZoneVector_LogEntry_7166d {
    #[inline]
    pub unsafe fn emplace_back_LogEntry(
        this: *mut Self,
        args: *mut SnapshotTable_i32_LogEntry,
    ) -> *mut SnapshotTable_i32_LogEntry {
        Self::EnsureOneMoreCapacity(this);
        let ptr: *mut SnapshotTable_i32_LogEntry = (*this).end_;
        (*this).end_ = ptr.add(1);
        rt::new_at(ptr, *args);
        ptr
    }
}

impl ZoneVector_2cf1 {
    #[inline]
    pub unsafe fn emplace_back_faca(
        this: *mut Self,
        args: *mut *mut SnapshotTableEntry_bool_KeyData,
    ) -> *mut *mut SnapshotTableEntry_bool_KeyData {
        Self::EnsureOneMoreCapacity(this);
        let ptr: *mut *mut SnapshotTableEntry_bool_KeyData = (*this).end_;
        (*this).end_ = ptr.add(1);
        rt::new_at(ptr, *args);
        ptr
    }
}

impl ZoneVector_a38c {
    #[inline]
    pub unsafe fn emplace_back_2306(
        this: *mut Self,
        args: *mut *mut SnapshotTableEntry_i32_NoKeyData,
    ) -> *mut *mut SnapshotTableEntry_i32_NoKeyData {
        Self::EnsureOneMoreCapacity(this);
        let ptr: *mut *mut SnapshotTableEntry_i32_NoKeyData = (*this).end_;
        (*this).end_ = ptr.add(1);
        rt::new_at(ptr, *args);
        ptr
    }
}

impl ZoneVector_Case {
    #[inline]
    pub unsafe fn emplace_back_Case(this: *mut Self, args: *mut SwitchOp_Case) -> *mut SwitchOp_Case {
        Self::EnsureOneMoreCapacity(this);
        let ptr: *mut SwitchOp_Case = (*this).end_;
        (*this).end_ = ptr.add(1);
        rt::new_at(ptr, *args);
        ptr
    }
}

impl internal_ZoneVector_Entry_ptr_8392b {
    #[inline]
    pub unsafe fn emplace_back_Entry_ptr(
        this: *mut Self,
        args: *mut *mut ValueNumberingReducer_c194_Entry,
    ) -> *mut *mut ValueNumberingReducer_c194_Entry {
        Self::EnsureOneMoreCapacity(this);
        let ptr: *mut *mut ValueNumberingReducer_c194_Entry = (*this).end_;
        (*this).end_ = ptr.add(1);
        rt::new_at(ptr, *args);
        ptr
    }
}

impl ZoneVector_RecGroup {
    #[inline]
    pub unsafe fn emplace_back_i32_ref_u32_ref(
        this: *mut Self,
        args: *mut i32,
        args_2: *mut u32,
    ) -> *mut WasmModuleBuilder_RecGroup {
        Self::EnsureOneMoreCapacity(this);
        let ptr: *mut WasmModuleBuilder_RecGroup = (*this).end_;
        (*this).end_ = ptr.add(1);
        rt::new_at(ptr, {
            let mut v_3 = rt::room!(WasmModuleBuilder_RecGroup);
            v_3.start_index = *args as u32;
            v_3.size = *args_2;
            v_3
        });
        ptr
    }
}

impl ZoneVector_CopyAssignable {
    #[inline]
    pub unsafe fn insert_3cd3(
        this: *mut Self,
        pos: *const CopyAssignable,
        first: *mut CopyAssignable,
        last: *mut CopyAssignable,
    ) -> *mut CopyAssignable {
        let count = rt::ptr_diff(last, first) as usize;
        let mut assignable: usize = 0;
        let position: *mut CopyAssignable = Self::PrepareForInsertion(this, pos, count, &raw mut assignable);
        Self::CopyingOverwrite_CopyAssignable_ptr(this, position, first, first.add(assignable));
        Self::CopyToNewStorage_CopyAssignable_ptr(this, position.add(assignable), first.add(assignable), last);
        position
    }
}

impl ZoneVector_MoveAssignable {
    #[inline]
    pub unsafe fn insert_5de8(
        this: *mut Self,
        pos: *const MoveAssignable,
        first: *mut MoveAssignable,
        last: *mut MoveAssignable,
    ) -> *mut MoveAssignable {
        let count = rt::ptr_diff(last, first) as usize;
        let mut assignable: usize = 0;
        let position: *mut MoveAssignable = Self::PrepareForInsertion(this, pos, count, &raw mut assignable);
        Self::CopyingOverwrite_MoveAssignable_ptr(this, position, first, first.add(assignable));
        Self::CopyToNewStorage_MoveAssignable_ptr(this, position.add(assignable), first.add(assignable), last);
        position
    }
}

impl ZoneVector_NotAssignable {
    #[inline]
    pub unsafe fn insert_5ac9(
        this: *mut Self,
        pos: *const NotAssignable,
        first: *mut NotAssignable,
        last: *mut NotAssignable,
    ) -> *mut NotAssignable {
        let count = rt::ptr_diff(last, first) as usize;
        let mut assignable: usize = 0;
        let position: *mut NotAssignable = Self::PrepareForInsertion(this, pos, count, &raw mut assignable);
        Self::CopyingOverwrite_NotAssignable_ptr(this, position, first, first.add(assignable));
        Self::CopyToNewStorage_NotAssignable_ptr(this, position.add(assignable), first.add(assignable), last);
        position
    }
}

impl ZoneVector_Trivial {
    #[inline]
    pub unsafe fn insert_Trivial_ptr_9235(
        this: *mut Self,
        pos: *const Trivial,
        first: *mut Trivial,
        last: *mut Trivial,
    ) -> *mut Trivial {
        let count = rt::ptr_diff(last, first) as usize;
        let mut assignable: usize = 0;
        let position: *mut Trivial = Self::PrepareForInsertion(this, pos, count, &raw mut assignable);
        MemCopy(position as *mut rt::c_void, first as *const rt::c_void, count.wrapping_mul(size_of::<Trivial>()));
        position
    }
}

impl IntVector {
    #[inline]
    pub unsafe fn insert(this: *mut Self, pos: *const i32, count: usize, value: *const i32) -> *mut i32 {
        let mut assignable: usize = 0;
        let position = Self::PrepareForInsertion(this, pos, count, &raw mut assignable);
        let mut dst = position;
        let mut stop: *mut i32 = dst.add(assignable);
        while dst < stop {
            Self::CopyingOverwrite(this, dst, value);
            dst = dst.add(1);
        }
        stop = position.add(count);
        while dst < stop {
            Self::internal_emplace_at_i32_ref_i32_ptr_i32_ref_594_8f7f8(this, dst, *value);
            dst = dst.add(1);
        }
        position
    }
}

impl ZoneVector_CopyAssignable {
    #[inline]
    pub unsafe fn insert(
        this: *mut Self,
        pos: *const CopyAssignable,
        count: usize,
        value: *const CopyAssignable,
    ) -> *mut CopyAssignable {
        let mut assignable: usize = 0;
        let position = Self::PrepareForInsertion(this, pos, count, &raw mut assignable);
        let mut dst = position;
        let mut stop: *mut CopyAssignable = dst.add(assignable);
        while dst < stop {
            Self::CopyingOverwrite(this, dst, value);
            dst = dst.add(1);
        }
        stop = position.add(count);
        while dst < stop {
            Self::internal_emplace_at_CopyAssignable_ref_CopyAssignable_ptr_CopyAssignable_ref_594_94d30(
                this, dst, value,
            );
            dst = dst.add(1);
        }
        position
    }
}

impl ZoneVector_MoveAssignable {
    #[inline]
    pub unsafe fn insert(
        this: *mut Self,
        pos: *const MoveAssignable,
        count: usize,
        value: *const MoveAssignable,
    ) -> *mut MoveAssignable {
        let mut assignable: usize = 0;
        let position = Self::PrepareForInsertion(this, pos, count, &raw mut assignable);
        let mut dst = position;
        let mut stop: *mut MoveAssignable = dst.add(assignable);
        while dst < stop {
            Self::CopyingOverwrite(this, dst, value);
            dst = dst.add(1);
        }
        stop = position.add(count);
        while dst < stop {
            Self::internal_emplace_at_MoveAssignable_ref_MoveAssignable_ptr_MoveAssignable_ref_594_44bef(
                this, dst, value,
            );
            dst = dst.add(1);
        }
        position
    }
}

impl ZoneVector_NotAssignable {
    #[inline]
    pub unsafe fn insert(
        this: *mut Self,
        pos: *const NotAssignable,
        count: usize,
        value: *const NotAssignable,
    ) -> *mut NotAssignable {
        let mut assignable: usize = 0;
        let position = Self::PrepareForInsertion(this, pos, count, &raw mut assignable);
        let mut dst = position;
        let mut stop: *mut NotAssignable = dst.add(assignable);
        while dst < stop {
            Self::CopyingOverwrite(this, dst, value);
            dst = dst.add(1);
        }
        stop = position.add(count);
        while dst < stop {
            Self::internal_emplace_at_NotAssignable_ref_NotAssignable_ptr_NotAssignable_ref_594_ff6b8(this, dst, value);
            dst = dst.add(1);
        }
        position
    }
}

impl ZoneVector_Trivial {
    #[inline]
    pub unsafe fn insert(this: *mut Self, pos: *const Trivial, count: usize, value: *const Trivial) -> *mut Trivial {
        let mut assignable: usize = 0;
        let position = Self::PrepareForInsertion(this, pos, count, &raw mut assignable);
        let mut dst = position;
        let mut stop: *mut Trivial = dst.add(assignable);
        while dst < stop {
            Self::CopyingOverwrite(this, dst, value);
            dst = dst.add(1);
        }
        stop = position.add(count);
        while dst < stop {
            Self::internal_emplace_at_Trivial_ref_Trivial_ptr_Trivial_ref_594_d157c(this, dst, *value);
            dst = dst.add(1);
        }
        position
    }
}

impl ZoneVector_CopyAssignable {
    #[inline]
    pub unsafe fn erase(this: *mut Self, pos: *const CopyAssignable) -> *mut CopyAssignable {
        if pos == Self::end(this) as *const CopyAssignable {
            return pos as *mut CopyAssignable;
        }
        Self::erase_usize(this, pos, 1)
    }
}

impl ZoneVector_MoveAssignable {
    #[inline]
    pub unsafe fn erase(this: *mut Self, pos: *const MoveAssignable) -> *mut MoveAssignable {
        if pos == Self::end(this) as *const MoveAssignable {
            return pos as *mut MoveAssignable;
        }
        Self::erase_usize(this, pos, 1)
    }
}

impl ZoneVector_NotAssignable {
    #[inline]
    pub unsafe fn erase(this: *mut Self, pos: *const NotAssignable) -> *mut NotAssignable {
        if pos == Self::end(this) as *const NotAssignable {
            return pos as *mut NotAssignable;
        }
        Self::erase_usize(this, pos, 1)
    }
}

impl ZoneVector_Trivial {
    #[inline]
    pub unsafe fn erase(this: *mut Self, pos: *const Trivial) -> *mut Trivial {
        if pos == Self::end(this) as *const Trivial {
            return pos as *mut Trivial;
        }
        Self::erase_usize(this, pos, 1)
    }
}

impl ZoneVector_CopyAssignable {
    #[inline]
    pub unsafe fn erase_CopyAssignable_ptr(
        this: *mut Self,
        first: *const CopyAssignable,
        last: *const CopyAssignable,
    ) -> *mut CopyAssignable {
        if first == last {
            return first as *mut CopyAssignable;
        }
        Self::erase_usize(this, first, rt::ptr_diff(last, first) as usize)
    }
}

impl ZoneVector_MoveAssignable {
    #[inline]
    pub unsafe fn erase_MoveAssignable_ptr(
        this: *mut Self,
        first: *const MoveAssignable,
        last: *const MoveAssignable,
    ) -> *mut MoveAssignable {
        if first == last {
            return first as *mut MoveAssignable;
        }
        Self::erase_usize(this, first, rt::ptr_diff(last, first) as usize)
    }
}

impl ZoneVector_NotAssignable {
    #[inline]
    pub unsafe fn erase_NotAssignable_ptr(
        this: *mut Self,
        first: *const NotAssignable,
        last: *const NotAssignable,
    ) -> *mut NotAssignable {
        if first == last {
            return first as *mut NotAssignable;
        }
        Self::erase_usize(this, first, rt::ptr_diff(last, first) as usize)
    }
}

impl ZoneVector_Trivial {
    #[inline]
    pub unsafe fn erase_Trivial_ptr(this: *mut Self, first: *const Trivial, last: *const Trivial) -> *mut Trivial {
        if first == last {
            return first as *mut Trivial;
        }
        Self::erase_usize(this, first, rt::ptr_diff(last, first) as usize)
    }
}

impl ZoneVector_usize {
    pub const kMinCapacity: usize = 2;
}

impl ZoneVector_CopyAssignable {
    pub const kMinCapacity: usize = 2;
}

impl ZoneVector_MoveAssignable {
    pub const kMinCapacity: usize = 2;
}

impl ZoneVector_NotAssignable {
    pub const kMinCapacity: usize = 2;
}

impl ZoneVector_Trivial {
    pub const kMinCapacity: usize = 2;
}

impl internal_ZoneVector_BlockToClone_0a150 {
    pub const kMinCapacity: usize = 2;
}

impl internal_ZoneVector_BlockToClone_af556 {
    pub const kMinCapacity: usize = 2;
}

impl internal_ZoneVector_Entry_ptr_707ad {
    pub const kMinCapacity: usize = 2;
}

impl internal_ZoneVector_Entry_ptr_3aaf9 {
    pub const kMinCapacity: usize = 2;
}

impl internal_ZoneVector_LogEntry_518d0 {
    pub const kMinCapacity: usize = 2;
}

impl internal_ZoneVector_SnapshotData_ptr_23e63 {
    pub const kMinCapacity: usize = 2;
}

impl internal_ZoneVector_LogEntry_7166d {
    pub const kMinCapacity: usize = 2;
}

impl internal_ZoneVector_SnapshotData_ptr_7f860 {
    pub const kMinCapacity: usize = 2;
}

impl ZoneVector_2cf1 {
    pub const kMinCapacity: usize = 2;
}

impl ZoneVector_a38c {
    pub const kMinCapacity: usize = 2;
}

impl ZoneVector_Case {
    pub const kMinCapacity: usize = 2;
}

impl internal_ZoneVector_Entry_ptr_8392b {
    pub const kMinCapacity: usize = 2;
}

impl ZoneVector_usize {
    #[inline]
    pub unsafe fn NewCapacity(this: *mut Self, minimum: usize) -> usize {
        // We can ignore possible overflow here: on 32-bit platforms, if the
        // multiplication overflows, there's no better way to handle it than
        // relying on the "new_capacity < minimum" check; in particular, a
        // saturating multiplication would make no sense. On 64-bit platforms,
        // overflow is effectively impossible anyway.
        let new_capacity: usize =
            if (*this).data_ == (*this).capacity_ { Self::kMinCapacity } else { Self::capacity(this).wrapping_mul(2) };
        if new_capacity < minimum { minimum } else { new_capacity }
    }
}

impl ZoneVector_CopyAssignable {
    #[inline]
    pub unsafe fn NewCapacity(this: *mut Self, minimum: usize) -> usize {
        // We can ignore possible overflow here: on 32-bit platforms, if the
        // multiplication overflows, there's no better way to handle it than
        // relying on the "new_capacity < minimum" check; in particular, a
        // saturating multiplication would make no sense. On 64-bit platforms,
        // overflow is effectively impossible anyway.
        let new_capacity: usize =
            if (*this).data_ == (*this).capacity_ { Self::kMinCapacity } else { Self::capacity(this).wrapping_mul(2) };
        if new_capacity < minimum { minimum } else { new_capacity }
    }
}

impl ZoneVector_MoveAssignable {
    #[inline]
    pub unsafe fn NewCapacity(this: *mut Self, minimum: usize) -> usize {
        // We can ignore possible overflow here: on 32-bit platforms, if the
        // multiplication overflows, there's no better way to handle it than
        // relying on the "new_capacity < minimum" check; in particular, a
        // saturating multiplication would make no sense. On 64-bit platforms,
        // overflow is effectively impossible anyway.
        let new_capacity: usize =
            if (*this).data_ == (*this).capacity_ { Self::kMinCapacity } else { Self::capacity(this).wrapping_mul(2) };
        if new_capacity < minimum { minimum } else { new_capacity }
    }
}

impl ZoneVector_NotAssignable {
    #[inline]
    pub unsafe fn NewCapacity(this: *mut Self, minimum: usize) -> usize {
        // We can ignore possible overflow here: on 32-bit platforms, if the
        // multiplication overflows, there's no better way to handle it than
        // relying on the "new_capacity < minimum" check; in particular, a
        // saturating multiplication would make no sense. On 64-bit platforms,
        // overflow is effectively impossible anyway.
        let new_capacity: usize =
            if (*this).data_ == (*this).capacity_ { Self::kMinCapacity } else { Self::capacity(this).wrapping_mul(2) };
        if new_capacity < minimum { minimum } else { new_capacity }
    }
}

impl ZoneVector_Trivial {
    #[inline]
    pub unsafe fn NewCapacity(this: *mut Self, minimum: usize) -> usize {
        // We can ignore possible overflow here: on 32-bit platforms, if the
        // multiplication overflows, there's no better way to handle it than
        // relying on the "new_capacity < minimum" check; in particular, a
        // saturating multiplication would make no sense. On 64-bit platforms,
        // overflow is effectively impossible anyway.
        let new_capacity: usize =
            if (*this).data_ == (*this).capacity_ { Self::kMinCapacity } else { Self::capacity(this).wrapping_mul(2) };
        if new_capacity < minimum { minimum } else { new_capacity }
    }
}

impl internal_ZoneVector_BlockToClone_0a150 {
    #[inline]
    pub unsafe fn NewCapacity(this: *mut Self, minimum: usize) -> usize {
        // We can ignore possible overflow here: on 32-bit platforms, if the
        // multiplication overflows, there's no better way to handle it than
        // relying on the "new_capacity < minimum" check; in particular, a
        // saturating multiplication would make no sense. On 64-bit platforms,
        // overflow is effectively impossible anyway.
        let new_capacity: usize =
            if (*this).data_ == (*this).capacity_ { Self::kMinCapacity } else { Self::capacity(this).wrapping_mul(2) };
        if new_capacity < minimum { minimum } else { new_capacity }
    }
}

impl internal_ZoneVector_BlockToClone_af556 {
    #[inline]
    pub unsafe fn NewCapacity(this: *mut Self, minimum: usize) -> usize {
        // We can ignore possible overflow here: on 32-bit platforms, if the
        // multiplication overflows, there's no better way to handle it than
        // relying on the "new_capacity < minimum" check; in particular, a
        // saturating multiplication would make no sense. On 64-bit platforms,
        // overflow is effectively impossible anyway.
        let new_capacity: usize =
            if (*this).data_ == (*this).capacity_ { Self::kMinCapacity } else { Self::capacity(this).wrapping_mul(2) };
        if new_capacity < minimum { minimum } else { new_capacity }
    }
}

impl internal_ZoneVector_Entry_ptr_707ad {
    #[inline]
    pub unsafe fn NewCapacity(this: *mut Self, minimum: usize) -> usize {
        // We can ignore possible overflow here: on 32-bit platforms, if the
        // multiplication overflows, there's no better way to handle it than
        // relying on the "new_capacity < minimum" check; in particular, a
        // saturating multiplication would make no sense. On 64-bit platforms,
        // overflow is effectively impossible anyway.
        let new_capacity: usize =
            if (*this).data_ == (*this).capacity_ { Self::kMinCapacity } else { Self::capacity(this).wrapping_mul(2) };
        if new_capacity < minimum { minimum } else { new_capacity }
    }
}

impl internal_ZoneVector_Entry_ptr_3aaf9 {
    #[inline]
    pub unsafe fn NewCapacity(this: *mut Self, minimum: usize) -> usize {
        // We can ignore possible overflow here: on 32-bit platforms, if the
        // multiplication overflows, there's no better way to handle it than
        // relying on the "new_capacity < minimum" check; in particular, a
        // saturating multiplication would make no sense. On 64-bit platforms,
        // overflow is effectively impossible anyway.
        let new_capacity: usize =
            if (*this).data_ == (*this).capacity_ { Self::kMinCapacity } else { Self::capacity(this).wrapping_mul(2) };
        if new_capacity < minimum { minimum } else { new_capacity }
    }
}

impl internal_ZoneVector_LogEntry_518d0 {
    #[inline]
    pub unsafe fn NewCapacity(this: *mut Self, minimum: usize) -> usize {
        // We can ignore possible overflow here: on 32-bit platforms, if the
        // multiplication overflows, there's no better way to handle it than
        // relying on the "new_capacity < minimum" check; in particular, a
        // saturating multiplication would make no sense. On 64-bit platforms,
        // overflow is effectively impossible anyway.
        let new_capacity: usize =
            if (*this).data_ == (*this).capacity_ { Self::kMinCapacity } else { Self::capacity(this).wrapping_mul(2) };
        if new_capacity < minimum { minimum } else { new_capacity }
    }
}

impl internal_ZoneVector_SnapshotData_ptr_23e63 {
    #[inline]
    pub unsafe fn NewCapacity(this: *mut Self, minimum: usize) -> usize {
        // We can ignore possible overflow here: on 32-bit platforms, if the
        // multiplication overflows, there's no better way to handle it than
        // relying on the "new_capacity < minimum" check; in particular, a
        // saturating multiplication would make no sense. On 64-bit platforms,
        // overflow is effectively impossible anyway.
        let new_capacity: usize =
            if (*this).data_ == (*this).capacity_ { Self::kMinCapacity } else { Self::capacity(this).wrapping_mul(2) };
        if new_capacity < minimum { minimum } else { new_capacity }
    }
}

impl internal_ZoneVector_LogEntry_7166d {
    #[inline]
    pub unsafe fn NewCapacity(this: *mut Self, minimum: usize) -> usize {
        // We can ignore possible overflow here: on 32-bit platforms, if the
        // multiplication overflows, there's no better way to handle it than
        // relying on the "new_capacity < minimum" check; in particular, a
        // saturating multiplication would make no sense. On 64-bit platforms,
        // overflow is effectively impossible anyway.
        let new_capacity: usize =
            if (*this).data_ == (*this).capacity_ { Self::kMinCapacity } else { Self::capacity(this).wrapping_mul(2) };
        if new_capacity < minimum { minimum } else { new_capacity }
    }
}

impl internal_ZoneVector_SnapshotData_ptr_7f860 {
    #[inline]
    pub unsafe fn NewCapacity(this: *mut Self, minimum: usize) -> usize {
        // We can ignore possible overflow here: on 32-bit platforms, if the
        // multiplication overflows, there's no better way to handle it than
        // relying on the "new_capacity < minimum" check; in particular, a
        // saturating multiplication would make no sense. On 64-bit platforms,
        // overflow is effectively impossible anyway.
        let new_capacity: usize =
            if (*this).data_ == (*this).capacity_ { Self::kMinCapacity } else { Self::capacity(this).wrapping_mul(2) };
        if new_capacity < minimum { minimum } else { new_capacity }
    }
}

impl ZoneVector_2cf1 {
    #[inline]
    pub unsafe fn NewCapacity(this: *mut Self, minimum: usize) -> usize {
        // We can ignore possible overflow here: on 32-bit platforms, if the
        // multiplication overflows, there's no better way to handle it than
        // relying on the "new_capacity < minimum" check; in particular, a
        // saturating multiplication would make no sense. On 64-bit platforms,
        // overflow is effectively impossible anyway.
        let new_capacity: usize =
            if (*this).data_ == (*this).capacity_ { Self::kMinCapacity } else { Self::capacity(this).wrapping_mul(2) };
        if new_capacity < minimum { minimum } else { new_capacity }
    }
}

impl ZoneVector_a38c {
    #[inline]
    pub unsafe fn NewCapacity(this: *mut Self, minimum: usize) -> usize {
        // We can ignore possible overflow here: on 32-bit platforms, if the
        // multiplication overflows, there's no better way to handle it than
        // relying on the "new_capacity < minimum" check; in particular, a
        // saturating multiplication would make no sense. On 64-bit platforms,
        // overflow is effectively impossible anyway.
        let new_capacity: usize =
            if (*this).data_ == (*this).capacity_ { Self::kMinCapacity } else { Self::capacity(this).wrapping_mul(2) };
        if new_capacity < minimum { minimum } else { new_capacity }
    }
}

impl ZoneVector_Case {
    #[inline]
    pub unsafe fn NewCapacity(this: *mut Self, minimum: usize) -> usize {
        // We can ignore possible overflow here: on 32-bit platforms, if the
        // multiplication overflows, there's no better way to handle it than
        // relying on the "new_capacity < minimum" check; in particular, a
        // saturating multiplication would make no sense. On 64-bit platforms,
        // overflow is effectively impossible anyway.
        let new_capacity: usize =
            if (*this).data_ == (*this).capacity_ { Self::kMinCapacity } else { Self::capacity(this).wrapping_mul(2) };
        if new_capacity < minimum { minimum } else { new_capacity }
    }
}

impl internal_ZoneVector_Entry_ptr_8392b {
    #[inline]
    pub unsafe fn NewCapacity(this: *mut Self, minimum: usize) -> usize {
        // We can ignore possible overflow here: on 32-bit platforms, if the
        // multiplication overflows, there's no better way to handle it than
        // relying on the "new_capacity < minimum" check; in particular, a
        // saturating multiplication would make no sense. On 64-bit platforms,
        // overflow is effectively impossible anyway.
        let new_capacity: usize =
            if (*this).data_ == (*this).capacity_ { Self::kMinCapacity } else { Self::capacity(this).wrapping_mul(2) };
        if new_capacity < minimum { minimum } else { new_capacity }
    }
}

impl internal_ZoneVector_BlockToClone_0a150 {
    #[inline(always)]
    pub unsafe fn EnsureOneMoreCapacity(this: *mut Self) {
        if (*this).end_ < (*this).capacity_ {
            return;
        }
        Self::Grow(this, Self::capacity(this).wrapping_add(1));
    }
}

impl internal_ZoneVector_BlockToClone_af556 {
    #[inline(always)]
    pub unsafe fn EnsureOneMoreCapacity(this: *mut Self) {
        if (*this).end_ < (*this).capacity_ {
            return;
        }
        Self::Grow(this, Self::capacity(this).wrapping_add(1));
    }
}

impl internal_ZoneVector_Entry_ptr_707ad {
    #[inline(always)]
    pub unsafe fn EnsureOneMoreCapacity(this: *mut Self) {
        if (*this).end_ < (*this).capacity_ {
            return;
        }
        Self::Grow(this, Self::capacity(this).wrapping_add(1));
    }
}

impl internal_ZoneVector_Entry_ptr_3aaf9 {
    #[inline(always)]
    pub unsafe fn EnsureOneMoreCapacity(this: *mut Self) {
        if (*this).end_ < (*this).capacity_ {
            return;
        }
        Self::Grow(this, Self::capacity(this).wrapping_add(1));
    }
}

impl internal_ZoneVector_LogEntry_518d0 {
    #[inline(always)]
    pub unsafe fn EnsureOneMoreCapacity(this: *mut Self) {
        if (*this).end_ < (*this).capacity_ {
            return;
        }
        Self::Grow(this, Self::capacity(this).wrapping_add(1));
    }
}

impl internal_ZoneVector_SnapshotData_ptr_23e63 {
    #[inline(always)]
    pub unsafe fn EnsureOneMoreCapacity(this: *mut Self) {
        if (*this).end_ < (*this).capacity_ {
            return;
        }
        Self::Grow(this, Self::capacity(this).wrapping_add(1));
    }
}

impl internal_ZoneVector_LogEntry_7166d {
    #[inline(always)]
    pub unsafe fn EnsureOneMoreCapacity(this: *mut Self) {
        if (*this).end_ < (*this).capacity_ {
            return;
        }
        Self::Grow(this, Self::capacity(this).wrapping_add(1));
    }
}

impl internal_ZoneVector_SnapshotData_ptr_7f860 {
    #[inline(always)]
    pub unsafe fn EnsureOneMoreCapacity(this: *mut Self) {
        if (*this).end_ < (*this).capacity_ {
            return;
        }
        Self::Grow(this, Self::capacity(this).wrapping_add(1));
    }
}

impl ZoneVector_2cf1 {
    #[inline(always)]
    pub unsafe fn EnsureOneMoreCapacity(this: *mut Self) {
        if (*this).end_ < (*this).capacity_ {
            return;
        }
        Self::Grow(this, Self::capacity(this).wrapping_add(1));
    }
}

impl ZoneVector_a38c {
    #[inline(always)]
    pub unsafe fn EnsureOneMoreCapacity(this: *mut Self) {
        if (*this).end_ < (*this).capacity_ {
            return;
        }
        Self::Grow(this, Self::capacity(this).wrapping_add(1));
    }
}

impl ZoneVector_Case {
    #[inline(always)]
    pub unsafe fn EnsureOneMoreCapacity(this: *mut Self) {
        if (*this).end_ < (*this).capacity_ {
            return;
        }
        Self::Grow(this, Self::capacity(this).wrapping_add(1));
    }
}

impl internal_ZoneVector_Entry_ptr_8392b {
    #[inline(always)]
    pub unsafe fn EnsureOneMoreCapacity(this: *mut Self) {
        if (*this).end_ < (*this).capacity_ {
            return;
        }
        Self::Grow(this, Self::capacity(this).wrapping_add(1));
    }
}

impl ZoneVector_usize {
    #[inline(always)]
    pub unsafe fn EnsureCapacity(this: *mut Self, minimum: usize) {
        if minimum <= Self::capacity(this) {
            return;
        }
        Self::Grow(this, minimum);
    }
}

impl ZoneVector_CopyAssignable {
    #[inline(always)]
    pub unsafe fn EnsureCapacity(this: *mut Self, minimum: usize) {
        if minimum <= Self::capacity(this) {
            return;
        }
        Self::Grow(this, minimum);
    }
}

impl ZoneVector_MoveAssignable {
    #[inline(always)]
    pub unsafe fn EnsureCapacity(this: *mut Self, minimum: usize) {
        if minimum <= Self::capacity(this) {
            return;
        }
        Self::Grow(this, minimum);
    }
}

impl ZoneVector_NotAssignable {
    #[inline(always)]
    pub unsafe fn EnsureCapacity(this: *mut Self, minimum: usize) {
        if minimum <= Self::capacity(this) {
            return;
        }
        Self::Grow(this, minimum);
    }
}

impl ZoneVector_Trivial {
    #[inline(always)]
    pub unsafe fn EnsureCapacity(this: *mut Self, minimum: usize) {
        if minimum <= Self::capacity(this) {
            return;
        }
        Self::Grow(this, minimum);
    }
}

impl ZoneVector_CopyAssignable {
    #[inline(always)]
    pub unsafe fn CopyToNewStorage(this: *mut Self, dst: *mut CopyAssignable, src: *const CopyAssignable) {
        Self::internal_emplace_at_CopyAssignable_ref_CopyAssignable_ptr_CopyAssignable_ref_594_94d30(this, dst, src);
    }
}

impl ZoneVector_MoveAssignable {
    #[inline(always)]
    pub unsafe fn CopyToNewStorage(this: *mut Self, dst: *mut MoveAssignable, src: *const MoveAssignable) {
        Self::internal_emplace_at_MoveAssignable_ref_MoveAssignable_ptr_MoveAssignable_ref_594_44bef(this, dst, src);
    }
}

impl ZoneVector_NotAssignable {
    #[inline(always)]
    pub unsafe fn CopyToNewStorage(this: *mut Self, dst: *mut NotAssignable, src: *const NotAssignable) {
        Self::internal_emplace_at_NotAssignable_ref_NotAssignable_ptr_NotAssignable_ref_594_ff6b8(this, dst, src);
    }
}

impl ZoneVector_Trivial {
    #[inline(always)]
    pub unsafe fn CopyToNewStorage(this: *mut Self, dst: *mut Trivial, src: *const Trivial) {
        Self::internal_emplace_at_Trivial_ref_Trivial_ptr_Trivial_ref_594_d157c(this, dst, *src);
    }
}

impl ZoneVector_CopyAssignable {
    #[inline(always)]
    pub unsafe fn MoveToNewStorage(this: *mut Self, dst: *mut CopyAssignable, src: *mut CopyAssignable) {
        Self::CopyToNewStorage(this, dst, src);
    }
}

impl ZoneVector_MoveAssignable {
    #[inline(always)]
    pub unsafe fn MoveToNewStorage(this: *mut Self, dst: *mut MoveAssignable, src: *mut MoveAssignable) {
        Self::emplace_at_MoveAssignable(this, dst, src);
    }
}

impl ZoneVector_NotAssignable {
    #[inline(always)]
    pub unsafe fn MoveToNewStorage(this: *mut Self, dst: *mut NotAssignable, src: *mut NotAssignable) {
        Self::CopyToNewStorage(this, dst, src);
    }
}

impl ZoneVector_CopyAssignable {
    #[inline(always)]
    pub unsafe fn CopyingOverwrite(this: *mut Self, dst: *mut CopyAssignable, src: *const CopyAssignable) {
        *dst = *src;
    }
}

impl ZoneVector_MoveAssignable {
    #[inline(always)]
    pub unsafe fn CopyingOverwrite(this: *mut Self, dst: *mut MoveAssignable, src: *const MoveAssignable) {
        MoveAssignable::dtor(dst);
        Self::CopyToNewStorage(this, dst, src);
    }
}

impl ZoneVector_NotAssignable {
    #[inline(always)]
    pub unsafe fn CopyingOverwrite(this: *mut Self, dst: *mut NotAssignable, src: *const NotAssignable) {
        NotAssignable::dtor(dst);
        Self::CopyToNewStorage(this, dst, src);
    }
}

impl ZoneVector_Trivial {
    #[inline(always)]
    pub unsafe fn CopyingOverwrite(this: *mut Self, dst: *mut Trivial, src: *const Trivial) { *dst = *src; }
}

impl ZoneVector_CopyAssignable {
    #[inline(always)]
    pub unsafe fn MovingOverwrite(this: *mut Self, dst: *mut CopyAssignable, src: *mut CopyAssignable) {
        Self::CopyingOverwrite(this, dst, src);
    }
}

impl ZoneVector_MoveAssignable {
    #[inline(always)]
    pub unsafe fn MovingOverwrite(this: *mut Self, dst: *mut MoveAssignable, src: *mut MoveAssignable) {
        MoveAssignable::op_assign(dst, src);
    }
}

impl ZoneVector_NotAssignable {
    #[inline(always)]
    pub unsafe fn MovingOverwrite(this: *mut Self, dst: *mut NotAssignable, src: *mut NotAssignable) {
        Self::CopyingOverwrite(this, dst, src);
    }
}

impl ZoneVector_CopyAssignable {
    #[inline(always)]
    pub unsafe fn CopyToNewStorage_CopyAssignable_ptr(
        this: *mut Self,
        mut dst: *mut CopyAssignable,
        mut src: *const CopyAssignable,
        src_end: *const CopyAssignable,
    ) {
        while src < src_end {
            Self::CopyToNewStorage(this, dst, src);
            dst = dst.add(1);
            src = src.add(1);
        }
    }
}

impl ZoneVector_MoveAssignable {
    #[inline(always)]
    pub unsafe fn CopyToNewStorage_MoveAssignable_ptr(
        this: *mut Self,
        mut dst: *mut MoveAssignable,
        mut src: *const MoveAssignable,
        src_end: *const MoveAssignable,
    ) {
        while src < src_end {
            Self::CopyToNewStorage(this, dst, src);
            dst = dst.add(1);
            src = src.add(1);
        }
    }
}

impl ZoneVector_NotAssignable {
    #[inline(always)]
    pub unsafe fn CopyToNewStorage_NotAssignable_ptr(
        this: *mut Self,
        mut dst: *mut NotAssignable,
        mut src: *const NotAssignable,
        src_end: *const NotAssignable,
    ) {
        while src < src_end {
            Self::CopyToNewStorage(this, dst, src);
            dst = dst.add(1);
            src = src.add(1);
        }
    }
}

impl ZoneVector_Trivial {
    #[inline(always)]
    pub unsafe fn CopyToNewStorage_Trivial_ptr(
        this: *mut Self,
        dst: *mut Trivial,
        src: *const Trivial,
        src_end: *const Trivial,
    ) {
        MemCopy(
            dst as *mut rt::c_void,
            src as *const rt::c_void,
            (rt::ptr_diff(src_end, src) as usize).wrapping_mul(size_of::<Trivial>()),
        );
    }
}

impl ZoneVector_usize {
    #[inline(always)]
    pub unsafe fn MoveToNewStorage(this: *mut Self, dst: *mut usize, src: *mut usize, src_end: *const usize) {
        MemCopy(
            dst as *mut rt::c_void,
            src as *const rt::c_void,
            (rt::ptr_diff(src_end, src) as usize).wrapping_mul(size_of::<usize>()),
        );
    }
}

impl ZoneVector_CopyAssignable {
    #[inline(always)]
    pub unsafe fn MoveToNewStorage_CopyAssignable_ptr(
        this: *mut Self,
        mut dst: *mut CopyAssignable,
        mut src: *mut CopyAssignable,
        src_end: *const CopyAssignable,
    ) {
        while (src as *const CopyAssignable) < src_end {
            Self::MoveToNewStorage(this, dst, src);
            CopyAssignable::dtor(src);
            dst = dst.add(1);
            src = src.add(1);
        }
    }
}

impl ZoneVector_MoveAssignable {
    #[inline(always)]
    pub unsafe fn MoveToNewStorage_MoveAssignable_ptr(
        this: *mut Self,
        mut dst: *mut MoveAssignable,
        mut src: *mut MoveAssignable,
        src_end: *const MoveAssignable,
    ) {
        while (src as *const MoveAssignable) < src_end {
            Self::MoveToNewStorage(this, dst, src);
            MoveAssignable::dtor(src);
            dst = dst.add(1);
            src = src.add(1);
        }
    }
}

impl ZoneVector_NotAssignable {
    #[inline(always)]
    pub unsafe fn MoveToNewStorage_NotAssignable_ptr(
        this: *mut Self,
        mut dst: *mut NotAssignable,
        mut src: *mut NotAssignable,
        src_end: *const NotAssignable,
    ) {
        while (src as *const NotAssignable) < src_end {
            Self::MoveToNewStorage(this, dst, src);
            NotAssignable::dtor(src);
            dst = dst.add(1);
            src = src.add(1);
        }
    }
}

impl ZoneVector_Trivial {
    #[inline(always)]
    pub unsafe fn MoveToNewStorage(this: *mut Self, dst: *mut Trivial, src: *mut Trivial, src_end: *const Trivial) {
        MemCopy(
            dst as *mut rt::c_void,
            src as *const rt::c_void,
            (rt::ptr_diff(src_end, src) as usize).wrapping_mul(size_of::<Trivial>()),
        );
    }
}

impl internal_ZoneVector_BlockToClone_0a150 {
    #[inline(always)]
    pub unsafe fn MoveToNewStorage(
        this: *mut Self,
        dst: *mut GraphVisitor_cea6_BlockToClone,
        src: *mut GraphVisitor_cea6_BlockToClone,
        src_end: *const GraphVisitor_cea6_BlockToClone,
    ) {
        MemCopy(
            dst as *mut rt::c_void,
            src as *const rt::c_void,
            (rt::ptr_diff(src_end, src) as usize).wrapping_mul(size_of::<GraphVisitor_cea6_BlockToClone>()),
        );
    }
}

impl internal_ZoneVector_BlockToClone_af556 {
    #[inline(always)]
    pub unsafe fn MoveToNewStorage(
        this: *mut Self,
        dst: *mut GraphVisitor_e067_BlockToClone,
        src: *mut GraphVisitor_e067_BlockToClone,
        src_end: *const GraphVisitor_e067_BlockToClone,
    ) {
        MemCopy(
            dst as *mut rt::c_void,
            src as *const rt::c_void,
            (rt::ptr_diff(src_end, src) as usize).wrapping_mul(size_of::<GraphVisitor_e067_BlockToClone>()),
        );
    }
}

impl internal_ZoneVector_Entry_ptr_707ad {
    #[inline(always)]
    pub unsafe fn MoveToNewStorage(
        this: *mut Self,
        dst: *mut *mut turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_73d97,
        src: *mut *mut turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_73d97,
        src_end: *const *mut turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_73d97,
    ) {
        MemCopy(
            dst as *mut rt::c_void,
            src as *const rt::c_void,
            (rt::ptr_diff(src_end, src) as usize)
                .wrapping_mul(size_of::<*mut turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_73d97>()),
        );
    }
}

impl internal_ZoneVector_Entry_ptr_3aaf9 {
    #[inline(always)]
    pub unsafe fn MoveToNewStorage(
        this: *mut Self,
        dst: *mut *mut turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_eedc8,
        src: *mut *mut turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_eedc8,
        src_end: *const *mut turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_eedc8,
    ) {
        MemCopy(
            dst as *mut rt::c_void,
            src as *const rt::c_void,
            (rt::ptr_diff(src_end, src) as usize)
                .wrapping_mul(size_of::<*mut turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_eedc8>()),
        );
    }
}

impl internal_ZoneVector_LogEntry_518d0 {
    #[inline(always)]
    pub unsafe fn MoveToNewStorage(
        this: *mut Self,
        dst: *mut SnapshotTable_bool_KeyData_LogEntry,
        src: *mut SnapshotTable_bool_KeyData_LogEntry,
        src_end: *const SnapshotTable_bool_KeyData_LogEntry,
    ) {
        MemCopy(
            dst as *mut rt::c_void,
            src as *const rt::c_void,
            (rt::ptr_diff(src_end, src) as usize).wrapping_mul(size_of::<SnapshotTable_bool_KeyData_LogEntry>()),
        );
    }
}

impl internal_ZoneVector_SnapshotData_ptr_23e63 {
    #[inline(always)]
    pub unsafe fn MoveToNewStorage(
        this: *mut Self,
        dst: *mut *mut SnapshotTable_bool_KeyData_SnapshotData,
        src: *mut *mut SnapshotTable_bool_KeyData_SnapshotData,
        src_end: *const *mut SnapshotTable_bool_KeyData_SnapshotData,
    ) {
        MemCopy(
            dst as *mut rt::c_void,
            src as *const rt::c_void,
            (rt::ptr_diff(src_end, src) as usize)
                .wrapping_mul(size_of::<*mut SnapshotTable_bool_KeyData_SnapshotData>()),
        );
    }
}

impl internal_ZoneVector_LogEntry_7166d {
    #[inline(always)]
    pub unsafe fn MoveToNewStorage(
        this: *mut Self,
        dst: *mut SnapshotTable_i32_LogEntry,
        src: *mut SnapshotTable_i32_LogEntry,
        src_end: *const SnapshotTable_i32_LogEntry,
    ) {
        MemCopy(
            dst as *mut rt::c_void,
            src as *const rt::c_void,
            (rt::ptr_diff(src_end, src) as usize).wrapping_mul(size_of::<SnapshotTable_i32_LogEntry>()),
        );
    }
}

impl internal_ZoneVector_SnapshotData_ptr_7f860 {
    #[inline(always)]
    pub unsafe fn MoveToNewStorage(
        this: *mut Self,
        dst: *mut *mut SnapshotTable_i32_SnapshotData,
        src: *mut *mut SnapshotTable_i32_SnapshotData,
        src_end: *const *mut SnapshotTable_i32_SnapshotData,
    ) {
        MemCopy(
            dst as *mut rt::c_void,
            src as *const rt::c_void,
            (rt::ptr_diff(src_end, src) as usize).wrapping_mul(size_of::<*mut SnapshotTable_i32_SnapshotData>()),
        );
    }
}

impl ZoneVector_2cf1 {
    #[inline(always)]
    pub unsafe fn MoveToNewStorage(
        this: *mut Self,
        dst: *mut *mut SnapshotTableEntry_bool_KeyData,
        src: *mut *mut SnapshotTableEntry_bool_KeyData,
        src_end: *const *mut SnapshotTableEntry_bool_KeyData,
    ) {
        MemCopy(
            dst as *mut rt::c_void,
            src as *const rt::c_void,
            (rt::ptr_diff(src_end, src) as usize).wrapping_mul(size_of::<*mut SnapshotTableEntry_bool_KeyData>()),
        );
    }
}

impl ZoneVector_a38c {
    #[inline(always)]
    pub unsafe fn MoveToNewStorage(
        this: *mut Self,
        dst: *mut *mut SnapshotTableEntry_i32_NoKeyData,
        src: *mut *mut SnapshotTableEntry_i32_NoKeyData,
        src_end: *const *mut SnapshotTableEntry_i32_NoKeyData,
    ) {
        MemCopy(
            dst as *mut rt::c_void,
            src as *const rt::c_void,
            (rt::ptr_diff(src_end, src) as usize).wrapping_mul(size_of::<*mut SnapshotTableEntry_i32_NoKeyData>()),
        );
    }
}

impl ZoneVector_Case {
    #[inline(always)]
    pub unsafe fn MoveToNewStorage(
        this: *mut Self,
        dst: *mut SwitchOp_Case,
        src: *mut SwitchOp_Case,
        src_end: *const SwitchOp_Case,
    ) {
        MemCopy(
            dst as *mut rt::c_void,
            src as *const rt::c_void,
            (rt::ptr_diff(src_end, src) as usize).wrapping_mul(size_of::<SwitchOp_Case>()),
        );
    }
}

impl internal_ZoneVector_Entry_ptr_8392b {
    #[inline(always)]
    pub unsafe fn MoveToNewStorage(
        this: *mut Self,
        dst: *mut *mut ValueNumberingReducer_c194_Entry,
        src: *mut *mut ValueNumberingReducer_c194_Entry,
        src_end: *const *mut ValueNumberingReducer_c194_Entry,
    ) {
        MemCopy(
            dst as *mut rt::c_void,
            src as *const rt::c_void,
            (rt::ptr_diff(src_end, src) as usize).wrapping_mul(size_of::<*mut ValueNumberingReducer_c194_Entry>()),
        );
    }
}

impl ZoneVector_CopyAssignable {
    #[inline(always)]
    pub unsafe fn CopyingOverwrite_CopyAssignable_ptr(
        this: *mut Self,
        mut dst: *mut CopyAssignable,
        mut src: *const CopyAssignable,
        src_end: *const CopyAssignable,
    ) {
        while src < src_end {
            Self::CopyingOverwrite(this, dst, src);
            dst = dst.add(1);
            src = src.add(1);
        }
    }
}

impl ZoneVector_MoveAssignable {
    #[inline(always)]
    pub unsafe fn CopyingOverwrite_MoveAssignable_ptr(
        this: *mut Self,
        mut dst: *mut MoveAssignable,
        mut src: *const MoveAssignable,
        src_end: *const MoveAssignable,
    ) {
        while src < src_end {
            Self::CopyingOverwrite(this, dst, src);
            dst = dst.add(1);
            src = src.add(1);
        }
    }
}

impl ZoneVector_NotAssignable {
    #[inline(always)]
    pub unsafe fn CopyingOverwrite_NotAssignable_ptr(
        this: *mut Self,
        mut dst: *mut NotAssignable,
        mut src: *const NotAssignable,
        src_end: *const NotAssignable,
    ) {
        while src < src_end {
            Self::CopyingOverwrite(this, dst, src);
            dst = dst.add(1);
            src = src.add(1);
        }
    }
}

impl ZoneVector_CopyAssignable {
    #[inline(always)]
    pub unsafe fn MovingOverwrite_CopyAssignable_ptr(
        this: *mut Self,
        mut dst: *mut CopyAssignable,
        mut src: *mut CopyAssignable,
        src_end: *const CopyAssignable,
    ) {
        while (src as *const CopyAssignable) < src_end {
            Self::MovingOverwrite(this, dst, src);
            dst = dst.add(1);
            src = src.add(1);
        }
    }
}

impl ZoneVector_MoveAssignable {
    #[inline(always)]
    pub unsafe fn MovingOverwrite_MoveAssignable_ptr(
        this: *mut Self,
        mut dst: *mut MoveAssignable,
        mut src: *mut MoveAssignable,
        src_end: *const MoveAssignable,
    ) {
        while (src as *const MoveAssignable) < src_end {
            Self::MovingOverwrite(this, dst, src);
            dst = dst.add(1);
            src = src.add(1);
        }
    }
}

impl ZoneVector_NotAssignable {
    #[inline(always)]
    pub unsafe fn MovingOverwrite_NotAssignable_ptr(
        this: *mut Self,
        mut dst: *mut NotAssignable,
        mut src: *mut NotAssignable,
        src_end: *const NotAssignable,
    ) {
        while (src as *const NotAssignable) < src_end {
            Self::MovingOverwrite(this, dst, src);
            dst = dst.add(1);
            src = src.add(1);
        }
    }
}

impl ZoneVector_Trivial {
    #[inline(always)]
    pub unsafe fn MovingOverwrite(this: *mut Self, dst: *mut Trivial, src: *mut Trivial, src_end: *const Trivial) {
        MemMove(
            dst as *mut rt::c_void,
            src as *const rt::c_void,
            (rt::ptr_diff(src_end, src) as usize).wrapping_mul(size_of::<Trivial>()),
        );
    }
}

impl ZoneVector_usize {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self, minimum: usize) {
        let old_data = (*this).data_;
        let old_end = (*this).end_;
        let old_size = Self::size(this);
        let new_capacity = Self::NewCapacity(this, minimum);
        (*this).data_ = Zone::AllocateArray_usize_usize_array((*this).zone_, new_capacity);
        (*this).end_ = (*this).data_.add(old_size);
        if !old_data.is_null() {
            Self::MoveToNewStorage(this, (*this).data_, old_data, old_end);
        }
        (*this).capacity_ = (*this).data_.add(new_capacity);
    }
}

impl ZoneVector_CopyAssignable {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self, minimum: usize) {
        let old_data = (*this).data_;
        let old_end = (*this).end_;
        let old_size = Self::size(this);
        let new_capacity = Self::NewCapacity(this, minimum);
        (*this).data_ = Zone::AllocateArray_CopyAssignable_9e1c((*this).zone_, new_capacity);
        (*this).end_ = (*this).data_.add(old_size);
        if !old_data.is_null() {
            Self::MoveToNewStorage_CopyAssignable_ptr(this, (*this).data_, old_data, old_end);
        }
        (*this).capacity_ = (*this).data_.add(new_capacity);
    }
}

impl ZoneVector_MoveAssignable {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self, minimum: usize) {
        let old_data = (*this).data_;
        let old_end = (*this).end_;
        let old_size = Self::size(this);
        let new_capacity = Self::NewCapacity(this, minimum);
        (*this).data_ = Zone::AllocateArray_MoveAssignable_a22f((*this).zone_, new_capacity);
        (*this).end_ = (*this).data_.add(old_size);
        if !old_data.is_null() {
            Self::MoveToNewStorage_MoveAssignable_ptr(this, (*this).data_, old_data, old_end);
        }
        (*this).capacity_ = (*this).data_.add(new_capacity);
    }
}

impl ZoneVector_NotAssignable {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self, minimum: usize) {
        let old_data = (*this).data_;
        let old_end = (*this).end_;
        let old_size = Self::size(this);
        let new_capacity = Self::NewCapacity(this, minimum);
        (*this).data_ = Zone::AllocateArray_NotAssignable_ac57((*this).zone_, new_capacity);
        (*this).end_ = (*this).data_.add(old_size);
        if !old_data.is_null() {
            Self::MoveToNewStorage_NotAssignable_ptr(this, (*this).data_, old_data, old_end);
        }
        (*this).capacity_ = (*this).data_.add(new_capacity);
    }
}

impl ZoneVector_Trivial {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self, minimum: usize) {
        let old_data = (*this).data_;
        let old_end = (*this).end_;
        let old_size = Self::size(this);
        let new_capacity = Self::NewCapacity(this, minimum);
        (*this).data_ = Zone::AllocateArray_Trivial_Trivial_array((*this).zone_, new_capacity);
        (*this).end_ = (*this).data_.add(old_size);
        if !old_data.is_null() {
            Self::MoveToNewStorage(this, (*this).data_, old_data, old_end);
        }
        (*this).capacity_ = (*this).data_.add(new_capacity);
    }
}

impl internal_ZoneVector_BlockToClone_0a150 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self, minimum: usize) {
        let old_data = (*this).data_;
        let old_end = (*this).end_;
        let old_size = Self::size(this);
        let new_capacity = Self::NewCapacity(this, minimum);
        (*this).data_ =
            Zone::internal_AllocateArray_BlockToClone_BlockToClone_array_usize_115_4ae55((*this).zone_, new_capacity);
        (*this).end_ = (*this).data_.add(old_size);
        if !old_data.is_null() {
            Self::MoveToNewStorage(this, (*this).data_, old_data, old_end);
        }
        (*this).capacity_ = (*this).data_.add(new_capacity);
    }
}

impl internal_ZoneVector_BlockToClone_af556 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self, minimum: usize) {
        let old_data = (*this).data_;
        let old_end = (*this).end_;
        let old_size = Self::size(this);
        let new_capacity = Self::NewCapacity(this, minimum);
        (*this).data_ =
            Zone::internal_AllocateArray_BlockToClone_BlockToClone_array_usize_115_ba91e((*this).zone_, new_capacity);
        (*this).end_ = (*this).data_.add(old_size);
        if !old_data.is_null() {
            Self::MoveToNewStorage(this, (*this).data_, old_data, old_end);
        }
        (*this).capacity_ = (*this).data_.add(new_capacity);
    }
}

impl internal_ZoneVector_Entry_ptr_707ad {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self, minimum: usize) {
        let old_data = (*this).data_;
        let old_end = (*this).end_;
        let old_size = Self::size(this);
        let new_capacity = Self::NewCapacity(this, minimum);
        (*this).data_ =
            Zone::internal_AllocateArray_Entry_ptr_Entry_ptr_array_usize_115_afbda((*this).zone_, new_capacity);
        (*this).end_ = (*this).data_.add(old_size);
        if !old_data.is_null() {
            Self::MoveToNewStorage(this, (*this).data_, old_data, old_end);
        }
        (*this).capacity_ = (*this).data_.add(new_capacity);
    }
}

impl internal_ZoneVector_Entry_ptr_3aaf9 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self, minimum: usize) {
        let old_data = (*this).data_;
        let old_end = (*this).end_;
        let old_size = Self::size(this);
        let new_capacity = Self::NewCapacity(this, minimum);
        (*this).data_ =
            Zone::internal_AllocateArray_Entry_ptr_Entry_ptr_array_usize_115_79dc6((*this).zone_, new_capacity);
        (*this).end_ = (*this).data_.add(old_size);
        if !old_data.is_null() {
            Self::MoveToNewStorage(this, (*this).data_, old_data, old_end);
        }
        (*this).capacity_ = (*this).data_.add(new_capacity);
    }
}

impl internal_ZoneVector_LogEntry_518d0 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self, minimum: usize) {
        let old_data = (*this).data_;
        let old_end = (*this).end_;
        let old_size = Self::size(this);
        let new_capacity = Self::NewCapacity(this, minimum);
        (*this).data_ =
            Zone::internal_AllocateArray_LogEntry_LogEntry_array_usize_115_ee86a((*this).zone_, new_capacity);
        (*this).end_ = (*this).data_.add(old_size);
        if !old_data.is_null() {
            Self::MoveToNewStorage(this, (*this).data_, old_data, old_end);
        }
        (*this).capacity_ = (*this).data_.add(new_capacity);
    }
}

impl internal_ZoneVector_SnapshotData_ptr_23e63 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self, minimum: usize) {
        let old_data = (*this).data_;
        let old_end = (*this).end_;
        let old_size = Self::size(this);
        let new_capacity = Self::NewCapacity(this, minimum);
        (*this).data_ = Zone::AllocateArray_SnapshotData_ptr_8361((*this).zone_, new_capacity);
        (*this).end_ = (*this).data_.add(old_size);
        if !old_data.is_null() {
            Self::MoveToNewStorage(this, (*this).data_, old_data, old_end);
        }
        (*this).capacity_ = (*this).data_.add(new_capacity);
    }
}

impl internal_ZoneVector_LogEntry_7166d {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self, minimum: usize) {
        let old_data = (*this).data_;
        let old_end = (*this).end_;
        let old_size = Self::size(this);
        let new_capacity = Self::NewCapacity(this, minimum);
        (*this).data_ =
            Zone::internal_AllocateArray_LogEntry_LogEntry_array_usize_115_328bf((*this).zone_, new_capacity);
        (*this).end_ = (*this).data_.add(old_size);
        if !old_data.is_null() {
            Self::MoveToNewStorage(this, (*this).data_, old_data, old_end);
        }
        (*this).capacity_ = (*this).data_.add(new_capacity);
    }
}

impl internal_ZoneVector_SnapshotData_ptr_7f860 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self, minimum: usize) {
        let old_data = (*this).data_;
        let old_end = (*this).end_;
        let old_size = Self::size(this);
        let new_capacity = Self::NewCapacity(this, minimum);
        (*this).data_ = Zone::AllocateArray_SnapshotData_ptr_b1f6((*this).zone_, new_capacity);
        (*this).end_ = (*this).data_.add(old_size);
        if !old_data.is_null() {
            Self::MoveToNewStorage(this, (*this).data_, old_data, old_end);
        }
        (*this).capacity_ = (*this).data_.add(new_capacity);
    }
}

impl ZoneVector_2cf1 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self, minimum: usize) {
        let old_data = (*this).data_;
        let old_end = (*this).end_;
        let old_size = Self::size(this);
        let new_capacity = Self::NewCapacity(this, minimum);
        (*this).data_ = Zone::AllocateArray_a11f((*this).zone_, new_capacity);
        (*this).end_ = (*this).data_.add(old_size);
        if !old_data.is_null() {
            Self::MoveToNewStorage(this, (*this).data_, old_data, old_end);
        }
        (*this).capacity_ = (*this).data_.add(new_capacity);
    }
}

impl ZoneVector_a38c {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self, minimum: usize) {
        let old_data = (*this).data_;
        let old_end = (*this).end_;
        let old_size = Self::size(this);
        let new_capacity = Self::NewCapacity(this, minimum);
        (*this).data_ = Zone::AllocateArray_7d2b((*this).zone_, new_capacity);
        (*this).end_ = (*this).data_.add(old_size);
        if !old_data.is_null() {
            Self::MoveToNewStorage(this, (*this).data_, old_data, old_end);
        }
        (*this).capacity_ = (*this).data_.add(new_capacity);
    }
}

impl ZoneVector_Case {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self, minimum: usize) {
        let old_data = (*this).data_;
        let old_end = (*this).end_;
        let old_size = Self::size(this);
        let new_capacity = Self::NewCapacity(this, minimum);
        (*this).data_ = Zone::AllocateArray_Case_Case_array((*this).zone_, new_capacity);
        (*this).end_ = (*this).data_.add(old_size);
        if !old_data.is_null() {
            Self::MoveToNewStorage(this, (*this).data_, old_data, old_end);
        }
        (*this).capacity_ = (*this).data_.add(new_capacity);
    }
}

impl internal_ZoneVector_Entry_ptr_8392b {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self, minimum: usize) {
        let old_data = (*this).data_;
        let old_end = (*this).end_;
        let old_size = Self::size(this);
        let new_capacity = Self::NewCapacity(this, minimum);
        (*this).data_ =
            Zone::internal_AllocateArray_Entry_ptr_Entry_ptr_array_usize_115_1b76e((*this).zone_, new_capacity);
        (*this).end_ = (*this).data_.add(old_size);
        if !old_data.is_null() {
            Self::MoveToNewStorage(this, (*this).data_, old_data, old_end);
        }
        (*this).capacity_ = (*this).data_.add(new_capacity);
    }
}

impl IntVector {
    #[inline]
    pub unsafe fn PrepareForInsertion(
        this: *mut Self,
        pos: *const i32,
        count: usize,
        assignable: *mut usize,
    ) -> *mut i32 {
        rt::check!(
            usize::MAX.wrapping_sub(Self::size(this)) >= count,
            V8_Fatal,
            c"std::numeric_limits<size_t>::max() - size() >= count"
        );
        let index = rt::ptr_diff(pos, (*this).data_) as usize;
        let to_shift = rt::ptr_diff(Self::end(this), pos) as usize;
        if Self::capacity(this) < Self::size(this).wrapping_add(count) {
            *assignable = 0;
            let old_data = (*this).data_;
            let old_end = (*this).end_;
            let old_size = Self::size(this);
            let new_capacity = Self::NewCapacity(this, old_size.wrapping_add(count));
            (*this).data_ = Zone::AllocateArray_i32_i32_array((*this).zone_, new_capacity);
            (*this).end_ = (*this).data_.add(old_size).add(count);
            if !old_data.is_null() {
                Self::MoveToNewStorage(this, (*this).data_, old_data, pos);
                Self::MoveToNewStorage(this, (*this).data_.add(index).add(count), pos as *mut i32, old_end);
            }
            (*this).capacity_ = (*this).data_.add(new_capacity);
        } else {
            // There are two interesting cases: we're inserting more elements
            // than we're shifting (top), or the other way round (bottom).
            //
            // Old: [ABCDEFGHIJ___________]
            //       <--used--><--empty-->
            //
            // Case 1: index=7, count=8, to_shift=3
            // New: [ABCDEFGaaacccccHIJ___]
            //              <-><------>
            //               ↑    ↑ to be in-place constructed
            //               ↑
            //               assignable_slots
            //
            // Case 2: index=3, count=3, to_shift=7
            // New: [ABCaaaDEFGHIJ________]
            //          <-----><->
            //             ↑    ↑ to be in-place constructed
            //             ↑
            //             This range can be assigned. We report the first 3
            //             as {assignable_slots} to the caller, and use the other 4
            //             in the loop below.
            // Observe that the number of old elements that are moved to the
            // new end by in-place construction always equals {assignable_slots}.
            let assignable_slots: usize = to_shift.min(count);
            *assignable = assignable_slots;
            if to_shift > 0 {
                rt::memmove(
                    pos.add(count) as *mut rt::c_void,
                    pos as *const rt::c_void,
                    to_shift.wrapping_mul(size_of::<i32>()),
                );
            }
            (*this).end_ = (*this).end_.add(count);
            return (*this).data_.add(index);
        }
        (*this).data_.add(index)
    }
}

impl ZoneVector_CopyAssignable {
    #[inline]
    pub unsafe fn PrepareForInsertion(
        this: *mut Self,
        pos: *const CopyAssignable,
        count: usize,
        assignable: *mut usize,
    ) -> *mut CopyAssignable {
        rt::check!(
            usize::MAX.wrapping_sub(Self::size(this)) >= count,
            V8_Fatal,
            c"std::numeric_limits<size_t>::max() - size() >= count"
        );
        let index = rt::ptr_diff(pos, (*this).data_) as usize;
        let to_shift = rt::ptr_diff(Self::end(this), pos) as usize;
        if Self::capacity(this) < Self::size(this).wrapping_add(count) {
            *assignable = 0;
            let old_data = (*this).data_;
            let old_end = (*this).end_;
            let old_size = Self::size(this);
            let new_capacity = Self::NewCapacity(this, old_size.wrapping_add(count));
            (*this).data_ = Zone::AllocateArray_CopyAssignable_9e1c((*this).zone_, new_capacity);
            (*this).end_ = (*this).data_.add(old_size).add(count);
            if !old_data.is_null() {
                Self::MoveToNewStorage_CopyAssignable_ptr(this, (*this).data_, old_data, pos);
                Self::MoveToNewStorage_CopyAssignable_ptr(
                    this,
                    (*this).data_.add(index).add(count),
                    pos as *mut CopyAssignable,
                    old_end,
                );
            }
            (*this).capacity_ = (*this).data_.add(new_capacity);
        } else {
            // There are two interesting cases: we're inserting more elements
            // than we're shifting (top), or the other way round (bottom).
            //
            // Old: [ABCDEFGHIJ___________]
            //       <--used--><--empty-->
            //
            // Case 1: index=7, count=8, to_shift=3
            // New: [ABCDEFGaaacccccHIJ___]
            //              <-><------>
            //               ↑    ↑ to be in-place constructed
            //               ↑
            //               assignable_slots
            //
            // Case 2: index=3, count=3, to_shift=7
            // New: [ABCaaaDEFGHIJ________]
            //          <-----><->
            //             ↑    ↑ to be in-place constructed
            //             ↑
            //             This range can be assigned. We report the first 3
            //             as {assignable_slots} to the caller, and use the other 4
            //             in the loop below.
            // Observe that the number of old elements that are moved to the
            // new end by in-place construction always equals {assignable_slots}.
            let assignable_slots: usize = to_shift.min(count);
            *assignable = assignable_slots;
            // Construct elements in previously-unused area ("HIJ" in the example
            // above). This frees up assignable slots.
            let mut dst: *mut CopyAssignable = (*this).end_.add(count);
            let mut src = (*this).end_;
            let stop: *mut CopyAssignable = dst.offset((assignable_slots as isize).wrapping_neg());
            while dst > stop {
                dst = dst.sub(1);
                src = src.sub(1);
                Self::MoveToNewStorage(this, dst, src);
            }
            while src as *const CopyAssignable > pos {
                dst = dst.sub(1);
                src = src.sub(1);
                Self::MovingOverwrite(this, dst, src);
            }
            // Not destructing {src} here because that'll happen either in a
            // future iteration (when that spot becomes {dst}) or in {insert()}.
            (*this).end_ = (*this).end_.add(count);
        }
        (*this).data_.add(index)
    }
}

impl ZoneVector_MoveAssignable {
    #[inline]
    pub unsafe fn PrepareForInsertion(
        this: *mut Self,
        pos: *const MoveAssignable,
        count: usize,
        assignable: *mut usize,
    ) -> *mut MoveAssignable {
        rt::check!(
            usize::MAX.wrapping_sub(Self::size(this)) >= count,
            V8_Fatal,
            c"std::numeric_limits<size_t>::max() - size() >= count"
        );
        let index = rt::ptr_diff(pos, (*this).data_) as usize;
        let to_shift = rt::ptr_diff(Self::end(this), pos) as usize;
        if Self::capacity(this) < Self::size(this).wrapping_add(count) {
            *assignable = 0;
            let old_data = (*this).data_;
            let old_end = (*this).end_;
            let old_size = Self::size(this);
            let new_capacity = Self::NewCapacity(this, old_size.wrapping_add(count));
            (*this).data_ = Zone::AllocateArray_MoveAssignable_a22f((*this).zone_, new_capacity);
            (*this).end_ = (*this).data_.add(old_size).add(count);
            if !old_data.is_null() {
                Self::MoveToNewStorage_MoveAssignable_ptr(this, (*this).data_, old_data, pos);
                Self::MoveToNewStorage_MoveAssignable_ptr(
                    this,
                    (*this).data_.add(index).add(count),
                    pos as *mut MoveAssignable,
                    old_end,
                );
            }
            (*this).capacity_ = (*this).data_.add(new_capacity);
        } else {
            // There are two interesting cases: we're inserting more elements
            // than we're shifting (top), or the other way round (bottom).
            //
            // Old: [ABCDEFGHIJ___________]
            //       <--used--><--empty-->
            //
            // Case 1: index=7, count=8, to_shift=3
            // New: [ABCDEFGaaacccccHIJ___]
            //              <-><------>
            //               ↑    ↑ to be in-place constructed
            //               ↑
            //               assignable_slots
            //
            // Case 2: index=3, count=3, to_shift=7
            // New: [ABCaaaDEFGHIJ________]
            //          <-----><->
            //             ↑    ↑ to be in-place constructed
            //             ↑
            //             This range can be assigned. We report the first 3
            //             as {assignable_slots} to the caller, and use the other 4
            //             in the loop below.
            // Observe that the number of old elements that are moved to the
            // new end by in-place construction always equals {assignable_slots}.
            let assignable_slots: usize = to_shift.min(count);
            *assignable = assignable_slots;
            // Construct elements in previously-unused area ("HIJ" in the example
            // above). This frees up assignable slots.
            let mut dst: *mut MoveAssignable = (*this).end_.add(count);
            let mut src = (*this).end_;
            let stop: *mut MoveAssignable = dst.offset((assignable_slots as isize).wrapping_neg());
            while dst > stop {
                dst = dst.sub(1);
                src = src.sub(1);
                Self::MoveToNewStorage(this, dst, src);
            }
            while src as *const MoveAssignable > pos {
                dst = dst.sub(1);
                src = src.sub(1);
                Self::MovingOverwrite(this, dst, src);
            }
            // Not destructing {src} here because that'll happen either in a
            // future iteration (when that spot becomes {dst}) or in {insert()}.
            (*this).end_ = (*this).end_.add(count);
        }
        (*this).data_.add(index)
    }
}

impl ZoneVector_NotAssignable {
    #[inline]
    pub unsafe fn PrepareForInsertion(
        this: *mut Self,
        pos: *const NotAssignable,
        count: usize,
        assignable: *mut usize,
    ) -> *mut NotAssignable {
        rt::check!(
            usize::MAX.wrapping_sub(Self::size(this)) >= count,
            V8_Fatal,
            c"std::numeric_limits<size_t>::max() - size() >= count"
        );
        let index = rt::ptr_diff(pos, (*this).data_) as usize;
        let to_shift = rt::ptr_diff(Self::end(this), pos) as usize;
        if Self::capacity(this) < Self::size(this).wrapping_add(count) {
            *assignable = 0;
            let old_data = (*this).data_;
            let old_end = (*this).end_;
            let old_size = Self::size(this);
            let new_capacity = Self::NewCapacity(this, old_size.wrapping_add(count));
            (*this).data_ = Zone::AllocateArray_NotAssignable_ac57((*this).zone_, new_capacity);
            (*this).end_ = (*this).data_.add(old_size).add(count);
            if !old_data.is_null() {
                Self::MoveToNewStorage_NotAssignable_ptr(this, (*this).data_, old_data, pos);
                Self::MoveToNewStorage_NotAssignable_ptr(
                    this,
                    (*this).data_.add(index).add(count),
                    pos as *mut NotAssignable,
                    old_end,
                );
            }
            (*this).capacity_ = (*this).data_.add(new_capacity);
        } else {
            // There are two interesting cases: we're inserting more elements
            // than we're shifting (top), or the other way round (bottom).
            //
            // Old: [ABCDEFGHIJ___________]
            //       <--used--><--empty-->
            //
            // Case 1: index=7, count=8, to_shift=3
            // New: [ABCDEFGaaacccccHIJ___]
            //              <-><------>
            //               ↑    ↑ to be in-place constructed
            //               ↑
            //               assignable_slots
            //
            // Case 2: index=3, count=3, to_shift=7
            // New: [ABCaaaDEFGHIJ________]
            //          <-----><->
            //             ↑    ↑ to be in-place constructed
            //             ↑
            //             This range can be assigned. We report the first 3
            //             as {assignable_slots} to the caller, and use the other 4
            //             in the loop below.
            // Observe that the number of old elements that are moved to the
            // new end by in-place construction always equals {assignable_slots}.
            let assignable_slots: usize = to_shift.min(count);
            *assignable = assignable_slots;
            // Construct elements in previously-unused area ("HIJ" in the example
            // above). This frees up assignable slots.
            let mut dst: *mut NotAssignable = (*this).end_.add(count);
            let mut src = (*this).end_;
            let stop: *mut NotAssignable = dst.offset((assignable_slots as isize).wrapping_neg());
            while dst > stop {
                dst = dst.sub(1);
                src = src.sub(1);
                Self::MoveToNewStorage(this, dst, src);
            }
            while src as *const NotAssignable > pos {
                dst = dst.sub(1);
                src = src.sub(1);
                Self::MovingOverwrite(this, dst, src);
            }
            // Not destructing {src} here because that'll happen either in a
            // future iteration (when that spot becomes {dst}) or in {insert()}.
            (*this).end_ = (*this).end_.add(count);
        }
        (*this).data_.add(index)
    }
}

impl ZoneVector_Trivial {
    #[inline]
    pub unsafe fn PrepareForInsertion(
        this: *mut Self,
        pos: *const Trivial,
        count: usize,
        assignable: *mut usize,
    ) -> *mut Trivial {
        rt::check!(
            usize::MAX.wrapping_sub(Self::size(this)) >= count,
            V8_Fatal,
            c"std::numeric_limits<size_t>::max() - size() >= count"
        );
        let index = rt::ptr_diff(pos, (*this).data_) as usize;
        let to_shift = rt::ptr_diff(Self::end(this), pos) as usize;
        if Self::capacity(this) < Self::size(this).wrapping_add(count) {
            *assignable = 0;
            let old_data = (*this).data_;
            let old_end = (*this).end_;
            let old_size = Self::size(this);
            let new_capacity = Self::NewCapacity(this, old_size.wrapping_add(count));
            (*this).data_ = Zone::AllocateArray_Trivial_Trivial_array((*this).zone_, new_capacity);
            (*this).end_ = (*this).data_.add(old_size).add(count);
            if !old_data.is_null() {
                Self::MoveToNewStorage(this, (*this).data_, old_data, pos);
                Self::MoveToNewStorage(this, (*this).data_.add(index).add(count), pos as *mut Trivial, old_end);
            }
            (*this).capacity_ = (*this).data_.add(new_capacity);
        } else {
            // There are two interesting cases: we're inserting more elements
            // than we're shifting (top), or the other way round (bottom).
            //
            // Old: [ABCDEFGHIJ___________]
            //       <--used--><--empty-->
            //
            // Case 1: index=7, count=8, to_shift=3
            // New: [ABCDEFGaaacccccHIJ___]
            //              <-><------>
            //               ↑    ↑ to be in-place constructed
            //               ↑
            //               assignable_slots
            //
            // Case 2: index=3, count=3, to_shift=7
            // New: [ABCaaaDEFGHIJ________]
            //          <-----><->
            //             ↑    ↑ to be in-place constructed
            //             ↑
            //             This range can be assigned. We report the first 3
            //             as {assignable_slots} to the caller, and use the other 4
            //             in the loop below.
            // Observe that the number of old elements that are moved to the
            // new end by in-place construction always equals {assignable_slots}.
            let assignable_slots: usize = to_shift.min(count);
            *assignable = assignable_slots;
            if to_shift > 0 {
                rt::memmove(
                    pos.add(count) as *mut rt::c_void,
                    pos as *const rt::c_void,
                    to_shift.wrapping_mul(size_of::<Trivial>()),
                );
            }
            (*this).end_ = (*this).end_.add(count);
            return (*this).data_.add(index);
        }
        (*this).data_.add(index)
    }
}

impl ZoneVector_CopyAssignable {
    #[inline]
    pub unsafe fn erase_usize(this: *mut Self, first: *const CopyAssignable, count: usize) -> *mut CopyAssignable {
        let position = first as *mut CopyAssignable;
        Self::MovingOverwrite_CopyAssignable_ptr(this, position, position.add(count), Self::end(this));
        let old_end = Self::end(this);
        (*this).end_ = (*this).end_.offset((count as isize).wrapping_neg());
        let mut p = (*this).end_;
        while p < old_end {
            CopyAssignable::dtor(p);
            p = p.add(1);
        }
        position
    }
}

impl ZoneVector_MoveAssignable {
    #[inline]
    pub unsafe fn erase_usize(this: *mut Self, first: *const MoveAssignable, count: usize) -> *mut MoveAssignable {
        let position = first as *mut MoveAssignable;
        Self::MovingOverwrite_MoveAssignable_ptr(this, position, position.add(count), Self::end(this));
        let old_end = Self::end(this);
        (*this).end_ = (*this).end_.offset((count as isize).wrapping_neg());
        let mut p = (*this).end_;
        while p < old_end {
            MoveAssignable::dtor(p);
            p = p.add(1);
        }
        position
    }
}

impl ZoneVector_NotAssignable {
    #[inline]
    pub unsafe fn erase_usize(this: *mut Self, first: *const NotAssignable, count: usize) -> *mut NotAssignable {
        let position = first as *mut NotAssignable;
        Self::MovingOverwrite_NotAssignable_ptr(this, position, position.add(count), Self::end(this));
        let old_end = Self::end(this);
        (*this).end_ = (*this).end_.offset((count as isize).wrapping_neg());
        let mut p = (*this).end_;
        while p < old_end {
            NotAssignable::dtor(p);
            p = p.add(1);
        }
        position
    }
}

impl ZoneVector_Trivial {
    #[inline]
    pub unsafe fn erase_usize(this: *mut Self, first: *const Trivial, count: usize) -> *mut Trivial {
        let position = first as *mut Trivial;
        Self::MovingOverwrite(this, position, position.add(count), Self::end(this));
        let old_end = Self::end(this);
        (*this).end_ = (*this).end_.offset((count as isize).wrapping_neg());
        position
    }
}

impl ZoneVector_CopyAssignable {
    #[inline]
    pub unsafe fn internal_emplace_at_CopyAssignable_ref_CopyAssignable_ptr_CopyAssignable_ref_594_94d30(
        this: *mut Self,
        target: *mut CopyAssignable,
        args: *const CopyAssignable,
    ) {
        CopyAssignable::ctor_CopyAssignable_ref(target, args);
        target;
    }

    #[inline]
    pub unsafe fn internal_emplace_at_CopyAssignable_ref_CopyAssignable_ptr_CopyAssignable_ref_594_0a76b(
        this: *mut Self,
        target: *mut CopyAssignable,
        args: *mut CopyAssignable,
    ) {
        CopyAssignable::ctor_CopyAssignable_ref(target, args);
        target;
    }
}

impl ZoneVector_MoveAssignable {
    #[inline]
    pub unsafe fn internal_emplace_at_MoveAssignable_ref_MoveAssignable_ptr_MoveAssignable_ref_594_44bef(
        this: *mut Self,
        target: *mut MoveAssignable,
        args: *const MoveAssignable,
    ) {
        MoveAssignable::internal_ctor_MoveAssignable_ref_daaf0(target, args);
        target;
    }

    #[inline]
    pub unsafe fn internal_emplace_at_MoveAssignable_ref_MoveAssignable_ptr_MoveAssignable_ref_594_973c9(
        this: *mut Self,
        target: *mut MoveAssignable,
        args: *mut MoveAssignable,
    ) {
        MoveAssignable::internal_ctor_MoveAssignable_ref_daaf0(target, args);
        target;
    }

    #[inline]
    pub unsafe fn emplace_at_MoveAssignable(this: *mut Self, target: *mut MoveAssignable, args: *mut MoveAssignable) {
        MoveAssignable::internal_ctor_MoveAssignable_ref_01c58(target, args);
        target;
    }
}

impl ZoneVector_NotAssignable {
    #[inline]
    pub unsafe fn internal_emplace_at_NotAssignable_ref_NotAssignable_ptr_NotAssignable_ref_594_ff6b8(
        this: *mut Self,
        target: *mut NotAssignable,
        args: *const NotAssignable,
    ) {
        NotAssignable::ctor_NotAssignable_ref(target, args);
        target;
    }

    #[inline]
    pub unsafe fn internal_emplace_at_NotAssignable_ref_NotAssignable_ptr_NotAssignable_ref_594_3915f(
        this: *mut Self,
        target: *mut NotAssignable,
        args: *mut NotAssignable,
    ) {
        NotAssignable::ctor_NotAssignable_ref(target, args);
        target;
    }
}

impl ZoneVector_Trivial {
    #[inline]
    pub unsafe fn internal_emplace_at_Trivial_ref_Trivial_ptr_Trivial_ref_594_d157c(
        this: *mut Self,
        target: *mut Trivial,
        args: Trivial,
    ) {
        rt::new_at(target, args);
    }

    #[inline]
    pub unsafe fn internal_emplace_at_Trivial_ref_Trivial_ptr_Trivial_ref_594_a43fc(
        this: *mut Self,
        target: *mut Trivial,
        args: Trivial,
    ) {
        rt::new_at(target, args);
    }
}

impl internal_ZoneVector_SnapshotData_ptr_23e63 {
    #[inline]
    pub unsafe fn emplace_at_SnapshotData_ptr_ref(
        this: *mut Self,
        target: *mut *mut SnapshotTable_bool_KeyData_SnapshotData,
        args: *mut SnapshotTable_bool_KeyData_SnapshotData,
    ) {
        rt::new_at(target, args);
    }
}

impl internal_ZoneVector_SnapshotData_ptr_7f860 {
    #[inline]
    pub unsafe fn emplace_at_SnapshotData_ptr_ref(
        this: *mut Self,
        target: *mut *mut SnapshotTable_i32_SnapshotData,
        args: *mut SnapshotTable_i32_SnapshotData,
    ) {
        rt::new_at(target, args);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneIntrusiveSet_Variable_818f {
    pub base: IntrusiveSet_Variable_999d,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneIntrusiveSet_Variable_594a {
    pub base: IntrusiveSet_Variable_f279,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneIntrusiveSet_Variable_1e59 {
    pub base: IntrusiveSet_Variable_229d,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneIntrusiveSet_Variable_47ef {
    pub base: IntrusiveSet_Variable_94b6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneIntrusiveSet_Variable_55ac {
    pub base: IntrusiveSet_Variable_5e5a,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneIntrusiveSet_Variable_cea4 {
    pub base: IntrusiveSet_Variable_989c,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneIntrusiveSet_Variable_13a7 {
    pub base: IntrusiveSet_Variable_92ed,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneIntrusiveSet_Variable_50a4 {
    pub base: IntrusiveSet_Variable_3c00,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneIntrusiveSet_Variable_65b9 {
    pub base: IntrusiveSet_Variable_4429,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneIntrusiveSet_Variable_69ab {
    pub base: IntrusiveSet_Variable_ca20,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneIntrusiveSet_Variable_3a4a {
    pub base: IntrusiveSet_Variable_bb63,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneIntrusiveSet_Variable_579b {
    pub base: IntrusiveSet_Variable_14fb,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneIntrusiveSet_Variable_fc5a {
    pub base: IntrusiveSet_Variable_c882,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneIntrusiveSet_Variable_7829 {
    pub base: IntrusiveSet_Variable_43bc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneIntrusiveSet_Variable_4944 {
    pub base: IntrusiveSet_Variable_53cb,
}

impl ZoneIntrusiveSet_Variable_818f {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        zone: *mut Zone,
        index_functor: VariableReducer_c366_GetActiveLoopVariablesIndex,
    ) {
        IntrusiveSet_Variable_999d::ctor(
            this as *mut IntrusiveSet_Variable_999d,
            &mut internal_ZoneVector_Variable_8b273::new(zone),
            index_functor,
        );
    }
}

impl ZoneIntrusiveSet_Variable_594a {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        zone: *mut Zone,
        index_functor: VariableReducer_2c3b_GetActiveLoopVariablesIndex,
    ) {
        IntrusiveSet_Variable_f279::ctor(
            this as *mut IntrusiveSet_Variable_f279,
            &mut internal_ZoneVector_Variable_8b273::new(zone),
            index_functor,
        );
    }
}

impl ZoneIntrusiveSet_Variable_1e59 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        zone: *mut Zone,
        index_functor: VariableReducer_fb8b_GetActiveLoopVariablesIndex,
    ) {
        IntrusiveSet_Variable_229d::ctor(
            this as *mut IntrusiveSet_Variable_229d,
            &mut internal_ZoneVector_Variable_8b273::new(zone),
            index_functor,
        );
    }
}

impl ZoneIntrusiveSet_Variable_47ef {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        zone: *mut Zone,
        index_functor: VariableReducer_0224_GetActiveLoopVariablesIndex,
    ) {
        IntrusiveSet_Variable_94b6::ctor(
            this as *mut IntrusiveSet_Variable_94b6,
            &mut internal_ZoneVector_Variable_8b273::new(zone),
            index_functor,
        );
    }
}

impl ZoneIntrusiveSet_Variable_55ac {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        zone: *mut Zone,
        index_functor: VariableReducer_c677_GetActiveLoopVariablesIndex,
    ) {
        IntrusiveSet_Variable_5e5a::ctor(
            this as *mut IntrusiveSet_Variable_5e5a,
            &mut internal_ZoneVector_Variable_8b273::new(zone),
            index_functor,
        );
    }
}

impl ZoneIntrusiveSet_Variable_cea4 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        zone: *mut Zone,
        index_functor: VariableReducer_6216_GetActiveLoopVariablesIndex,
    ) {
        IntrusiveSet_Variable_989c::ctor(
            this as *mut IntrusiveSet_Variable_989c,
            &mut internal_ZoneVector_Variable_8b273::new(zone),
            index_functor,
        );
    }
}

impl ZoneIntrusiveSet_Variable_13a7 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        zone: *mut Zone,
        index_functor: VariableReducer_8f4a_GetActiveLoopVariablesIndex,
    ) {
        IntrusiveSet_Variable_92ed::ctor(
            this as *mut IntrusiveSet_Variable_92ed,
            &mut internal_ZoneVector_Variable_8b273::new(zone),
            index_functor,
        );
    }
}

impl ZoneIntrusiveSet_Variable_50a4 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        zone: *mut Zone,
        index_functor: VariableReducer_b1f0_GetActiveLoopVariablesIndex,
    ) {
        IntrusiveSet_Variable_3c00::ctor(
            this as *mut IntrusiveSet_Variable_3c00,
            &mut internal_ZoneVector_Variable_8b273::new(zone),
            index_functor,
        );
    }
}

impl ZoneIntrusiveSet_Variable_65b9 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        zone: *mut Zone,
        index_functor: VariableReducer_9aaa_GetActiveLoopVariablesIndex,
    ) {
        IntrusiveSet_Variable_4429::ctor(
            this as *mut IntrusiveSet_Variable_4429,
            &mut internal_ZoneVector_Variable_8b273::new(zone),
            index_functor,
        );
    }
}

impl ZoneIntrusiveSet_Variable_69ab {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        zone: *mut Zone,
        index_functor: VariableReducer_2860_GetActiveLoopVariablesIndex,
    ) {
        IntrusiveSet_Variable_ca20::ctor(
            this as *mut IntrusiveSet_Variable_ca20,
            &mut internal_ZoneVector_Variable_8b273::new(zone),
            index_functor,
        );
    }
}

impl ZoneIntrusiveSet_Variable_3a4a {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        zone: *mut Zone,
        index_functor: VariableReducer_417c_GetActiveLoopVariablesIndex,
    ) {
        IntrusiveSet_Variable_bb63::ctor(
            this as *mut IntrusiveSet_Variable_bb63,
            &mut internal_ZoneVector_Variable_8b273::new(zone),
            index_functor,
        );
    }
}

impl ZoneIntrusiveSet_Variable_579b {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        zone: *mut Zone,
        index_functor: VariableReducer_ec7f_GetActiveLoopVariablesIndex,
    ) {
        IntrusiveSet_Variable_14fb::ctor(
            this as *mut IntrusiveSet_Variable_14fb,
            &mut internal_ZoneVector_Variable_8b273::new(zone),
            index_functor,
        );
    }
}

impl ZoneIntrusiveSet_Variable_fc5a {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        zone: *mut Zone,
        index_functor: VariableReducer_1a2e_GetActiveLoopVariablesIndex,
    ) {
        IntrusiveSet_Variable_c882::ctor(
            this as *mut IntrusiveSet_Variable_c882,
            &mut internal_ZoneVector_Variable_8b273::new(zone),
            index_functor,
        );
    }
}

impl ZoneIntrusiveSet_Variable_7829 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        zone: *mut Zone,
        index_functor: VariableReducer_1869_GetActiveLoopVariablesIndex,
    ) {
        IntrusiveSet_Variable_43bc::ctor(
            this as *mut IntrusiveSet_Variable_43bc,
            &mut internal_ZoneVector_Variable_8b273::new(zone),
            index_functor,
        );
    }
}

impl ZoneIntrusiveSet_Variable_4944 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        zone: *mut Zone,
        index_functor: VariableReducer_52a2_GetActiveLoopVariablesIndex,
    ) {
        IntrusiveSet_Variable_53cb::ctor(
            this as *mut IntrusiveSet_Variable_53cb,
            &mut internal_ZoneVector_Variable_8b273::new(zone),
            index_functor,
        );
    }
}

// A wrapper subclass for std::deque to make it easy to construct one
// that uses a zone allocator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_ZoneDeque_SnapshotData_651fe {
    pub base: deque_SnapshotData_8e98,
}

impl internal_ZoneDeque_SnapshotData_651fe {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { deque_SnapshotData_8e98::dtor(this as *mut deque_SnapshotData_8e98); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_ZoneDeque_SnapshotData_c81f6 {
    pub base: deque_SnapshotData_5e71,
}

impl internal_ZoneDeque_SnapshotData_c81f6 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { deque_SnapshotData_5e71::dtor(this as *mut deque_SnapshotData_5e71); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_ZoneDeque_SnapshotData_35bbf {
    pub base: deque_SnapshotData_c5c1,
}

impl internal_ZoneDeque_SnapshotData_35bbf {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { deque_SnapshotData_c5c1::dtor(this as *mut deque_SnapshotData_c5c1); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneDeque_SnapshotTableEntry_bool_KeyData {
    pub base: deque_64c9,
}

impl ZoneDeque_SnapshotTableEntry_bool_KeyData {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { deque_64c9::dtor(this as *mut deque_64c9); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneDeque_SnapshotTableEntry_i32_Data {
    pub base: deque_fa0c,
}

impl ZoneDeque_SnapshotTableEntry_i32_Data {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { deque_fa0c::dtor(this as *mut deque_fa0c); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneDeque_SnapshotTableEntry_i32_NoKeyData {
    pub base: deque_54c6,
}

impl ZoneDeque_SnapshotTableEntry_i32_NoKeyData {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { deque_54c6::dtor(this as *mut deque_54c6); }
}

impl internal_ZoneDeque_SnapshotData_651fe {
    // Constructs an empty deque.
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        let mut this = Self { base: rt::room!(deque_SnapshotData_8e98) };
        deque_SnapshotData_8e98::ctor(
            &raw mut this as *mut deque_SnapshotData_8e98,
            internal_RecyclingZoneAllocator_SnapshotData_afc60::new(zone),
        );
        this
    }
}

impl internal_ZoneDeque_SnapshotData_c81f6 {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        let mut this = Self { base: rt::room!(deque_SnapshotData_5e71) };
        deque_SnapshotData_5e71::ctor(
            &raw mut this as *mut deque_SnapshotData_5e71,
            internal_RecyclingZoneAllocator_SnapshotData_c6dd6::new(zone),
        );
        this
    }
}

impl internal_ZoneDeque_SnapshotData_35bbf {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        let mut this = Self { base: rt::room!(deque_SnapshotData_c5c1) };
        deque_SnapshotData_c5c1::ctor(
            &raw mut this as *mut deque_SnapshotData_c5c1,
            internal_RecyclingZoneAllocator_SnapshotData_c3ea9::new(zone),
        );
        this
    }
}

impl ZoneDeque_SnapshotTableEntry_bool_KeyData {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        let mut this = Self { base: rt::room!(deque_64c9) };
        deque_64c9::ctor(
            &raw mut this as *mut deque_64c9,
            RecyclingZoneAllocator_SnapshotTableEntry_bool_KeyData::new(zone),
        );
        this
    }
}

impl ZoneDeque_SnapshotTableEntry_i32_Data {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        let mut this = Self { base: rt::room!(deque_fa0c) };
        deque_fa0c::ctor(
            &raw mut this as *mut deque_fa0c,
            RecyclingZoneAllocator_SnapshotTableEntry_i32_Data::new(zone),
        );
        this
    }
}

impl ZoneDeque_SnapshotTableEntry_i32_NoKeyData {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        let mut this = Self { base: rt::room!(deque_54c6) };
        deque_54c6::ctor(
            &raw mut this as *mut deque_54c6,
            RecyclingZoneAllocator_SnapshotTableEntry_i32_NoKeyData::new(zone),
        );
        this
    }
}

impl ZoneSet_9b87 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { set_84e0::dtor(this as *mut set_84e0); }
}

impl ZoneMap_i32_i32 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *const Self) -> *mut Self {
        map_i32_i32_less_i32_9142::op_assign(
            this as *mut map_i32_i32_less_i32_9142,
            p1 as *const map_i32_i32_less_i32_9142,
        );
        this
    }
}

// A wrapper subclass for std::map to make it easy to construct one that uses
// a zone allocator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneMap_i32_u32 {
    pub base: map_i32_u32_less_i32_e5b8,
}

impl ZoneMap_i32_u32 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *const Self) -> *mut Self {
        map_i32_u32_less_i32_e5b8::op_assign(
            this as *mut map_i32_u32_less_i32_e5b8,
            p1 as *const map_i32_u32_less_i32_e5b8,
        );
        this
    }
}

impl ZoneMap_a9e2 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { map_b801::dtor(this as *mut map_b801); }
}

impl ZoneMap_i32_u32 {
    // Constructs an empty map.
    #[inline]
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        map_i32_u32_less_i32_e5b8::ctor(
            this as *mut map_i32_u32_less_i32_e5b8,
            rt::zeroed!(less_i32),
            ZoneAllocator_pair_const_i32_u32::new(zone),
        );
    }
}

impl ConstantMap {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        unordered_map_i32_Constant_58c4::dtor(this as *mut unordered_map_i32_Constant_58c4);
    }
}

impl ZoneUnorderedMap_i32_ScheduleGraphNode_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unordered_map_i32_a718::dtor(this as *mut unordered_map_i32_a718); }
}

impl ZoneUnorderedMap_i32_Node_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        unordered_map_i32_Node_ptr_6f58::dtor(this as *mut unordered_map_i32_Node_ptr_6f58);
    }
}

impl ZoneUnorderedMap_isize_Node_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        unordered_map_isize_Node_ptr_dfcb::dtor(this as *mut unordered_map_isize_Node_ptr_dfcb);
    }
}

impl ZoneUnorderedMap_pair_i32_i8_Node_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        unordered_map_pair_i32_i8_0fc6::dtor(this as *mut unordered_map_pair_i32_i8_0fc6);
    }
}

impl ZoneUnorderedMap_pair_isize_i8_Node_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        unordered_map_pair_isize_i8_38fc::dtor(this as *mut unordered_map_pair_isize_i8_38fc);
    }
}

impl ZoneUnorderedMap_u32_i32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        unordered_map_u32_i32_hash_u32_6d8c::dtor(this as *mut unordered_map_u32_i32_hash_u32_6d8c);
    }
}

impl ZoneUnorderedSet_12a3 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unordered_set_d5ea::dtor(this as *mut unordered_set_d5ea); }
}

impl ZoneAbslFlatHashMap_ae9c {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { flat_hash_map_dae9::dtor(this as *mut flat_hash_map_dae9); }
}

// A wrapper subclass for absl::flat_hash_set to make it easy to construct one
// that uses a zone allocator. If you want to use a user-defined type as key
// (K), you'll need to define a AbslHashValue function for it (see
// https://abseil.io/docs/cpp/guides/hash).
impl rt::Destroy for ZoneAbslFlatHashSet_u32_Hash_u32_equal_to_u32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneAbslFlatHashSet_u32_Hash_u32_equal_to_u32) {
        ZoneAbslFlatHashSet_u32_Hash_u32_equal_to_u32::dtor(this)
    }
}

impl ZoneAbslFlatHashSet_u32_Hash_u32_equal_to_u32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        flat_hash_set_u32_Hash_u32_bae3::ctor(
            this as *mut flat_hash_set_u32_Hash_u32_bae3,
            p1 as *const flat_hash_set_u32_Hash_u32_bae3,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        flat_hash_set_u32_Hash_u32_bae3::dtor(this as *mut flat_hash_set_u32_Hash_u32_bae3);
    }
}
