// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/layered-hash-map.h

use crate::lib::__bit::bit_ceil::bit_ceil_u32;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::src::base::logging::{CmpLEImpl_usize_usize, V8_Fatal};
use crate::src::base::vector::{base_Vector_Entry_65b36, base_Vector_Entry_92af1, base_Vector_Entry_a1274};
use crate::src::compiler::turboshaft::branch_elimination_reducer::{
    BranchEliminationReducer_365f_KnownCondition, BranchEliminationReducer_50a8_KnownCondition,
    BranchEliminationReducer_809d_KnownCondition,
};
use crate::src::compiler::turboshaft::fast_hash::fast_hash_V_Word32;
use crate::src::compiler::turboshaft::index::V_Word32;
use crate::src::copies::lib::__optional::optional::{
    __Cr_optional_KnownCondition_05f84, __Cr_optional_KnownCondition_66e1f, __Cr_optional_KnownCondition_99bd8,
};
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{
    internal_ZoneVector_Entry_ptr_8fec8, internal_ZoneVector_Entry_ptr_9a3d8, internal_ZoneVector_Entry_ptr_c0d0a,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_LayeredHashMap_V_Word32_KnownCondition_7c44a {
    pub mask_: usize,
    pub entry_count_: usize,
    pub table_: base_Vector_Entry_92af1,
    pub depths_heads_: internal_ZoneVector_Entry_ptr_c0d0a,
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_LayeredHashMap_V_Word32_KnownCondition_9c91f {
    pub mask_: usize,
    pub entry_count_: usize,
    pub table_: base_Vector_Entry_65b36,
    pub depths_heads_: internal_ZoneVector_Entry_ptr_8fec8,
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_LayeredHashMap_V_Word32_KnownCondition_5155e {
    pub mask_: usize,
    pub entry_count_: usize,
    pub table_: base_Vector_Entry_a1274,
    pub depths_heads_: internal_ZoneVector_Entry_ptr_9a3d8,
    pub zone_: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_08cc7 {
    pub hash: usize,
    pub key: V_Word32,
    pub value: BranchEliminationReducer_50a8_KnownCondition,
    pub depth_neighboring_entry: *mut turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_08cc7,
}

impl turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_08cc7 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            hash: 0,
            key: V_Word32::new(),
            value: BranchEliminationReducer_50a8_KnownCondition::new(),
            depth_neighboring_entry: std::ptr::null_mut::<Self>(),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_995a1 {
    pub hash: usize,
    pub key: V_Word32,
    pub value: BranchEliminationReducer_365f_KnownCondition,
    pub depth_neighboring_entry: *mut turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_995a1,
}

impl turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_995a1 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            hash: 0,
            key: V_Word32::new(),
            value: BranchEliminationReducer_365f_KnownCondition::new(),
            depth_neighboring_entry: std::ptr::null_mut::<Self>(),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_ee924 {
    pub hash: usize,
    pub key: V_Word32,
    pub value: BranchEliminationReducer_809d_KnownCondition,
    pub depth_neighboring_entry: *mut turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_ee924,
}

impl turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_ee924 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            hash: 0,
            key: V_Word32::new(),
            value: BranchEliminationReducer_809d_KnownCondition::new(),
            depth_neighboring_entry: std::ptr::null_mut::<Self>(),
        }
    }
}

impl turboshaft_LayeredHashMap_V_Word32_KnownCondition_7c44a {
    #[inline]
    pub unsafe fn NextEntryIndex(this: *mut Self, index: usize) -> usize { index.wrapping_add(1) & (*this).mask_ }
}

impl turboshaft_LayeredHashMap_V_Word32_KnownCondition_9c91f {
    #[inline]
    pub unsafe fn NextEntryIndex(this: *mut Self, index: usize) -> usize { index.wrapping_add(1) & (*this).mask_ }
}

impl turboshaft_LayeredHashMap_V_Word32_KnownCondition_5155e {
    #[inline]
    pub unsafe fn NextEntryIndex(this: *mut Self, index: usize) -> usize { index.wrapping_add(1) & (*this).mask_ }
}

impl turboshaft_LayeredHashMap_V_Word32_KnownCondition_7c44a {
    #[inline]
    pub unsafe fn ComputeHash(this: *mut Self, key: V_Word32) -> usize {
        let hash: usize = rt::zeroed!(fast_hash_V_Word32).call(key);
        if hash == 0 { 1 } else { hash }
    }
}

impl turboshaft_LayeredHashMap_V_Word32_KnownCondition_9c91f {
    #[inline]
    pub unsafe fn ComputeHash(this: *mut Self, key: V_Word32) -> usize {
        let hash: usize = rt::zeroed!(fast_hash_V_Word32).call(key);
        if hash == 0 { 1 } else { hash }
    }
}

impl turboshaft_LayeredHashMap_V_Word32_KnownCondition_5155e {
    #[inline]
    pub unsafe fn ComputeHash(this: *mut Self, key: V_Word32) -> usize {
        let hash: usize = rt::zeroed!(fast_hash_V_Word32).call(key);
        if hash == 0 { 1 } else { hash }
    }
}

impl turboshaft_LayeredHashMap_V_Word32_KnownCondition_7c44a {
    pub const kNeedResizePercentage: f64 = 0.75;
}

impl turboshaft_LayeredHashMap_V_Word32_KnownCondition_9c91f {
    pub const kNeedResizePercentage: f64 = 0.75;
}

impl turboshaft_LayeredHashMap_V_Word32_KnownCondition_5155e {
    pub const kNeedResizePercentage: f64 = 0.75;
}

impl turboshaft_LayeredHashMap_V_Word32_KnownCondition_7c44a {
    pub const kGrowthFactor: i32 = 2;
}

impl turboshaft_LayeredHashMap_V_Word32_KnownCondition_9c91f {
    pub const kGrowthFactor: i32 = 2;
}

impl turboshaft_LayeredHashMap_V_Word32_KnownCondition_5155e {
    pub const kGrowthFactor: i32 = 2;
}

impl turboshaft_LayeredHashMap_V_Word32_KnownCondition_7c44a {
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone, mut initial_capacity: u32) {
        (*this).entry_count_ = 0;
        (*this).table_ = base_Vector_Entry_92af1::new();
        (*this).depths_heads_ = internal_ZoneVector_Entry_ptr_c0d0a::new(zone);
        (*this).zone_ = zone;
        // Setting the minimal capacity to 16
        initial_capacity = initial_capacity.max(16);
        // {initial_capacity} should be a power of 2, so that we can compute offset
        // in {table_} with a mask rather than a modulo.
        initial_capacity = bit_ceil_u32(initial_capacity);
        (*this).mask_ = initial_capacity.wrapping_sub(1) as usize;
        // Allocating the table_
        (*this).table_ =
            Zone::internal_NewVector_Entry_Entry_array_usize_133_bf075((*this).zone_, initial_capacity as usize);
    }
}

