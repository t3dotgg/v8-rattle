// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/interpreter/block-coverage-builder.h

use crate::src::ast::ast::{ConditionalChain, NaryOperation};
use crate::src::ast::ast_source_ranges::{
    AstNodeSourceRanges_vtable, ConditionalChainSourceRanges, NaryOperationSourceRanges, SourceRange, SourceRangeKind,
    SourceRangeMap,
};
use crate::src::interpreter::bytecode_array_builder::BytecodeArrayBuilder;
use crate::src::zone::zone::{Zone, ZoneObject};
use crate::src::zone::zone_containers::ZoneVector;

/// Used to generate IncBlockCounter bytecodes and the {source range, slot}
/// mapping for block coverage.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BlockCoverageBuilder {
    /// Contains source range information for allocated block coverage counter
    /// slots. Slot i covers range slots_[i].
    pub slots_: ZoneVector<SourceRange>,
    pub builder_: *mut BytecodeArrayBuilder,
    pub source_range_map_: *mut SourceRangeMap,
}

impl BlockCoverageBuilder {
    #[inline]
    pub unsafe fn new(
        zone: *mut Zone,
        builder: *mut BytecodeArrayBuilder,
        source_range_map: *mut SourceRangeMap,
    ) -> Self {
        Self {
            slots_: ZoneVector::<SourceRange>::internal_new_usize_Zone_ptr_441d4(0, zone),
            builder_: builder,
            source_range_map_: source_range_map,
        }
    }

    pub const kNoCoverageArraySlot: i32 = -1;

    #[inline]
    pub unsafe fn AllocateBlockCoverageSlot(this: *mut Self, node: *mut ZoneObject, kind: SourceRangeKind) -> i32 {
        let ranges = SourceRangeMap::Find((*this).source_range_map_, node);
        if ranges.is_null() {
            return Self::kNoCoverageArraySlot;
        }
        let mut range: SourceRange = ((**(ranges as *const *const AstNodeSourceRanges_vtable)).GetRange)(ranges, kind);
        if range.IsEmpty() {
            return Self::kNoCoverageArraySlot;
        }
        let slot = ZoneVector::<SourceRange>::size(&raw const (*this).slots_) as i32;
        ZoneVector::<SourceRange>::internal_emplace_back_T_323_2f45f(&raw mut (*this).slots_, &raw mut range);
        slot
    }

    #[inline]
    pub unsafe fn AllocateNaryBlockCoverageSlot(this: *mut Self, node: *mut NaryOperation, index: usize) -> i32 {
        let ranges =
            SourceRangeMap::Find((*this).source_range_map_, node as *mut ZoneObject) as *mut NaryOperationSourceRanges;
        if ranges.is_null() {
            return Self::kNoCoverageArraySlot;
        }
        let mut range = NaryOperationSourceRanges::GetRangeAtIndex(ranges, index);
        if range.IsEmpty() {
            return Self::kNoCoverageArraySlot;
        }
        let slot = ZoneVector::<SourceRange>::size(&raw const (*this).slots_) as i32;
        ZoneVector::<SourceRange>::internal_emplace_back_T_323_2f45f(&raw mut (*this).slots_, &raw mut range);
        slot
    }

    #[inline]
    pub unsafe fn AllocateConditionalChainBlockCoverageSlot(
        this: *mut Self,
        node: *mut ConditionalChain,
        kind: SourceRangeKind,
        index: usize,
    ) -> i32 {
        let ranges = SourceRangeMap::Find((*this).source_range_map_, node as *mut ZoneObject)
            as *mut ConditionalChainSourceRanges;
        if ranges.is_null() {
            return Self::kNoCoverageArraySlot;
        }
        let mut range = ConditionalChainSourceRanges::GetRangeAtIndex(ranges, kind, index);
        if range.IsEmpty() {
            return Self::kNoCoverageArraySlot;
        }
        let slot = ZoneVector::<SourceRange>::size(&raw const (*this).slots_) as i32;
        ZoneVector::<SourceRange>::internal_emplace_back_T_323_2f45f(&raw mut (*this).slots_, &raw mut range);
        slot
    }

    #[inline]
    pub unsafe fn IncrementBlockCounter(this: *mut Self, coverage_array_slot: i32) {
        if coverage_array_slot == Self::kNoCoverageArraySlot {
            return;
        }
        BytecodeArrayBuilder::IncBlockCounter((*this).builder_, coverage_array_slot);
    }

    #[inline]
    pub unsafe fn IncrementBlockCounter_ZoneObject_ptr(this: *mut Self, node: *mut ZoneObject, kind: SourceRangeKind) {
        let slot = Self::AllocateBlockCoverageSlot(this, node, kind);
        Self::IncrementBlockCounter(this, slot);
    }

    #[inline]
    pub unsafe fn slots(this: *const Self) -> *const ZoneVector<SourceRange> { &raw const (*this).slots_ }
}
