// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/zone-with-name.h

use crate::src::codegen::register_configuration::RegisterConfiguration;
use crate::src::codegen::tick_counter::TickCounter;
use crate::src::compiler::backend::instruction::InstructionSequence;
use crate::src::compiler::backend::register_allocator::RegisterAllocationData;
use crate::src::compiler::frame::Frame;
use crate::src::compiler::node_origin_table::NodeOriginTable;
use crate::src::compiler::turboshaft::graph::{Graph, Graph_Origin};
use crate::src::compiler::zone_stats::{ZoneStats, ZoneStats_Scope};
use crate::src::execution::isolate::Isolate;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector_InstructionBlock_ptr;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneWithName_temp_zone {
    // NOTE: `ZoneStats::Scope` actually allocates a new zone.
    pub scope_: ZoneStats_Scope,
}

impl rt::Destroy for ZoneWithName_temp_zone {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneWithName_temp_zone) { ZoneWithName_temp_zone::dtor(this) }
}

impl ZoneWithName_temp_zone {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ZoneStats_Scope::dtor(&raw mut (*this).scope_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneWithName_graph_zone {
    // NOTE: `ZoneStats::Scope` actually allocates a new zone.
    pub scope_: ZoneStats_Scope,
}

impl rt::Destroy for ZoneWithName_graph_zone {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneWithName_graph_zone) { ZoneWithName_graph_zone::dtor(this) }
}

impl ZoneWithName_graph_zone {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ZoneStats_Scope::dtor(&raw mut (*this).scope_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneWithName_codegen_zone {
    // NOTE: `ZoneStats::Scope` actually allocates a new zone.
    pub scope_: ZoneStats_Scope,
}

impl ZoneWithName_codegen_zone {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ZoneStats_Scope::dtor(&raw mut (*this).scope_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneWithName_V8_TFResolvePhis {
    // NOTE: `ZoneStats::Scope` actually allocates a new zone.
    pub scope_: ZoneStats_Scope,
}

impl rt::Destroy for ZoneWithName_V8_TFResolvePhis {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneWithName_V8_TFResolvePhis) { ZoneWithName_V8_TFResolvePhis::dtor(this) }
}

impl ZoneWithName_V8_TFResolvePhis {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ZoneStats_Scope::dtor(&raw mut (*this).scope_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneWithName_compilation_zone {
    // NOTE: `ZoneStats::Scope` actually allocates a new zone.
    pub scope_: ZoneStats_Scope,
}

impl ZoneWithName_compilation_zone {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ZoneStats_Scope::dtor(&raw mut (*this).scope_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneWithName_instruction_zone {
    // NOTE: `ZoneStats::Scope` actually allocates a new zone.
    pub scope_: ZoneStats_Scope,
}

impl ZoneWithName_instruction_zone {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ZoneStats_Scope::dtor(&raw mut (*this).scope_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneWithName_V8_TFAssembleCode {
    // NOTE: `ZoneStats::Scope` actually allocates a new zone.
    pub scope_: ZoneStats_Scope,
}

impl rt::Destroy for ZoneWithName_V8_TFAssembleCode {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneWithName_V8_TFAssembleCode) { ZoneWithName_V8_TFAssembleCode::dtor(this) }
}

impl ZoneWithName_V8_TFAssembleCode {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ZoneStats_Scope::dtor(&raw mut (*this).scope_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneWithName_V8_TFFinalizeCode {
    // NOTE: `ZoneStats::Scope` actually allocates a new zone.
    pub scope_: ZoneStats_Scope,
}

impl rt::Destroy for ZoneWithName_V8_TFFinalizeCode {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneWithName_V8_TFFinalizeCode) { ZoneWithName_V8_TFFinalizeCode::dtor(this) }
}

impl ZoneWithName_V8_TFFinalizeCode {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ZoneStats_Scope::dtor(&raw mut (*this).scope_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneWithName_V8_TFFrameElision {
    // NOTE: `ZoneStats::Scope` actually allocates a new zone.
    pub scope_: ZoneStats_Scope,
}

impl rt::Destroy for ZoneWithName_V8_TFFrameElision {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneWithName_V8_TFFrameElision) { ZoneWithName_V8_TFFrameElision::dtor(this) }
}

impl ZoneWithName_V8_TFFrameElision {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ZoneStats_Scope::dtor(&raw mut (*this).scope_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneWithName_V8_TFConnectRanges {
    // NOTE: `ZoneStats::Scope` actually allocates a new zone.
    pub scope_: ZoneStats_Scope,
}

impl rt::Destroy for ZoneWithName_V8_TFConnectRanges {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneWithName_V8_TFConnectRanges) { ZoneWithName_V8_TFConnectRanges::dtor(this) }
}

impl ZoneWithName_V8_TFConnectRanges {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ZoneStats_Scope::dtor(&raw mut (*this).scope_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneWithName_V8_TFJumpThreading {
    // NOTE: `ZoneStats::Scope` actually allocates a new zone.
    pub scope_: ZoneStats_Scope,
}

impl rt::Destroy for ZoneWithName_V8_TFJumpThreading {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneWithName_V8_TFJumpThreading) { ZoneWithName_V8_TFJumpThreading::dtor(this) }
}

impl ZoneWithName_V8_TFJumpThreading {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ZoneStats_Scope::dtor(&raw mut (*this).scope_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneWithName_V8_TFOptimizeMoves {
    // NOTE: `ZoneStats::Scope` actually allocates a new zone.
    pub scope_: ZoneStats_Scope,
}

impl rt::Destroy for ZoneWithName_V8_TFOptimizeMoves {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneWithName_V8_TFOptimizeMoves) { ZoneWithName_V8_TFOptimizeMoves::dtor(this) }
}

impl ZoneWithName_V8_TFOptimizeMoves {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ZoneStats_Scope::dtor(&raw mut (*this).scope_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneWithName_V8_TFBuildLiveRanges {
    // NOTE: `ZoneStats::Scope` actually allocates a new zone.
    pub scope_: ZoneStats_Scope,
}

impl rt::Destroy for ZoneWithName_V8_TFBuildLiveRanges {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneWithName_V8_TFBuildLiveRanges) { ZoneWithName_V8_TFBuildLiveRanges::dtor(this) }
}

impl ZoneWithName_V8_TFBuildLiveRanges {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ZoneStats_Scope::dtor(&raw mut (*this).scope_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneWithName_V8_TFAssignSpillSlots {
    // NOTE: `ZoneStats::Scope` actually allocates a new zone.
    pub scope_: ZoneStats_Scope,
}

impl rt::Destroy for ZoneWithName_V8_TFAssignSpillSlots {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneWithName_V8_TFAssignSpillSlots) { ZoneWithName_V8_TFAssignSpillSlots::dtor(this) }
}

impl ZoneWithName_V8_TFAssignSpillSlots {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ZoneStats_Scope::dtor(&raw mut (*this).scope_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneWithName_V8_TFBlockPositioning {
    // NOTE: `ZoneStats::Scope` actually allocates a new zone.
    pub scope_: ZoneStats_Scope,
}

impl rt::Destroy for ZoneWithName_V8_TFBlockPositioning {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneWithName_V8_TFBlockPositioning) { ZoneWithName_V8_TFBlockPositioning::dtor(this) }
}

impl ZoneWithName_V8_TFBlockPositioning {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ZoneStats_Scope::dtor(&raw mut (*this).scope_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneWithName_V8_TFCommitAssignment {
    // NOTE: `ZoneStats::Scope` actually allocates a new zone.
    pub scope_: ZoneStats_Scope,
}

impl rt::Destroy for ZoneWithName_V8_TFCommitAssignment {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneWithName_V8_TFCommitAssignment) { ZoneWithName_V8_TFCommitAssignment::dtor(this) }
}

impl ZoneWithName_V8_TFCommitAssignment {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ZoneStats_Scope::dtor(&raw mut (*this).scope_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneWithName_V8_TFResolveControlFlow {
    // NOTE: `ZoneStats::Scope` actually allocates a new zone.
    pub scope_: ZoneStats_Scope,
}

impl rt::Destroy for ZoneWithName_V8_TFResolveControlFlow {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneWithName_V8_TFResolveControlFlow) {
        ZoneWithName_V8_TFResolveControlFlow::dtor(this)
    }
}

impl ZoneWithName_V8_TFResolveControlFlow {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ZoneStats_Scope::dtor(&raw mut (*this).scope_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneWithName_V8_TFAllocateFPRegisters {
    // NOTE: `ZoneStats::Scope` actually allocates a new zone.
    pub scope_: ZoneStats_Scope,
}

impl rt::Destroy for ZoneWithName_V8_TFAllocateFPRegisters {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneWithName_V8_TFAllocateFPRegisters) {
        ZoneWithName_V8_TFAllocateFPRegisters::dtor(this)
    }
}

impl ZoneWithName_V8_TFAllocateFPRegisters {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ZoneStats_Scope::dtor(&raw mut (*this).scope_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneWithName_V8_TFTurboshaftWasmRevec {
    // NOTE: `ZoneStats::Scope` actually allocates a new zone.
    pub scope_: ZoneStats_Scope,
}

impl rt::Destroy for ZoneWithName_V8_TFTurboshaftWasmRevec {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneWithName_V8_TFTurboshaftWasmRevec) {
        ZoneWithName_V8_TFTurboshaftWasmRevec::dtor(this)
    }
}

impl ZoneWithName_V8_TFTurboshaftWasmRevec {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ZoneStats_Scope::dtor(&raw mut (*this).scope_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneWithName_builtin_compilation_zone {
    // NOTE: `ZoneStats::Scope` actually allocates a new zone.
    pub scope_: ZoneStats_Scope,
}

impl ZoneWithName_builtin_compilation_zone {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ZoneStats_Scope::dtor(&raw mut (*this).scope_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneWithName_register_allocation_zone {
    // NOTE: `ZoneStats::Scope` actually allocates a new zone.
    pub scope_: ZoneStats_Scope,
}

impl ZoneWithName_register_allocation_zone {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ZoneStats_Scope::dtor(&raw mut (*this).scope_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneWithName_V8_TFTurboshaftBuildGraph {
    // NOTE: `ZoneStats::Scope` actually allocates a new zone.
    pub scope_: ZoneStats_Scope,
}

impl rt::Destroy for ZoneWithName_V8_TFTurboshaftBuildGraph {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneWithName_V8_TFTurboshaftBuildGraph) {
        ZoneWithName_V8_TFTurboshaftBuildGraph::dtor(this)
    }
}

impl ZoneWithName_V8_TFTurboshaftBuildGraph {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ZoneStats_Scope::dtor(&raw mut (*this).scope_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneWithName_V8_TFBuildLiveRangeBundles {
    // NOTE: `ZoneStats::Scope` actually allocates a new zone.
    pub scope_: ZoneStats_Scope,
}

impl rt::Destroy for ZoneWithName_V8_TFBuildLiveRangeBundles {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneWithName_V8_TFBuildLiveRangeBundles) {
        ZoneWithName_V8_TFBuildLiveRangeBundles::dtor(this)
    }
}

impl ZoneWithName_V8_TFBuildLiveRangeBundles {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ZoneStats_Scope::dtor(&raw mut (*this).scope_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneWithName_V8_TFPopulateReferenceMaps {
    // NOTE: `ZoneStats::Scope` actually allocates a new zone.
    pub scope_: ZoneStats_Scope,
}

impl rt::Destroy for ZoneWithName_V8_TFPopulateReferenceMaps {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneWithName_V8_TFPopulateReferenceMaps) {
        ZoneWithName_V8_TFPopulateReferenceMaps::dtor(this)
    }
}

impl ZoneWithName_V8_TFPopulateReferenceMaps {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ZoneStats_Scope::dtor(&raw mut (*this).scope_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneWithName_V8_TFTurboshaftLoopPeeling {
    // NOTE: `ZoneStats::Scope` actually allocates a new zone.
    pub scope_: ZoneStats_Scope,
}

impl rt::Destroy for ZoneWithName_V8_TFTurboshaftLoopPeeling {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneWithName_V8_TFTurboshaftLoopPeeling) {
        ZoneWithName_V8_TFTurboshaftLoopPeeling::dtor(this)
    }
}

impl ZoneWithName_V8_TFTurboshaftLoopPeeling {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ZoneStats_Scope::dtor(&raw mut (*this).scope_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneWithName_V8_TFTurboshaftWasmLowering {
    // NOTE: `ZoneStats::Scope` actually allocates a new zone.
    pub scope_: ZoneStats_Scope,
}

impl rt::Destroy for ZoneWithName_V8_TFTurboshaftWasmLowering {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneWithName_V8_TFTurboshaftWasmLowering) {
        ZoneWithName_V8_TFTurboshaftWasmLowering::dtor(this)
    }
}

impl ZoneWithName_V8_TFTurboshaftWasmLowering {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ZoneStats_Scope::dtor(&raw mut (*this).scope_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneWithName_V8_TFTurboshaftWasmOptimize {
    // NOTE: `ZoneStats::Scope` actually allocates a new zone.
    pub scope_: ZoneStats_Scope,
}

impl rt::Destroy for ZoneWithName_V8_TFTurboshaftWasmOptimize {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneWithName_V8_TFTurboshaftWasmOptimize) {
        ZoneWithName_V8_TFTurboshaftWasmOptimize::dtor(this)
    }
}

impl ZoneWithName_V8_TFTurboshaftWasmOptimize {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ZoneStats_Scope::dtor(&raw mut (*this).scope_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneWithName_V8_TFMeetRegisterConstraints {
    // NOTE: `ZoneStats::Scope` actually allocates a new zone.
    pub scope_: ZoneStats_Scope,
}

impl rt::Destroy for ZoneWithName_V8_TFMeetRegisterConstraints {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneWithName_V8_TFMeetRegisterConstraints) {
        ZoneWithName_V8_TFMeetRegisterConstraints::dtor(this)
    }
}

impl ZoneWithName_V8_TFMeetRegisterConstraints {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ZoneStats_Scope::dtor(&raw mut (*this).scope_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneWithName_V8_TFTurboshaftInt64Lowering {
    // NOTE: `ZoneStats::Scope` actually allocates a new zone.
    pub scope_: ZoneStats_Scope,
}

impl rt::Destroy for ZoneWithName_V8_TFTurboshaftInt64Lowering {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneWithName_V8_TFTurboshaftInt64Lowering) {
        ZoneWithName_V8_TFTurboshaftInt64Lowering::dtor(this)
    }
}

impl ZoneWithName_V8_TFTurboshaftInt64Lowering {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ZoneStats_Scope::dtor(&raw mut (*this).scope_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneWithName_V8_TFTurboshaftLoopUnrolling {
    // NOTE: `ZoneStats::Scope` actually allocates a new zone.
    pub scope_: ZoneStats_Scope,
}

impl rt::Destroy for ZoneWithName_V8_TFTurboshaftLoopUnrolling {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneWithName_V8_TFTurboshaftLoopUnrolling) {
        ZoneWithName_V8_TFTurboshaftLoopUnrolling::dtor(this)
    }
}

impl ZoneWithName_V8_TFTurboshaftLoopUnrolling {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ZoneStats_Scope::dtor(&raw mut (*this).scope_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneWithName_V8_TFAllocateGeneralRegisters {
    // NOTE: `ZoneStats::Scope` actually allocates a new zone.
    pub scope_: ZoneStats_Scope,
}

impl rt::Destroy for ZoneWithName_V8_TFAllocateGeneralRegisters {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneWithName_V8_TFAllocateGeneralRegisters) {
        ZoneWithName_V8_TFAllocateGeneralRegisters::dtor(this)
    }
}

impl ZoneWithName_V8_TFAllocateGeneralRegisters {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ZoneStats_Scope::dtor(&raw mut (*this).scope_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneWithName_V8_TFAllocateSimd128Registers {
    // NOTE: `ZoneStats::Scope` actually allocates a new zone.
    pub scope_: ZoneStats_Scope,
}

impl rt::Destroy for ZoneWithName_V8_TFAllocateSimd128Registers {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneWithName_V8_TFAllocateSimd128Registers) {
        ZoneWithName_V8_TFAllocateSimd128Registers::dtor(this)
    }
}

impl ZoneWithName_V8_TFAllocateSimd128Registers {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ZoneStats_Scope::dtor(&raw mut (*this).scope_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneWithName_V8_TFTurboshaftTypeAssertions {
    // NOTE: `ZoneStats::Scope` actually allocates a new zone.
    pub scope_: ZoneStats_Scope,
}

impl rt::Destroy for ZoneWithName_V8_TFTurboshaftTypeAssertions {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneWithName_V8_TFTurboshaftTypeAssertions) {
        ZoneWithName_V8_TFTurboshaftTypeAssertions::dtor(this)
    }
}

impl ZoneWithName_V8_TFTurboshaftTypeAssertions {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ZoneStats_Scope::dtor(&raw mut (*this).scope_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneWithName_V8_TFTurboshaftWasmGCOptimize {
    // NOTE: `ZoneStats::Scope` actually allocates a new zone.
    pub scope_: ZoneStats_Scope,
}

impl rt::Destroy for ZoneWithName_V8_TFTurboshaftWasmGCOptimize {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneWithName_V8_TFTurboshaftWasmGCOptimize) {
        ZoneWithName_V8_TFTurboshaftWasmGCOptimize::dtor(this)
    }
}

impl ZoneWithName_V8_TFTurboshaftWasmGCOptimize {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ZoneStats_Scope::dtor(&raw mut (*this).scope_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneWithName_V8_TFTurboshaftLoadElimination {
    // NOTE: `ZoneStats::Scope` actually allocates a new zone.
    pub scope_: ZoneStats_Scope,
}

impl rt::Destroy for ZoneWithName_V8_TFTurboshaftLoadElimination {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneWithName_V8_TFTurboshaftLoadElimination) {
        ZoneWithName_V8_TFTurboshaftLoadElimination::dtor(this)
    }
}

impl ZoneWithName_V8_TFTurboshaftLoadElimination {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ZoneStats_Scope::dtor(&raw mut (*this).scope_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneWithName_V8_TFTurboshaftMachineLowering {
    // NOTE: `ZoneStats::Scope` actually allocates a new zone.
    pub scope_: ZoneStats_Scope,
}

impl rt::Destroy for ZoneWithName_V8_TFTurboshaftMachineLowering {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneWithName_V8_TFTurboshaftMachineLowering) {
        ZoneWithName_V8_TFTurboshaftMachineLowering::dtor(this)
    }
}

impl ZoneWithName_V8_TFTurboshaftMachineLowering {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ZoneStats_Scope::dtor(&raw mut (*this).scope_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneWithName_V8_TFTurboshaftLoopOptimization {
    // NOTE: `ZoneStats::Scope` actually allocates a new zone.
    pub scope_: ZoneStats_Scope,
}

impl rt::Destroy for ZoneWithName_V8_TFTurboshaftLoopOptimization {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneWithName_V8_TFTurboshaftLoopOptimization) {
        ZoneWithName_V8_TFTurboshaftLoopOptimization::dtor(this)
    }
}

impl ZoneWithName_V8_TFTurboshaftLoopOptimization {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ZoneStats_Scope::dtor(&raw mut (*this).scope_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneWithName_V8_TFTurboshaftWasmInJSInlining {
    // NOTE: `ZoneStats::Scope` actually allocates a new zone.
    pub scope_: ZoneStats_Scope,
}

impl rt::Destroy for ZoneWithName_V8_TFTurboshaftWasmInJSInlining {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneWithName_V8_TFTurboshaftWasmInJSInlining) {
        ZoneWithName_V8_TFTurboshaftWasmInJSInlining::dtor(this)
    }
}

impl ZoneWithName_V8_TFTurboshaftWasmInJSInlining {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ZoneStats_Scope::dtor(&raw mut (*this).scope_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneWithName_6529 {
    // NOTE: `ZoneStats::Scope` actually allocates a new zone.
    pub scope_: ZoneStats_Scope,
}

impl rt::Destroy for ZoneWithName_6529 {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneWithName_6529) { ZoneWithName_6529::dtor(this) }
}

impl ZoneWithName_6529 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ZoneStats_Scope::dtor(&raw mut (*this).scope_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneWithName_8bcc {
    // NOTE: `ZoneStats::Scope` actually allocates a new zone.
    pub scope_: ZoneStats_Scope,
}

impl rt::Destroy for ZoneWithName_8bcc {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneWithName_8bcc) { ZoneWithName_8bcc::dtor(this) }
}

impl ZoneWithName_8bcc {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ZoneStats_Scope::dtor(&raw mut (*this).scope_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneWithName_339c {
    // NOTE: `ZoneStats::Scope` actually allocates a new zone.
    pub scope_: ZoneStats_Scope,
}

impl rt::Destroy for ZoneWithName_339c {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneWithName_339c) { ZoneWithName_339c::dtor(this) }
}

impl ZoneWithName_339c {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ZoneStats_Scope::dtor(&raw mut (*this).scope_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneWithName_a7f4 {
    // NOTE: `ZoneStats::Scope` actually allocates a new zone.
    pub scope_: ZoneStats_Scope,
}

impl rt::Destroy for ZoneWithName_a7f4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneWithName_a7f4) { ZoneWithName_a7f4::dtor(this) }
}

impl ZoneWithName_a7f4 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ZoneStats_Scope::dtor(&raw mut (*this).scope_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneWithName_3cea {
    // NOTE: `ZoneStats::Scope` actually allocates a new zone.
    pub scope_: ZoneStats_Scope,
}

impl rt::Destroy for ZoneWithName_3cea {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneWithName_3cea) { ZoneWithName_3cea::dtor(this) }
}

impl ZoneWithName_3cea {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ZoneStats_Scope::dtor(&raw mut (*this).scope_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneWithName_4408 {
    // NOTE: `ZoneStats::Scope` actually allocates a new zone.
    pub scope_: ZoneStats_Scope,
}

impl rt::Destroy for ZoneWithName_4408 {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneWithName_4408) { ZoneWithName_4408::dtor(this) }
}

impl ZoneWithName_4408 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ZoneStats_Scope::dtor(&raw mut (*this).scope_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneWithName_88c9 {
    // NOTE: `ZoneStats::Scope` actually allocates a new zone.
    pub scope_: ZoneStats_Scope,
}

impl rt::Destroy for ZoneWithName_88c9 {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneWithName_88c9) { ZoneWithName_88c9::dtor(this) }
}

impl ZoneWithName_88c9 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ZoneStats_Scope::dtor(&raw mut (*this).scope_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneWithName_17f4 {
    // NOTE: `ZoneStats::Scope` actually allocates a new zone.
    pub scope_: ZoneStats_Scope,
}

impl rt::Destroy for ZoneWithName_17f4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneWithName_17f4) { ZoneWithName_17f4::dtor(this) }
}

impl ZoneWithName_17f4 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ZoneStats_Scope::dtor(&raw mut (*this).scope_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneWithName_90de {
    // NOTE: `ZoneStats::Scope` actually allocates a new zone.
    pub scope_: ZoneStats_Scope,
}

impl rt::Destroy for ZoneWithName_90de {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneWithName_90de) { ZoneWithName_90de::dtor(this) }
}

impl ZoneWithName_90de {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ZoneStats_Scope::dtor(&raw mut (*this).scope_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneWithName_c085 {
    // NOTE: `ZoneStats::Scope` actually allocates a new zone.
    pub scope_: ZoneStats_Scope,
}

impl rt::Destroy for ZoneWithName_c085 {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneWithName_c085) { ZoneWithName_c085::dtor(this) }
}

impl ZoneWithName_c085 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ZoneStats_Scope::dtor(&raw mut (*this).scope_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneWithName_82f8 {
    // NOTE: `ZoneStats::Scope` actually allocates a new zone.
    pub scope_: ZoneStats_Scope,
}

impl rt::Destroy for ZoneWithName_82f8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneWithName_82f8) { ZoneWithName_82f8::dtor(this) }
}

impl ZoneWithName_82f8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ZoneStats_Scope::dtor(&raw mut (*this).scope_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneWithName_f586 {
    // NOTE: `ZoneStats::Scope` actually allocates a new zone.
    pub scope_: ZoneStats_Scope,
}

impl rt::Destroy for ZoneWithName_f586 {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneWithName_f586) { ZoneWithName_f586::dtor(this) }
}

impl ZoneWithName_f586 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ZoneStats_Scope::dtor(&raw mut (*this).scope_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneWithName_28be {
    // NOTE: `ZoneStats::Scope` actually allocates a new zone.
    pub scope_: ZoneStats_Scope,
}

impl rt::Destroy for ZoneWithName_28be {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneWithName_28be) { ZoneWithName_28be::dtor(this) }
}

impl ZoneWithName_28be {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ZoneStats_Scope::dtor(&raw mut (*this).scope_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneWithName_9e7f {
    // NOTE: `ZoneStats::Scope` actually allocates a new zone.
    pub scope_: ZoneStats_Scope,
}

impl rt::Destroy for ZoneWithName_9e7f {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneWithName_9e7f) { ZoneWithName_9e7f::dtor(this) }
}

impl ZoneWithName_9e7f {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ZoneStats_Scope::dtor(&raw mut (*this).scope_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneWithName_99e1 {
    // NOTE: `ZoneStats::Scope` actually allocates a new zone.
    pub scope_: ZoneStats_Scope,
}

impl rt::Destroy for ZoneWithName_99e1 {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneWithName_99e1) { ZoneWithName_99e1::dtor(this) }
}

impl ZoneWithName_99e1 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ZoneStats_Scope::dtor(&raw mut (*this).scope_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneWithName_038d {
    // NOTE: `ZoneStats::Scope` actually allocates a new zone.
    pub scope_: ZoneStats_Scope,
}

impl rt::Destroy for ZoneWithName_038d {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneWithName_038d) { ZoneWithName_038d::dtor(this) }
}

impl ZoneWithName_038d {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ZoneStats_Scope::dtor(&raw mut (*this).scope_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneWithName_98c3 {
    // NOTE: `ZoneStats::Scope` actually allocates a new zone.
    pub scope_: ZoneStats_Scope,
}

impl rt::Destroy for ZoneWithName_98c3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneWithName_98c3) { ZoneWithName_98c3::dtor(this) }
}

impl ZoneWithName_98c3 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ZoneStats_Scope::dtor(&raw mut (*this).scope_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneWithName_8dad {
    // NOTE: `ZoneStats::Scope` actually allocates a new zone.
    pub scope_: ZoneStats_Scope,
}

impl rt::Destroy for ZoneWithName_8dad {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneWithName_8dad) { ZoneWithName_8dad::dtor(this) }
}

impl ZoneWithName_8dad {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ZoneStats_Scope::dtor(&raw mut (*this).scope_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneWithName_53a8 {
    // NOTE: `ZoneStats::Scope` actually allocates a new zone.
    pub scope_: ZoneStats_Scope,
}

impl rt::Destroy for ZoneWithName_53a8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneWithName_53a8) { ZoneWithName_53a8::dtor(this) }
}

impl ZoneWithName_53a8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ZoneStats_Scope::dtor(&raw mut (*this).scope_); }
}

impl ZoneWithName_temp_zone {
    #[inline]
    pub unsafe fn new(pool: *mut ZoneStats, name: *const i8, support_zone_compression: bool) -> Self {
        Self { scope_: ZoneStats_Scope::new(pool, name, support_zone_compression) }
    }
}

impl ZoneWithName_graph_zone {
    #[inline]
    pub unsafe fn new(pool: *mut ZoneStats, name: *const i8, support_zone_compression: bool) -> Self {
        Self { scope_: ZoneStats_Scope::new(pool, name, support_zone_compression) }
    }
}

impl ZoneWithName_codegen_zone {
    #[inline]
    pub unsafe fn new(pool: *mut ZoneStats, name: *const i8, support_zone_compression: bool) -> Self {
        Self { scope_: ZoneStats_Scope::new(pool, name, support_zone_compression) }
    }
}

impl ZoneWithName_V8_TFResolvePhis {
    #[inline]
    pub unsafe fn new(pool: *mut ZoneStats, name: *const i8, support_zone_compression: bool) -> Self {
        Self { scope_: ZoneStats_Scope::new(pool, name, support_zone_compression) }
    }
}

impl ZoneWithName_compilation_zone {
    #[inline]
    pub unsafe fn new(pool: *mut ZoneStats, name: *const i8, support_zone_compression: bool) -> Self {
        Self { scope_: ZoneStats_Scope::new(pool, name, support_zone_compression) }
    }
}

impl ZoneWithName_instruction_zone {
    #[inline]
    pub unsafe fn new(pool: *mut ZoneStats, name: *const i8, support_zone_compression: bool) -> Self {
        Self { scope_: ZoneStats_Scope::new(pool, name, support_zone_compression) }
    }
}

impl ZoneWithName_V8_TFAssembleCode {
    #[inline]
    pub unsafe fn new(pool: *mut ZoneStats, name: *const i8, support_zone_compression: bool) -> Self {
        Self { scope_: ZoneStats_Scope::new(pool, name, support_zone_compression) }
    }
}

impl ZoneWithName_V8_TFFinalizeCode {
    #[inline]
    pub unsafe fn new(pool: *mut ZoneStats, name: *const i8, support_zone_compression: bool) -> Self {
        Self { scope_: ZoneStats_Scope::new(pool, name, support_zone_compression) }
    }
}

impl ZoneWithName_V8_TFFrameElision {
    #[inline]
    pub unsafe fn new(pool: *mut ZoneStats, name: *const i8, support_zone_compression: bool) -> Self {
        Self { scope_: ZoneStats_Scope::new(pool, name, support_zone_compression) }
    }
}

impl ZoneWithName_V8_TFConnectRanges {
    #[inline]
    pub unsafe fn new(pool: *mut ZoneStats, name: *const i8, support_zone_compression: bool) -> Self {
        Self { scope_: ZoneStats_Scope::new(pool, name, support_zone_compression) }
    }
}

impl ZoneWithName_V8_TFJumpThreading {
    #[inline]
    pub unsafe fn new(pool: *mut ZoneStats, name: *const i8, support_zone_compression: bool) -> Self {
        Self { scope_: ZoneStats_Scope::new(pool, name, support_zone_compression) }
    }
}

impl ZoneWithName_V8_TFOptimizeMoves {
    #[inline]
    pub unsafe fn new(pool: *mut ZoneStats, name: *const i8, support_zone_compression: bool) -> Self {
        Self { scope_: ZoneStats_Scope::new(pool, name, support_zone_compression) }
    }
}

impl ZoneWithName_V8_TFBuildLiveRanges {
    #[inline]
    pub unsafe fn new(pool: *mut ZoneStats, name: *const i8, support_zone_compression: bool) -> Self {
        Self { scope_: ZoneStats_Scope::new(pool, name, support_zone_compression) }
    }
}

impl ZoneWithName_V8_TFAssignSpillSlots {
    #[inline]
    pub unsafe fn new(pool: *mut ZoneStats, name: *const i8, support_zone_compression: bool) -> Self {
        Self { scope_: ZoneStats_Scope::new(pool, name, support_zone_compression) }
    }
}

impl ZoneWithName_V8_TFBlockPositioning {
    #[inline]
    pub unsafe fn new(pool: *mut ZoneStats, name: *const i8, support_zone_compression: bool) -> Self {
        Self { scope_: ZoneStats_Scope::new(pool, name, support_zone_compression) }
    }
}

impl ZoneWithName_V8_TFCommitAssignment {
    #[inline]
    pub unsafe fn new(pool: *mut ZoneStats, name: *const i8, support_zone_compression: bool) -> Self {
        Self { scope_: ZoneStats_Scope::new(pool, name, support_zone_compression) }
    }
}

impl ZoneWithName_V8_TFResolveControlFlow {
    #[inline]
    pub unsafe fn new(pool: *mut ZoneStats, name: *const i8, support_zone_compression: bool) -> Self {
        Self { scope_: ZoneStats_Scope::new(pool, name, support_zone_compression) }
    }
}

impl ZoneWithName_V8_TFAllocateFPRegisters {
    #[inline]
    pub unsafe fn new(pool: *mut ZoneStats, name: *const i8, support_zone_compression: bool) -> Self {
        Self { scope_: ZoneStats_Scope::new(pool, name, support_zone_compression) }
    }
}

impl ZoneWithName_V8_TFTurboshaftWasmRevec {
    #[inline]
    pub unsafe fn new(pool: *mut ZoneStats, name: *const i8, support_zone_compression: bool) -> Self {
        Self { scope_: ZoneStats_Scope::new(pool, name, support_zone_compression) }
    }
}

impl ZoneWithName_builtin_compilation_zone {
    #[inline]
    pub unsafe fn new(pool: *mut ZoneStats, name: *const i8, support_zone_compression: bool) -> Self {
        Self { scope_: ZoneStats_Scope::new(pool, name, support_zone_compression) }
    }
}

impl ZoneWithName_register_allocation_zone {
    #[inline]
    pub unsafe fn new(pool: *mut ZoneStats, name: *const i8, support_zone_compression: bool) -> Self {
        Self { scope_: ZoneStats_Scope::new(pool, name, support_zone_compression) }
    }
}

impl ZoneWithName_V8_TFTurboshaftBuildGraph {
    #[inline]
    pub unsafe fn new(pool: *mut ZoneStats, name: *const i8, support_zone_compression: bool) -> Self {
        Self { scope_: ZoneStats_Scope::new(pool, name, support_zone_compression) }
    }
}

impl ZoneWithName_V8_TFBuildLiveRangeBundles {
    #[inline]
    pub unsafe fn new(pool: *mut ZoneStats, name: *const i8, support_zone_compression: bool) -> Self {
        Self { scope_: ZoneStats_Scope::new(pool, name, support_zone_compression) }
    }
}

impl ZoneWithName_V8_TFPopulateReferenceMaps {
    #[inline]
    pub unsafe fn new(pool: *mut ZoneStats, name: *const i8, support_zone_compression: bool) -> Self {
        Self { scope_: ZoneStats_Scope::new(pool, name, support_zone_compression) }
    }
}

impl ZoneWithName_V8_TFTurboshaftLoopPeeling {
    #[inline]
    pub unsafe fn new(pool: *mut ZoneStats, name: *const i8, support_zone_compression: bool) -> Self {
        Self { scope_: ZoneStats_Scope::new(pool, name, support_zone_compression) }
    }
}

impl ZoneWithName_V8_TFTurboshaftWasmLowering {
    #[inline]
    pub unsafe fn new(pool: *mut ZoneStats, name: *const i8, support_zone_compression: bool) -> Self {
        Self { scope_: ZoneStats_Scope::new(pool, name, support_zone_compression) }
    }
}

impl ZoneWithName_V8_TFTurboshaftWasmOptimize {
    #[inline]
    pub unsafe fn new(pool: *mut ZoneStats, name: *const i8, support_zone_compression: bool) -> Self {
        Self { scope_: ZoneStats_Scope::new(pool, name, support_zone_compression) }
    }
}

impl ZoneWithName_V8_TFMeetRegisterConstraints {
    #[inline]
    pub unsafe fn new(pool: *mut ZoneStats, name: *const i8, support_zone_compression: bool) -> Self {
        Self { scope_: ZoneStats_Scope::new(pool, name, support_zone_compression) }
    }
}

impl ZoneWithName_V8_TFTurboshaftInt64Lowering {
    #[inline]
    pub unsafe fn new(pool: *mut ZoneStats, name: *const i8, support_zone_compression: bool) -> Self {
        Self { scope_: ZoneStats_Scope::new(pool, name, support_zone_compression) }
    }
}

impl ZoneWithName_V8_TFTurboshaftLoopUnrolling {
    #[inline]
    pub unsafe fn new(pool: *mut ZoneStats, name: *const i8, support_zone_compression: bool) -> Self {
        Self { scope_: ZoneStats_Scope::new(pool, name, support_zone_compression) }
    }
}

impl ZoneWithName_V8_TFAllocateGeneralRegisters {
    #[inline]
    pub unsafe fn new(pool: *mut ZoneStats, name: *const i8, support_zone_compression: bool) -> Self {
        Self { scope_: ZoneStats_Scope::new(pool, name, support_zone_compression) }
    }
}

impl ZoneWithName_V8_TFAllocateSimd128Registers {
    #[inline]
    pub unsafe fn new(pool: *mut ZoneStats, name: *const i8, support_zone_compression: bool) -> Self {
        Self { scope_: ZoneStats_Scope::new(pool, name, support_zone_compression) }
    }
}

impl ZoneWithName_V8_TFTurboshaftTypeAssertions {
    #[inline]
    pub unsafe fn new(pool: *mut ZoneStats, name: *const i8, support_zone_compression: bool) -> Self {
        Self { scope_: ZoneStats_Scope::new(pool, name, support_zone_compression) }
    }
}

impl ZoneWithName_V8_TFTurboshaftWasmGCOptimize {
    #[inline]
    pub unsafe fn new(pool: *mut ZoneStats, name: *const i8, support_zone_compression: bool) -> Self {
        Self { scope_: ZoneStats_Scope::new(pool, name, support_zone_compression) }
    }
}

impl ZoneWithName_V8_TFTurboshaftLoadElimination {
    #[inline]
    pub unsafe fn new(pool: *mut ZoneStats, name: *const i8, support_zone_compression: bool) -> Self {
        Self { scope_: ZoneStats_Scope::new(pool, name, support_zone_compression) }
    }
}

impl ZoneWithName_V8_TFTurboshaftMachineLowering {
    #[inline]
    pub unsafe fn new(pool: *mut ZoneStats, name: *const i8, support_zone_compression: bool) -> Self {
        Self { scope_: ZoneStats_Scope::new(pool, name, support_zone_compression) }
    }
}

impl ZoneWithName_V8_TFTurboshaftLoopOptimization {
    #[inline]
    pub unsafe fn new(pool: *mut ZoneStats, name: *const i8, support_zone_compression: bool) -> Self {
        Self { scope_: ZoneStats_Scope::new(pool, name, support_zone_compression) }
    }
}

impl ZoneWithName_V8_TFTurboshaftWasmInJSInlining {
    #[inline]
    pub unsafe fn new(pool: *mut ZoneStats, name: *const i8, support_zone_compression: bool) -> Self {
        Self { scope_: ZoneStats_Scope::new(pool, name, support_zone_compression) }
    }
}

impl ZoneWithName_6529 {
    #[inline]
    pub unsafe fn new(pool: *mut ZoneStats, name: *const i8, support_zone_compression: bool) -> Self {
        Self { scope_: ZoneStats_Scope::new(pool, name, support_zone_compression) }
    }
}

impl ZoneWithName_8bcc {
    #[inline]
    pub unsafe fn new(pool: *mut ZoneStats, name: *const i8, support_zone_compression: bool) -> Self {
        Self { scope_: ZoneStats_Scope::new(pool, name, support_zone_compression) }
    }
}

impl ZoneWithName_339c {
    #[inline]
    pub unsafe fn new(pool: *mut ZoneStats, name: *const i8, support_zone_compression: bool) -> Self {
        Self { scope_: ZoneStats_Scope::new(pool, name, support_zone_compression) }
    }
}

impl ZoneWithName_a7f4 {
    #[inline]
    pub unsafe fn new(pool: *mut ZoneStats, name: *const i8, support_zone_compression: bool) -> Self {
        Self { scope_: ZoneStats_Scope::new(pool, name, support_zone_compression) }
    }
}

impl ZoneWithName_3cea {
    #[inline]
    pub unsafe fn new(pool: *mut ZoneStats, name: *const i8, support_zone_compression: bool) -> Self {
        Self { scope_: ZoneStats_Scope::new(pool, name, support_zone_compression) }
    }
}

impl ZoneWithName_4408 {
    #[inline]
    pub unsafe fn new(pool: *mut ZoneStats, name: *const i8, support_zone_compression: bool) -> Self {
        Self { scope_: ZoneStats_Scope::new(pool, name, support_zone_compression) }
    }
}

impl ZoneWithName_88c9 {
    #[inline]
    pub unsafe fn new(pool: *mut ZoneStats, name: *const i8, support_zone_compression: bool) -> Self {
        Self { scope_: ZoneStats_Scope::new(pool, name, support_zone_compression) }
    }
}

impl ZoneWithName_17f4 {
    #[inline]
    pub unsafe fn new(pool: *mut ZoneStats, name: *const i8, support_zone_compression: bool) -> Self {
        Self { scope_: ZoneStats_Scope::new(pool, name, support_zone_compression) }
    }
}

impl ZoneWithName_90de {
    #[inline]
    pub unsafe fn new(pool: *mut ZoneStats, name: *const i8, support_zone_compression: bool) -> Self {
        Self { scope_: ZoneStats_Scope::new(pool, name, support_zone_compression) }
    }
}

impl ZoneWithName_c085 {
    #[inline]
    pub unsafe fn new(pool: *mut ZoneStats, name: *const i8, support_zone_compression: bool) -> Self {
        Self { scope_: ZoneStats_Scope::new(pool, name, support_zone_compression) }
    }
}

impl ZoneWithName_82f8 {
    #[inline]
    pub unsafe fn new(pool: *mut ZoneStats, name: *const i8, support_zone_compression: bool) -> Self {
        Self { scope_: ZoneStats_Scope::new(pool, name, support_zone_compression) }
    }
}

impl ZoneWithName_f586 {
    #[inline]
    pub unsafe fn new(pool: *mut ZoneStats, name: *const i8, support_zone_compression: bool) -> Self {
        Self { scope_: ZoneStats_Scope::new(pool, name, support_zone_compression) }
    }
}

impl ZoneWithName_28be {
    #[inline]
    pub unsafe fn new(pool: *mut ZoneStats, name: *const i8, support_zone_compression: bool) -> Self {
        Self { scope_: ZoneStats_Scope::new(pool, name, support_zone_compression) }
    }
}

impl ZoneWithName_9e7f {
    #[inline]
    pub unsafe fn new(pool: *mut ZoneStats, name: *const i8, support_zone_compression: bool) -> Self {
        Self { scope_: ZoneStats_Scope::new(pool, name, support_zone_compression) }
    }
}

impl ZoneWithName_99e1 {
    #[inline]
    pub unsafe fn new(pool: *mut ZoneStats, name: *const i8, support_zone_compression: bool) -> Self {
        Self { scope_: ZoneStats_Scope::new(pool, name, support_zone_compression) }
    }
}

impl ZoneWithName_038d {
    #[inline]
    pub unsafe fn new(pool: *mut ZoneStats, name: *const i8, support_zone_compression: bool) -> Self {
        Self { scope_: ZoneStats_Scope::new(pool, name, support_zone_compression) }
    }
}

impl ZoneWithName_98c3 {
    #[inline]
    pub unsafe fn new(pool: *mut ZoneStats, name: *const i8, support_zone_compression: bool) -> Self {
        Self { scope_: ZoneStats_Scope::new(pool, name, support_zone_compression) }
    }
}

impl ZoneWithName_8dad {
    #[inline]
    pub unsafe fn new(pool: *mut ZoneStats, name: *const i8, support_zone_compression: bool) -> Self {
        Self { scope_: ZoneStats_Scope::new(pool, name, support_zone_compression) }
    }
}

impl ZoneWithName_53a8 {
    #[inline]
    pub unsafe fn new(pool: *mut ZoneStats, name: *const i8, support_zone_compression: bool) -> Self {
        Self { scope_: ZoneStats_Scope::new(pool, name, support_zone_compression) }
    }
}

impl ZoneWithName_graph_zone {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, other: *mut Self) {
        ZoneStats_Scope::ctor(&raw mut (*this).scope_, &raw mut (*other).scope_);
    }

    #[inline]
    pub unsafe fn New_NodeOriginTable_10bd(this: *mut Self, args: *mut Self) -> *mut NodeOriginTable {
        Zone::New_NodeOriginTable_b098(Self::get(this), args)
    }

    #[inline]
    pub unsafe fn New_Graph_eed3(this: *mut Self, args: *mut Self, args_2: *mut Graph_Origin) -> *mut Graph {
        Zone::New_Graph_34dc(Self::get(this), args, args_2)
    }
}

impl ZoneWithName_codegen_zone {
    #[inline]
    pub unsafe fn New_Frame_i32_ref_cdf9(this: *mut Self, args: *mut i32, args_2: *mut Self) -> *mut Frame {
        Zone::New_Frame_i32_ref_e259(Self::get(this), args, args_2)
    }
}

impl ZoneWithName_instruction_zone {
    #[inline]
    pub unsafe fn New_a9bc(
        this: *mut Self,
        args: *mut *mut Isolate,
        args_2: *mut Self,
        args_3: *mut *mut ZoneVector_InstructionBlock_ptr,
    ) -> *mut InstructionSequence {
        Zone::New_69da(Self::get(this), args, args_2, args_3)
    }
}

impl ZoneWithName_register_allocation_zone {
    #[inline]
    pub unsafe fn New_ec68(
        this: *mut Self,
        args: *mut *const RegisterConfiguration,
        args_2: *mut Self,
        args_3: *mut *mut Frame,
        args_4: *mut *mut InstructionSequence,
        args_5: *mut *mut TickCounter,
        args_6: *mut *mut i8,
    ) -> *mut RegisterAllocationData {
        Zone::New_9858(Self::get(this), args, args_2, args_3, args_4, args_5, args_6)
    }
}

impl ZoneWithName_temp_zone {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut Zone { ZoneStats_Scope::zone(&raw mut (*this).scope_) }
}

impl ZoneWithName_graph_zone {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut Zone { ZoneStats_Scope::zone(&raw mut (*this).scope_) }
}

impl ZoneWithName_codegen_zone {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut Zone { ZoneStats_Scope::zone(&raw mut (*this).scope_) }
}

impl ZoneWithName_V8_TFResolvePhis {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut Zone { ZoneStats_Scope::zone(&raw mut (*this).scope_) }
}

impl ZoneWithName_compilation_zone {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut Zone { ZoneStats_Scope::zone(&raw mut (*this).scope_) }
}

impl ZoneWithName_instruction_zone {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut Zone { ZoneStats_Scope::zone(&raw mut (*this).scope_) }
}

impl ZoneWithName_V8_TFAssembleCode {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut Zone { ZoneStats_Scope::zone(&raw mut (*this).scope_) }
}

impl ZoneWithName_V8_TFFinalizeCode {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut Zone { ZoneStats_Scope::zone(&raw mut (*this).scope_) }
}

impl ZoneWithName_V8_TFFrameElision {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut Zone { ZoneStats_Scope::zone(&raw mut (*this).scope_) }
}

impl ZoneWithName_V8_TFConnectRanges {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut Zone { ZoneStats_Scope::zone(&raw mut (*this).scope_) }
}

impl ZoneWithName_V8_TFJumpThreading {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut Zone { ZoneStats_Scope::zone(&raw mut (*this).scope_) }
}

impl ZoneWithName_V8_TFOptimizeMoves {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut Zone { ZoneStats_Scope::zone(&raw mut (*this).scope_) }
}

impl ZoneWithName_V8_TFBuildLiveRanges {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut Zone { ZoneStats_Scope::zone(&raw mut (*this).scope_) }
}

impl ZoneWithName_V8_TFAssignSpillSlots {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut Zone { ZoneStats_Scope::zone(&raw mut (*this).scope_) }
}

impl ZoneWithName_V8_TFBlockPositioning {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut Zone { ZoneStats_Scope::zone(&raw mut (*this).scope_) }
}

impl ZoneWithName_V8_TFCommitAssignment {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut Zone { ZoneStats_Scope::zone(&raw mut (*this).scope_) }
}

impl ZoneWithName_V8_TFResolveControlFlow {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut Zone { ZoneStats_Scope::zone(&raw mut (*this).scope_) }
}

impl ZoneWithName_V8_TFAllocateFPRegisters {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut Zone { ZoneStats_Scope::zone(&raw mut (*this).scope_) }
}

impl ZoneWithName_V8_TFTurboshaftWasmRevec {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut Zone { ZoneStats_Scope::zone(&raw mut (*this).scope_) }
}

impl ZoneWithName_builtin_compilation_zone {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut Zone { ZoneStats_Scope::zone(&raw mut (*this).scope_) }
}

impl ZoneWithName_register_allocation_zone {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut Zone { ZoneStats_Scope::zone(&raw mut (*this).scope_) }
}

impl ZoneWithName_V8_TFTurboshaftBuildGraph {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut Zone { ZoneStats_Scope::zone(&raw mut (*this).scope_) }
}

impl ZoneWithName_V8_TFBuildLiveRangeBundles {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut Zone { ZoneStats_Scope::zone(&raw mut (*this).scope_) }
}

impl ZoneWithName_V8_TFPopulateReferenceMaps {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut Zone { ZoneStats_Scope::zone(&raw mut (*this).scope_) }
}

impl ZoneWithName_V8_TFTurboshaftLoopPeeling {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut Zone { ZoneStats_Scope::zone(&raw mut (*this).scope_) }
}

impl ZoneWithName_V8_TFTurboshaftWasmLowering {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut Zone { ZoneStats_Scope::zone(&raw mut (*this).scope_) }
}

impl ZoneWithName_V8_TFTurboshaftWasmOptimize {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut Zone { ZoneStats_Scope::zone(&raw mut (*this).scope_) }
}

impl ZoneWithName_V8_TFMeetRegisterConstraints {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut Zone { ZoneStats_Scope::zone(&raw mut (*this).scope_) }
}

impl ZoneWithName_V8_TFTurboshaftInt64Lowering {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut Zone { ZoneStats_Scope::zone(&raw mut (*this).scope_) }
}

impl ZoneWithName_V8_TFTurboshaftLoopUnrolling {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut Zone { ZoneStats_Scope::zone(&raw mut (*this).scope_) }
}

impl ZoneWithName_V8_TFAllocateGeneralRegisters {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut Zone { ZoneStats_Scope::zone(&raw mut (*this).scope_) }
}

impl ZoneWithName_V8_TFAllocateSimd128Registers {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut Zone { ZoneStats_Scope::zone(&raw mut (*this).scope_) }
}

impl ZoneWithName_V8_TFTurboshaftTypeAssertions {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut Zone { ZoneStats_Scope::zone(&raw mut (*this).scope_) }
}

impl ZoneWithName_V8_TFTurboshaftWasmGCOptimize {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut Zone { ZoneStats_Scope::zone(&raw mut (*this).scope_) }
}

impl ZoneWithName_V8_TFTurboshaftLoadElimination {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut Zone { ZoneStats_Scope::zone(&raw mut (*this).scope_) }
}

impl ZoneWithName_V8_TFTurboshaftMachineLowering {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut Zone { ZoneStats_Scope::zone(&raw mut (*this).scope_) }
}

impl ZoneWithName_V8_TFTurboshaftLoopOptimization {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut Zone { ZoneStats_Scope::zone(&raw mut (*this).scope_) }
}

impl ZoneWithName_V8_TFTurboshaftWasmInJSInlining {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut Zone { ZoneStats_Scope::zone(&raw mut (*this).scope_) }
}

impl ZoneWithName_6529 {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut Zone { ZoneStats_Scope::zone(&raw mut (*this).scope_) }
}

impl ZoneWithName_8bcc {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut Zone { ZoneStats_Scope::zone(&raw mut (*this).scope_) }
}

impl ZoneWithName_339c {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut Zone { ZoneStats_Scope::zone(&raw mut (*this).scope_) }
}

impl ZoneWithName_a7f4 {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut Zone { ZoneStats_Scope::zone(&raw mut (*this).scope_) }
}

impl ZoneWithName_3cea {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut Zone { ZoneStats_Scope::zone(&raw mut (*this).scope_) }
}

impl ZoneWithName_4408 {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut Zone { ZoneStats_Scope::zone(&raw mut (*this).scope_) }
}

impl ZoneWithName_88c9 {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut Zone { ZoneStats_Scope::zone(&raw mut (*this).scope_) }
}

impl ZoneWithName_17f4 {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut Zone { ZoneStats_Scope::zone(&raw mut (*this).scope_) }
}

impl ZoneWithName_90de {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut Zone { ZoneStats_Scope::zone(&raw mut (*this).scope_) }
}

impl ZoneWithName_c085 {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut Zone { ZoneStats_Scope::zone(&raw mut (*this).scope_) }
}

impl ZoneWithName_82f8 {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut Zone { ZoneStats_Scope::zone(&raw mut (*this).scope_) }
}

impl ZoneWithName_f586 {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut Zone { ZoneStats_Scope::zone(&raw mut (*this).scope_) }
}

impl ZoneWithName_28be {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut Zone { ZoneStats_Scope::zone(&raw mut (*this).scope_) }
}

impl ZoneWithName_9e7f {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut Zone { ZoneStats_Scope::zone(&raw mut (*this).scope_) }
}

impl ZoneWithName_99e1 {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut Zone { ZoneStats_Scope::zone(&raw mut (*this).scope_) }
}

impl ZoneWithName_038d {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut Zone { ZoneStats_Scope::zone(&raw mut (*this).scope_) }
}

impl ZoneWithName_98c3 {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut Zone { ZoneStats_Scope::zone(&raw mut (*this).scope_) }
}

impl ZoneWithName_8dad {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut Zone { ZoneStats_Scope::zone(&raw mut (*this).scope_) }
}

impl ZoneWithName_53a8 {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut Zone { ZoneStats_Scope::zone(&raw mut (*this).scope_) }
}

impl ZoneWithName_temp_zone {
    #[inline]
    pub unsafe fn to_Zone_ptr(this: *mut Self) -> *mut Zone { Self::get(this) }
}

impl ZoneWithName_graph_zone {
    #[inline]
    pub unsafe fn to_Zone_ptr(this: *mut Self) -> *mut Zone { Self::get(this) }
}

impl ZoneWithName_codegen_zone {
    #[inline]
    pub unsafe fn to_Zone_ptr(this: *mut Self) -> *mut Zone { Self::get(this) }
}

impl ZoneWithName_V8_TFResolvePhis {
    #[inline]
    pub unsafe fn to_Zone_ptr(this: *mut Self) -> *mut Zone { Self::get(this) }
}

impl ZoneWithName_compilation_zone {
    #[inline]
    pub unsafe fn to_Zone_ptr(this: *mut Self) -> *mut Zone { Self::get(this) }
}

impl ZoneWithName_instruction_zone {
    #[inline]
    pub unsafe fn to_Zone_ptr(this: *mut Self) -> *mut Zone { Self::get(this) }
}

impl ZoneWithName_V8_TFAssembleCode {
    #[inline]
    pub unsafe fn to_Zone_ptr(this: *mut Self) -> *mut Zone { Self::get(this) }
}

impl ZoneWithName_V8_TFFinalizeCode {
    #[inline]
    pub unsafe fn to_Zone_ptr(this: *mut Self) -> *mut Zone { Self::get(this) }
}

impl ZoneWithName_V8_TFFrameElision {
    #[inline]
    pub unsafe fn to_Zone_ptr(this: *mut Self) -> *mut Zone { Self::get(this) }
}

impl ZoneWithName_V8_TFConnectRanges {
    #[inline]
    pub unsafe fn to_Zone_ptr(this: *mut Self) -> *mut Zone { Self::get(this) }
}

impl ZoneWithName_V8_TFJumpThreading {
    #[inline]
    pub unsafe fn to_Zone_ptr(this: *mut Self) -> *mut Zone { Self::get(this) }
}

impl ZoneWithName_V8_TFOptimizeMoves {
    #[inline]
    pub unsafe fn to_Zone_ptr(this: *mut Self) -> *mut Zone { Self::get(this) }
}

impl ZoneWithName_V8_TFBuildLiveRanges {
    #[inline]
    pub unsafe fn to_Zone_ptr(this: *mut Self) -> *mut Zone { Self::get(this) }
}

impl ZoneWithName_V8_TFAssignSpillSlots {
    #[inline]
    pub unsafe fn to_Zone_ptr(this: *mut Self) -> *mut Zone { Self::get(this) }
}

impl ZoneWithName_V8_TFBlockPositioning {
    #[inline]
    pub unsafe fn to_Zone_ptr(this: *mut Self) -> *mut Zone { Self::get(this) }
}

impl ZoneWithName_V8_TFCommitAssignment {
    #[inline]
    pub unsafe fn to_Zone_ptr(this: *mut Self) -> *mut Zone { Self::get(this) }
}

impl ZoneWithName_V8_TFResolveControlFlow {
    #[inline]
    pub unsafe fn to_Zone_ptr(this: *mut Self) -> *mut Zone { Self::get(this) }
}

impl ZoneWithName_V8_TFAllocateFPRegisters {
    #[inline]
    pub unsafe fn to_Zone_ptr(this: *mut Self) -> *mut Zone { Self::get(this) }
}

impl ZoneWithName_V8_TFTurboshaftWasmRevec {
    #[inline]
    pub unsafe fn to_Zone_ptr(this: *mut Self) -> *mut Zone { Self::get(this) }
}

impl ZoneWithName_builtin_compilation_zone {
    #[inline]
    pub unsafe fn to_Zone_ptr(this: *mut Self) -> *mut Zone { Self::get(this) }
}

impl ZoneWithName_register_allocation_zone {
    #[inline]
    pub unsafe fn to_Zone_ptr(this: *mut Self) -> *mut Zone { Self::get(this) }
}

impl ZoneWithName_V8_TFTurboshaftBuildGraph {
    #[inline]
    pub unsafe fn to_Zone_ptr(this: *mut Self) -> *mut Zone { Self::get(this) }
}

impl ZoneWithName_V8_TFBuildLiveRangeBundles {
    #[inline]
    pub unsafe fn to_Zone_ptr(this: *mut Self) -> *mut Zone { Self::get(this) }
}

impl ZoneWithName_V8_TFPopulateReferenceMaps {
    #[inline]
    pub unsafe fn to_Zone_ptr(this: *mut Self) -> *mut Zone { Self::get(this) }
}

impl ZoneWithName_V8_TFTurboshaftLoopPeeling {
    #[inline]
    pub unsafe fn to_Zone_ptr(this: *mut Self) -> *mut Zone { Self::get(this) }
}

impl ZoneWithName_V8_TFTurboshaftWasmLowering {
    #[inline]
    pub unsafe fn to_Zone_ptr(this: *mut Self) -> *mut Zone { Self::get(this) }
}

impl ZoneWithName_V8_TFTurboshaftWasmOptimize {
    #[inline]
    pub unsafe fn to_Zone_ptr(this: *mut Self) -> *mut Zone { Self::get(this) }
}

impl ZoneWithName_V8_TFMeetRegisterConstraints {
    #[inline]
    pub unsafe fn to_Zone_ptr(this: *mut Self) -> *mut Zone { Self::get(this) }
}

impl ZoneWithName_V8_TFTurboshaftInt64Lowering {
    #[inline]
    pub unsafe fn to_Zone_ptr(this: *mut Self) -> *mut Zone { Self::get(this) }
}

impl ZoneWithName_V8_TFTurboshaftLoopUnrolling {
    #[inline]
    pub unsafe fn to_Zone_ptr(this: *mut Self) -> *mut Zone { Self::get(this) }
}

impl ZoneWithName_V8_TFAllocateGeneralRegisters {
    #[inline]
    pub unsafe fn to_Zone_ptr(this: *mut Self) -> *mut Zone { Self::get(this) }
}

impl ZoneWithName_V8_TFAllocateSimd128Registers {
    #[inline]
    pub unsafe fn to_Zone_ptr(this: *mut Self) -> *mut Zone { Self::get(this) }
}

impl ZoneWithName_V8_TFTurboshaftTypeAssertions {
    #[inline]
    pub unsafe fn to_Zone_ptr(this: *mut Self) -> *mut Zone { Self::get(this) }
}

impl ZoneWithName_V8_TFTurboshaftWasmGCOptimize {
    #[inline]
    pub unsafe fn to_Zone_ptr(this: *mut Self) -> *mut Zone { Self::get(this) }
}

impl ZoneWithName_V8_TFTurboshaftLoadElimination {
    #[inline]
    pub unsafe fn to_Zone_ptr(this: *mut Self) -> *mut Zone { Self::get(this) }
}

impl ZoneWithName_V8_TFTurboshaftMachineLowering {
    #[inline]
    pub unsafe fn to_Zone_ptr(this: *mut Self) -> *mut Zone { Self::get(this) }
}

impl ZoneWithName_V8_TFTurboshaftLoopOptimization {
    #[inline]
    pub unsafe fn to_Zone_ptr(this: *mut Self) -> *mut Zone { Self::get(this) }
}

impl ZoneWithName_V8_TFTurboshaftWasmInJSInlining {
    #[inline]
    pub unsafe fn to_Zone_ptr(this: *mut Self) -> *mut Zone { Self::get(this) }
}

impl ZoneWithName_6529 {
    #[inline]
    pub unsafe fn to_Zone_ptr(this: *mut Self) -> *mut Zone { Self::get(this) }
}

impl ZoneWithName_8bcc {
    #[inline]
    pub unsafe fn to_Zone_ptr(this: *mut Self) -> *mut Zone { Self::get(this) }
}

impl ZoneWithName_339c {
    #[inline]
    pub unsafe fn to_Zone_ptr(this: *mut Self) -> *mut Zone { Self::get(this) }
}

impl ZoneWithName_a7f4 {
    #[inline]
    pub unsafe fn to_Zone_ptr(this: *mut Self) -> *mut Zone { Self::get(this) }
}

impl ZoneWithName_3cea {
    #[inline]
    pub unsafe fn to_Zone_ptr(this: *mut Self) -> *mut Zone { Self::get(this) }
}

impl ZoneWithName_4408 {
    #[inline]
    pub unsafe fn to_Zone_ptr(this: *mut Self) -> *mut Zone { Self::get(this) }
}

impl ZoneWithName_88c9 {
    #[inline]
    pub unsafe fn to_Zone_ptr(this: *mut Self) -> *mut Zone { Self::get(this) }
}

impl ZoneWithName_17f4 {
    #[inline]
    pub unsafe fn to_Zone_ptr(this: *mut Self) -> *mut Zone { Self::get(this) }
}

impl ZoneWithName_90de {
    #[inline]
    pub unsafe fn to_Zone_ptr(this: *mut Self) -> *mut Zone { Self::get(this) }
}

impl ZoneWithName_c085 {
    #[inline]
    pub unsafe fn to_Zone_ptr(this: *mut Self) -> *mut Zone { Self::get(this) }
}

impl ZoneWithName_82f8 {
    #[inline]
    pub unsafe fn to_Zone_ptr(this: *mut Self) -> *mut Zone { Self::get(this) }
}

impl ZoneWithName_f586 {
    #[inline]
    pub unsafe fn to_Zone_ptr(this: *mut Self) -> *mut Zone { Self::get(this) }
}

impl ZoneWithName_28be {
    #[inline]
    pub unsafe fn to_Zone_ptr(this: *mut Self) -> *mut Zone { Self::get(this) }
}

impl ZoneWithName_9e7f {
    #[inline]
    pub unsafe fn to_Zone_ptr(this: *mut Self) -> *mut Zone { Self::get(this) }
}

impl ZoneWithName_99e1 {
    #[inline]
    pub unsafe fn to_Zone_ptr(this: *mut Self) -> *mut Zone { Self::get(this) }
}

impl ZoneWithName_038d {
    #[inline]
    pub unsafe fn to_Zone_ptr(this: *mut Self) -> *mut Zone { Self::get(this) }
}

impl ZoneWithName_98c3 {
    #[inline]
    pub unsafe fn to_Zone_ptr(this: *mut Self) -> *mut Zone { Self::get(this) }
}

impl ZoneWithName_8dad {
    #[inline]
    pub unsafe fn to_Zone_ptr(this: *mut Self) -> *mut Zone { Self::get(this) }
}

impl ZoneWithName_53a8 {
    #[inline]
    pub unsafe fn to_Zone_ptr(this: *mut Self) -> *mut Zone { Self::get(this) }
}

impl ZoneWithName_graph_zone {
    #[inline]
    pub unsafe fn op_arrow(this: *mut Self) -> *mut Zone { Self::get(this) }
}

impl ZoneWithName_compilation_zone {
    #[inline]
    pub unsafe fn op_arrow(this: *mut Self) -> *mut Zone { Self::get(this) }
}

impl ZoneWithName_graph_zone {
    #[inline]
    pub unsafe fn Destroy(this: *mut Self) { ZoneStats_Scope::Destroy(&raw mut (*this).scope_); }
}