impl turboshaft_LayeredHashMap_V_Word32_KnownCondition_9c91f {
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone, mut initial_capacity: u32) {
        (*this).entry_count_ = 0;
        (*this).table_ = base_Vector_Entry_65b36::new();
        (*this).depths_heads_ = internal_ZoneVector_Entry_ptr_8fec8::new(zone);
        (*this).zone_ = zone;
        // Setting the minimal capacity to 16
        initial_capacity = initial_capacity.max(16);
        // {initial_capacity} should be a power of 2, so that we can compute offset
        // in {table_} with a mask rather than a modulo.
        initial_capacity = bit_ceil_u32(initial_capacity);
        (*this).mask_ = initial_capacity.wrapping_sub(1) as usize;
        // Allocating the table_
        (*this).table_ =
            Zone::internal_NewVector_Entry_Entry_array_usize_133_1d7dc((*this).zone_, initial_capacity as usize);
    }
}

impl turboshaft_LayeredHashMap_V_Word32_KnownCondition_5155e {
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone, mut initial_capacity: u32) {
        (*this).entry_count_ = 0;
        (*this).table_ = base_Vector_Entry_a1274::new();
        (*this).depths_heads_ = internal_ZoneVector_Entry_ptr_9a3d8::new(zone);
        (*this).zone_ = zone;
        // Setting the minimal capacity to 16
        initial_capacity = initial_capacity.max(16);
        // {initial_capacity} should be a power of 2, so that we can compute offset
        // in {table_} with a mask rather than a modulo.
        initial_capacity = bit_ceil_u32(initial_capacity);
        (*this).mask_ = initial_capacity.wrapping_sub(1) as usize;
        // Allocating the table_
        (*this).table_ =
            Zone::internal_NewVector_Entry_Entry_array_usize_133_13055((*this).zone_, initial_capacity as usize);
    }
}

