// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/interpreter/block-coverage-builder.h

use crate::src::ast::ast::{ConditionalChain, NaryOperation};
use crate::src::ast::ast_source_ranges::{
    AstNodeSourceRangesVtable, ConditionalChainSourceRanges, NaryOperationSourceRanges, SourceRange, SourceRangeKind,
    SourceRangeMap,
};
use crate::src::interpreter::bytecode_array_builder::BytecodeArrayBuilder;
use crate::src::zone::zone::{Zone, ZoneObject};
use crate::src::zone::zone_containers::ZoneVector;

/// Used to generate inc_block_counter bytecodes and the {source range, slot}
/// mapping for block coverage.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BlockCoverageBuilder {
    /// Contains source range information for allocated block coverage counter
    /// slots. Slot i covers range slots[i].
    pub slots: ZoneVector<SourceRange>,
    pub builder: *mut BytecodeArrayBuilder,
    pub source_range_map: *mut SourceRangeMap,
}

impl BlockCoverageBuilder {
    #[inline]
    pub unsafe fn new(
        zone: *mut Zone,
        builder: *mut BytecodeArrayBuilder,
        source_range_map: *mut SourceRangeMap,
    ) -> Self {
        Self { slots: ZoneVector::<SourceRange>::with_size(0, zone), builder, source_range_map }
    }

    pub const NO_COVERAGE_ARRAY_SLOT: i32 = -1;

    #[inline]
    pub unsafe fn allocate_block_coverage_slot(this: *mut Self, node: *mut ZoneObject, kind: SourceRangeKind) -> i32 {
        let ranges = SourceRangeMap::find((*this).source_range_map, node);
        if ranges.is_null() {
            return Self::NO_COVERAGE_ARRAY_SLOT;
        }
        let mut range: SourceRange =
            ((**(ranges as *const *const AstNodeSourceRangesVtable)).get_range)(ranges, kind as i32);
        if range.is_empty() {
            return Self::NO_COVERAGE_ARRAY_SLOT;
        }
        let slot = ZoneVector::<SourceRange>::size(&raw const (*this).slots) as i32;
        ZoneVector::<SourceRange>::emplace_back(&raw mut (*this).slots, &raw mut range);
        slot
    }

    #[inline]
    pub unsafe fn allocate_nary_block_coverage_slot(this: *mut Self, node: *mut NaryOperation, index: usize) -> i32 {
        let ranges =
            SourceRangeMap::find((*this).source_range_map, node as *mut ZoneObject) as *mut NaryOperationSourceRanges;
        if ranges.is_null() {
            return Self::NO_COVERAGE_ARRAY_SLOT;
        }
        let mut range = NaryOperationSourceRanges::get_range_at_index(ranges, index);
        if range.is_empty() {
            return Self::NO_COVERAGE_ARRAY_SLOT;
        }
        let slot = ZoneVector::<SourceRange>::size(&raw const (*this).slots) as i32;
        ZoneVector::<SourceRange>::emplace_back(&raw mut (*this).slots, &raw mut range);
        slot
    }

    #[inline]
    pub unsafe fn allocate_conditional_chain_block_coverage_slot(
        this: *mut Self,
        node: *mut ConditionalChain,
        kind: SourceRangeKind,
        index: usize,
    ) -> i32 {
        let ranges = SourceRangeMap::find((*this).source_range_map, node as *mut ZoneObject)
            as *mut ConditionalChainSourceRanges;
        if ranges.is_null() {
            return Self::NO_COVERAGE_ARRAY_SLOT;
        }
        let mut range = ConditionalChainSourceRanges::get_range_at_index(ranges, kind, index);
        if range.is_empty() {
            return Self::NO_COVERAGE_ARRAY_SLOT;
        }
        let slot = ZoneVector::<SourceRange>::size(&raw const (*this).slots) as i32;
        ZoneVector::<SourceRange>::emplace_back(&raw mut (*this).slots, &raw mut range);
        slot
    }

    #[inline]
    pub unsafe fn increment_block_counter(this: *mut Self, coverage_array_slot: i32) {
        if coverage_array_slot == Self::NO_COVERAGE_ARRAY_SLOT {
            return;
        }
        BytecodeArrayBuilder::inc_block_counter((*this).builder, coverage_array_slot);
    }

    #[inline]
    pub unsafe fn increment_block_counter_zone_object(this: *mut Self, node: *mut ZoneObject, kind: SourceRangeKind) {
        let slot = Self::allocate_block_coverage_slot(this, node, kind);
        Self::increment_block_counter(this, slot);
    }

    #[inline]
    pub unsafe fn slots(this: *const Self) -> *const ZoneVector<SourceRange> { &raw const (*this).slots }
}