impl turboshaft_LayeredHashMap_V_Word32_KnownCondition_7c44a {
    pub unsafe fn StartLayer(this: *mut Self) {
        internal_ZoneVector_Entry_ptr_c0d0a::push_back(
            &raw mut (*this).depths_heads_,
            &mut std::ptr::null_mut::<turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_08cc7>(),
        );
    }
}

impl turboshaft_LayeredHashMap_V_Word32_KnownCondition_9c91f {
    pub unsafe fn StartLayer(this: *mut Self) {
        internal_ZoneVector_Entry_ptr_8fec8::push_back(
            &raw mut (*this).depths_heads_,
            &mut std::ptr::null_mut::<turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_995a1>(),
        );
    }
}

impl turboshaft_LayeredHashMap_V_Word32_KnownCondition_5155e {
    pub unsafe fn StartLayer(this: *mut Self) {
        internal_ZoneVector_Entry_ptr_9a3d8::push_back(
            &raw mut (*this).depths_heads_,
            &mut std::ptr::null_mut::<turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_ee924>(),
        );
    }
}

impl turboshaft_LayeredHashMap_V_Word32_KnownCondition_7c44a {
    pub unsafe fn DropLastLayer(this: *mut Self) {
        let mut entry = *internal_ZoneVector_Entry_ptr_c0d0a::back(&raw mut (*this).depths_heads_);
        while !entry.is_null() {
            (*this).entry_count_ = (*this).entry_count_.wrapping_sub(1);
            let next = (*entry).depth_neighboring_entry;
            *entry = turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_08cc7::new();
            entry = next;
        }
        internal_ZoneVector_Entry_ptr_c0d0a::pop_back(&raw mut (*this).depths_heads_);
    }
}

impl turboshaft_LayeredHashMap_V_Word32_KnownCondition_9c91f {
    pub unsafe fn DropLastLayer(this: *mut Self) {
        let mut entry = *internal_ZoneVector_Entry_ptr_8fec8::back(&raw mut (*this).depths_heads_);
        while !entry.is_null() {
            (*this).entry_count_ = (*this).entry_count_.wrapping_sub(1);
            let next = (*entry).depth_neighboring_entry;
            *entry = turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_995a1::new();
            entry = next;
        }
        internal_ZoneVector_Entry_ptr_8fec8::pop_back(&raw mut (*this).depths_heads_);
    }
}

impl turboshaft_LayeredHashMap_V_Word32_KnownCondition_5155e {
    pub unsafe fn DropLastLayer(this: *mut Self) {
        let mut entry = *internal_ZoneVector_Entry_ptr_9a3d8::back(&raw mut (*this).depths_heads_);
        while !entry.is_null() {
            (*this).entry_count_ = (*this).entry_count_.wrapping_sub(1);
            let next = (*entry).depth_neighboring_entry;
            *entry = turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_ee924::new();
            entry = next;
        }
        internal_ZoneVector_Entry_ptr_9a3d8::pop_back(&raw mut (*this).depths_heads_);
    }
}

impl turboshaft_LayeredHashMap_V_Word32_KnownCondition_7c44a {
    pub unsafe fn FindEntryForKey(
        this: *mut Self,
        key: V_Word32,
        hash: usize,
    ) -> *mut turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_08cc7 {
        let mut i: usize = hash & (*this).mask_;
        loop {
            if (*(*this).table_.op_index(i)).hash == 0 {
                return (*this).table_.op_index(i);
            }
            if (*(*this).table_.op_index(i)).hash == hash && (*(*this).table_.op_index(i)).key.base.op_eq(key.base) {
                return (*this).table_.op_index(i);
            }
            i = Self::NextEntryIndex(this, i);
        }
    }
}

impl turboshaft_LayeredHashMap_V_Word32_KnownCondition_9c91f {
    pub unsafe fn FindEntryForKey(
        this: *mut Self,
        key: V_Word32,
        hash: usize,
    ) -> *mut turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_995a1 {
        let mut i: usize = hash & (*this).mask_;
        loop {
            if (*(*this).table_.op_index(i)).hash == 0 {
                return (*this).table_.op_index(i);
            }
            if (*(*this).table_.op_index(i)).hash == hash && (*(*this).table_.op_index(i)).key.base.op_eq(key.base) {
                return (*this).table_.op_index(i);
            }
            i = Self::NextEntryIndex(this, i);
        }
    }
}

impl turboshaft_LayeredHashMap_V_Word32_KnownCondition_5155e {
    pub unsafe fn FindEntryForKey(
        this: *mut Self,
        key: V_Word32,
        hash: usize,
    ) -> *mut turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_ee924 {
        let mut i: usize = hash & (*this).mask_;
        loop {
            if (*(*this).table_.op_index(i)).hash == 0 {
                return (*this).table_.op_index(i);
            }
            if (*(*this).table_.op_index(i)).hash == hash && (*(*this).table_.op_index(i)).key.base.op_eq(key.base) {
                return (*this).table_.op_index(i);
            }
            i = Self::NextEntryIndex(this, i);
        }
    }
}

impl turboshaft_LayeredHashMap_V_Word32_KnownCondition_7c44a {
    pub unsafe fn InsertNewKey(this: *mut Self, key: V_Word32, value: BranchEliminationReducer_50a8_KnownCondition) {
        Self::ResizeIfNeeded(this);
        let hash = Self::ComputeHash(this, key);
        let destination = Self::FindEntryForKey(this, key, hash);
        *destination = turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_08cc7 {
            hash,
            key,
            value,
            depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_c0d0a::back(&raw mut (*this).depths_heads_),
        };
        *internal_ZoneVector_Entry_ptr_c0d0a::back(&raw mut (*this).depths_heads_) = destination;
        (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
    }
}

impl turboshaft_LayeredHashMap_V_Word32_KnownCondition_9c91f {
    pub unsafe fn InsertNewKey(this: *mut Self, key: V_Word32, value: BranchEliminationReducer_365f_KnownCondition) {
        Self::ResizeIfNeeded(this);
        let hash = Self::ComputeHash(this, key);
        let destination = Self::FindEntryForKey(this, key, hash);
        *destination = turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_995a1 {
            hash,
            key,
            value,
            depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_8fec8::back(&raw mut (*this).depths_heads_),
        };
        *internal_ZoneVector_Entry_ptr_8fec8::back(&raw mut (*this).depths_heads_) = destination;
        (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
    }
}

impl turboshaft_LayeredHashMap_V_Word32_KnownCondition_5155e {
    pub unsafe fn InsertNewKey(this: *mut Self, key: V_Word32, value: BranchEliminationReducer_809d_KnownCondition) {
        Self::ResizeIfNeeded(this);
        let hash = Self::ComputeHash(this, key);
        let destination = Self::FindEntryForKey(this, key, hash);
        *destination = turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_ee924 {
            hash,
            key,
            value,
            depth_neighboring_entry: *internal_ZoneVector_Entry_ptr_9a3d8::back(&raw mut (*this).depths_heads_),
        };
        *internal_ZoneVector_Entry_ptr_9a3d8::back(&raw mut (*this).depths_heads_) = destination;
        (*this).entry_count_ = (*this).entry_count_.wrapping_add(1);
    }
}

impl turboshaft_LayeredHashMap_V_Word32_KnownCondition_7c44a {
    pub unsafe fn Get(this: *mut Self, key: V_Word32) -> __Cr_optional_KnownCondition_99bd8 {
        let destination = Self::FindEntryForKey(this, key, Self::ComputeHash(this, key));
        if (*destination).hash == 0 {
            return __Cr_optional_KnownCondition_99bd8::new(nullopt);
        }
        __Cr_optional_KnownCondition_99bd8::new_KnownCondition_ref_0((*destination).value)
    }
}

impl turboshaft_LayeredHashMap_V_Word32_KnownCondition_9c91f {
    pub unsafe fn Get(this: *mut Self, key: V_Word32) -> __Cr_optional_KnownCondition_05f84 {
        let destination = Self::FindEntryForKey(this, key, Self::ComputeHash(this, key));
        if (*destination).hash == 0 {
            return __Cr_optional_KnownCondition_05f84::new(nullopt);
        }
        __Cr_optional_KnownCondition_05f84::new_KnownCondition_ref_0((*destination).value)
    }
}

impl turboshaft_LayeredHashMap_V_Word32_KnownCondition_5155e {
    pub unsafe fn Get(this: *mut Self, key: V_Word32) -> __Cr_optional_KnownCondition_66e1f {
        let destination = Self::FindEntryForKey(this, key, Self::ComputeHash(this, key));
        if (*destination).hash == 0 {
            return __Cr_optional_KnownCondition_66e1f::new(nullopt);
        }
        __Cr_optional_KnownCondition_66e1f::new_KnownCondition_ref_0((*destination).value)
    }
}

impl turboshaft_LayeredHashMap_V_Word32_KnownCondition_7c44a {
    pub unsafe fn Contains(this: *mut Self, key: V_Word32) -> bool {
        Self::Get(this, key).base.base.base.base.base.has_value()
    }
}

impl turboshaft_LayeredHashMap_V_Word32_KnownCondition_9c91f {
    pub unsafe fn Contains(this: *mut Self, key: V_Word32) -> bool {
        Self::Get(this, key).base.base.base.base.base.has_value()
    }
}

impl turboshaft_LayeredHashMap_V_Word32_KnownCondition_5155e {
    pub unsafe fn Contains(this: *mut Self, key: V_Word32) -> bool {
        Self::Get(this, key).base.base.base.base.base.has_value()
    }
}

impl turboshaft_LayeredHashMap_V_Word32_KnownCondition_7c44a {
    pub unsafe fn ResizeIfNeeded(this: *mut Self) {
        if (*this).table_.size() as f64 * Self::kNeedResizePercentage > (*this).entry_count_ as f64 {
            return;
        }
        let _cmp = CmpLEImpl_usize_usize((*this).table_.size(), usize::MAX / Self::kGrowthFactor as usize);
        rt::check!(_cmp, V8_Fatal, c"table_.size() <= std::numeric_limits<size_t>::max() / kGrowthFactor");
        (*this).table_ = Zone::internal_NewVector_Entry_Entry_array_usize_133_bf075(
            (*this).zone_,
            (*this).table_.size().wrapping_mul(Self::kGrowthFactor as usize),
        );
        (*this).mask_ = (*this).table_.size().wrapping_sub(1);
        let mut depth_idx: usize = 0;
        while depth_idx < internal_ZoneVector_Entry_ptr_c0d0a::size(&raw const (*this).depths_heads_) {
            // It's important to fill the new hash by inserting data in increasing
            // depth order, in order to avoid holes when later calling DropLastLayer.
            // Consider for instance:
            //
            //  ---+------+------+------+----
            //     |  a1  |  a2  |  a3  |
            //  ---+------+------+------+----
            //
            // Where a1, a2 and a3 have the same hash. By construction, we know that
            // depth(a1) <= depth(a2) <= depth(a3). If, when re-hashing, we were to
            // insert them in another order, say:
            //
            //  ---+------+------+------+----
            //     |  a3  |  a1  |  a2  |
            //  ---+------+------+------+----
            //
            // Then, when we'll call DropLastLayer to remove entries from a3's depth,
            // we'll get this:
            //
            //  ---+------+------+------+----
            //     | null |  a1  |  a2  |
            //  ---+------+------+------+----
            //
            // And, when looking if a1 is in the hash, we'd find a "null" where we
            // expect it, and assume that it's not present. If, instead, we always
            // conserve the increasing depth order, then when removing a3, we'd get:
            //
            //  ---+------+------+------+----
            //     |  a1  |  a2  | null |
            //  ---+------+------+------+----
            //
            // Where we can still find a1 and a2.
            let mut entry = *internal_ZoneVector_Entry_ptr_c0d0a::op_index(&raw mut (*this).depths_heads_, depth_idx);
            *internal_ZoneVector_Entry_ptr_c0d0a::op_index(&raw mut (*this).depths_heads_, depth_idx) =
                std::ptr::null_mut::<turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_08cc7>();
            while !entry.is_null() {
                let new_entry_loc = Self::FindEntryForKey(this, (*entry).key, (*entry).hash);
                *new_entry_loc = *entry;
                let next_entry = (*entry).depth_neighboring_entry;
                (*new_entry_loc).depth_neighboring_entry =
                    *internal_ZoneVector_Entry_ptr_c0d0a::op_index(&raw mut (*this).depths_heads_, depth_idx);
                *internal_ZoneVector_Entry_ptr_c0d0a::op_index(&raw mut (*this).depths_heads_, depth_idx) =
                    new_entry_loc;
                entry = next_entry;
            }
            depth_idx = depth_idx.wrapping_add(1);
        }
    }
}

impl turboshaft_LayeredHashMap_V_Word32_KnownCondition_9c91f {
    pub unsafe fn ResizeIfNeeded(this: *mut Self) {
        if (*this).table_.size() as f64 * Self::kNeedResizePercentage > (*this).entry_count_ as f64 {
            return;
        }
        let _cmp = CmpLEImpl_usize_usize((*this).table_.size(), usize::MAX / Self::kGrowthFactor as usize);
        rt::check!(_cmp, V8_Fatal, c"table_.size() <= std::numeric_limits<size_t>::max() / kGrowthFactor");
        (*this).table_ = Zone::internal_NewVector_Entry_Entry_array_usize_133_1d7dc(
            (*this).zone_,
            (*this).table_.size().wrapping_mul(Self::kGrowthFactor as usize),
        );
        (*this).mask_ = (*this).table_.size().wrapping_sub(1);
        let mut depth_idx: usize = 0;
        while depth_idx < internal_ZoneVector_Entry_ptr_8fec8::size(&raw const (*this).depths_heads_) {
            // It's important to fill the new hash by inserting data in increasing
            // depth order, in order to avoid holes when later calling DropLastLayer.
            // Consider for instance:
            //
            //  ---+------+------+------+----
            //     |  a1  |  a2  |  a3  |
            //  ---+------+------+------+----
            //
            // Where a1, a2 and a3 have the same hash. By construction, we know that
            // depth(a1) <= depth(a2) <= depth(a3). If, when re-hashing, we were to
            // insert them in another order, say:
            //
            //  ---+------+------+------+----
            //     |  a3  |  a1  |  a2  |
            //  ---+------+------+------+----
            //
            // Then, when we'll call DropLastLayer to remove entries from a3's depth,
            // we'll get this:
            //
            //  ---+------+------+------+----
            //     | null |  a1  |  a2  |
            //  ---+------+------+------+----
            //
            // And, when looking if a1 is in the hash, we'd find a "null" where we
            // expect it, and assume that it's not present. If, instead, we always
            // conserve the increasing depth order, then when removing a3, we'd get:
            //
            //  ---+------+------+------+----
            //     |  a1  |  a2  | null |
            //  ---+------+------+------+----
            //
            // Where we can still find a1 and a2.
            let mut entry = *internal_ZoneVector_Entry_ptr_8fec8::op_index(&raw mut (*this).depths_heads_, depth_idx);
            *internal_ZoneVector_Entry_ptr_8fec8::op_index(&raw mut (*this).depths_heads_, depth_idx) =
                std::ptr::null_mut::<turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_995a1>();
            while !entry.is_null() {
                let new_entry_loc = Self::FindEntryForKey(this, (*entry).key, (*entry).hash);
                *new_entry_loc = *entry;
                let next_entry = (*entry).depth_neighboring_entry;
                (*new_entry_loc).depth_neighboring_entry =
                    *internal_ZoneVector_Entry_ptr_8fec8::op_index(&raw mut (*this).depths_heads_, depth_idx);
                *internal_ZoneVector_Entry_ptr_8fec8::op_index(&raw mut (*this).depths_heads_, depth_idx) =
                    new_entry_loc;
                entry = next_entry;
            }
            depth_idx = depth_idx.wrapping_add(1);
        }
    }
}

impl turboshaft_LayeredHashMap_V_Word32_KnownCondition_5155e {
    pub unsafe fn ResizeIfNeeded(this: *mut Self) {
        if (*this).table_.size() as f64 * Self::kNeedResizePercentage > (*this).entry_count_ as f64 {
            return;
        }
        let _cmp = CmpLEImpl_usize_usize((*this).table_.size(), usize::MAX / Self::kGrowthFactor as usize);
        rt::check!(_cmp, V8_Fatal, c"table_.size() <= std::numeric_limits<size_t>::max() / kGrowthFactor");
        (*this).table_ = Zone::internal_NewVector_Entry_Entry_array_usize_133_13055(
            (*this).zone_,
            (*this).table_.size().wrapping_mul(Self::kGrowthFactor as usize),
        );
        (*this).mask_ = (*this).table_.size().wrapping_sub(1);
        let mut depth_idx: usize = 0;
        while depth_idx < internal_ZoneVector_Entry_ptr_9a3d8::size(&raw const (*this).depths_heads_) {
            // It's important to fill the new hash by inserting data in increasing
            // depth order, in order to avoid holes when later calling DropLastLayer.
            // Consider for instance:
            //
            //  ---+------+------+------+----
            //     |  a1  |  a2  |  a3  |
            //  ---+------+------+------+----
            //
            // Where a1, a2 and a3 have the same hash. By construction, we know that
            // depth(a1) <= depth(a2) <= depth(a3). If, when re-hashing, we were to
            // insert them in another order, say:
            //
            //  ---+------+------+------+----
            //     |  a3  |  a1  |  a2  |
            //  ---+------+------+------+----
            //
            // Then, when we'll call DropLastLayer to remove entries from a3's depth,
            // we'll get this:
            //
            //  ---+------+------+------+----
            //     | null |  a1  |  a2  |
            //  ---+------+------+------+----
            //
            // And, when looking if a1 is in the hash, we'd find a "null" where we
            // expect it, and assume that it's not present. If, instead, we always
            // conserve the increasing depth order, then when removing a3, we'd get:
            //
            //  ---+------+------+------+----
            //     |  a1  |  a2  | null |
            //  ---+------+------+------+----
            //
            // Where we can still find a1 and a2.
            let mut entry = *internal_ZoneVector_Entry_ptr_9a3d8::op_index(&raw mut (*this).depths_heads_, depth_idx);
            *internal_ZoneVector_Entry_ptr_9a3d8::op_index(&raw mut (*this).depths_heads_, depth_idx) =
                std::ptr::null_mut::<turboshaft_LayeredHashMap_V_Word32_KnownCondition_Entry_ee924>();
            while !entry.is_null() {
                let new_entry_loc = Self::FindEntryForKey(this, (*entry).key, (*entry).hash);
                *new_entry_loc = *entry;
                let next_entry = (*entry).depth_neighboring_entry;
                (*new_entry_loc).depth_neighboring_entry =
                    *internal_ZoneVector_Entry_ptr_9a3d8::op_index(&raw mut (*this).depths_heads_, depth_idx);
                *internal_ZoneVector_Entry_ptr_9a3d8::op_index(&raw mut (*this).depths_heads_, depth_idx) =
                    new_entry_loc;
                entry = next_entry;
            }
            depth_idx = depth_idx.wrapping_add(1);
        }
    }
}
