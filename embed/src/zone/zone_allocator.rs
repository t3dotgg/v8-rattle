// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/zone/zone-allocator.h
// What libv8.so has in another form than src/zone/zone_allocator.rs, or alone.

use super::*;
use crate::lib::list::__list_node;
use crate::lib::tree::__tree_node_2;
use crate::src::codegen::safepoint_table::CompressedEntry;
use crate::src::compiler::backend::instruction::RpoNumber;
use crate::src::compiler::backend::register_allocator::RangeUseCount;
use crate::src::compiler::backend::register_allocator_verifier::PendingAssessment;
use crate::src::compiler::bytecode_analysis::LoopStackEntry;
use crate::src::compiler::bytecode_graph_builder::{ExceptionHandler, IteratorsStates};
use crate::src::compiler::control_equivalence::DFSStackEntry;
use crate::src::compiler::escape_analysis::EffectGraphReducerNodeState;
use crate::src::compiler::graph_reducer::GraphReducerNodeState;
use crate::src::compiler::heap_refs::MapRef;
use crate::src::compiler::simplified_lowering::RepresentationSelectorNodeState;
use crate::src::compiler::turboshaft::operations::Simd128ShuffleOp;
use crate::src::compiler::turboshaft::snapshot_table::{
    SnapshotTableEntry, SnapshotTableEntryNoKeyData, SnapshotTableSnapshotData,
};
use crate::src::compiler::turboshaft::wasm_shuffle_reducer::ShuffleWindow;
use crate::src::copies::lib::tuple::TupleValueNode;
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::container_memory::AlignedType4;
use crate::src::maglev::maglev_graph_builder::HandlerTableEntry;
use crate::src::objects::deoptimization_data::DeoptimizationLiteral;
use crate::src::parsing::parser::ExportClauseData;
use crate::src::regexp::regexp_ast::Interval;
use crate::src::wasm::baseline::liftoff_varstate::LiftoffVarState;
use crate::src::wasm::turboshaft_graph_interface::Value;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::AlignedType;

rt::forward!(ZoneAllocator<RangeUseCount> as Allocate<RangeUseCount>: allocate(this: *mut Self, length: usize) -> *mut RangeUseCount = Self::allocate);

rt::forward!(ZoneAllocator<AlignedType4> as Allocate<AlignedType4>: allocate(this: *mut Self, length: usize) -> *mut AlignedType4 = Self::allocate);

rt::forward!(ZoneAllocator<AlignedType<8>> as Allocate<AlignedType<8>>: allocate(this: *mut Self, length: usize) -> *mut AlignedType<8> = Self::allocate);

rt::forward!(ZoneBoolAllocator as Allocate<bool>: allocate(this: *mut Self, length: usize) -> *mut bool = Self::allocate);

rt::forward!(ZoneAllocator<*const Simd128ShuffleOp> as Allocate<*const Simd128ShuffleOp>: allocate(this: *mut Self, length: usize) -> *mut *const Simd128ShuffleOp = Self::allocate);

impl<T: Copy> Allocate<*mut T> for ZoneAllocator<*mut T> {
    #[inline(always)]
    unsafe fn allocate(this: *mut Self, length: usize) -> *mut *mut T {
        ZoneAllocator::<*mut T>::allocate(this, length)
    }
}

rt::forward!(ZoneIntAllocator as Allocate<i32>: allocate(this: *mut Self, length: usize) -> *mut i32 = Self::allocate);

impl<const N: i32> Allocate<__forward_list_node<Handle<InState<SourceTextModule, N>>>>
    for ZoneAllocator<__forward_list_node<Handle<InState<SourceTextModule, N>>>>
{
    #[inline(always)]
    unsafe fn allocate(
        this: *mut Self,
        length: usize,
    ) -> *mut __forward_list_node<Handle<InState<SourceTextModule, N>>> {
        ZoneAllocator::<__forward_list_node<Handle<InState<SourceTextModule, N>>>>::allocate(this, length)
    }
}

impl<T: Copy, U: Copy> Allocate<__hash_node<T, U>> for ZoneAllocator<__hash_node<T, U>> {
    #[inline(always)]
    unsafe fn allocate(this: *mut Self, length: usize) -> *mut __hash_node<T, U> {
        ZoneAllocator::<__hash_node<T, U>>::allocate(this, length)
    }
}

impl<T: Copy> Allocate<__list_node<T>> for ZoneAllocator<__list_node<T>> {
    #[inline(always)]
    unsafe fn allocate(this: *mut Self, length: usize) -> *mut __list_node<T> {
        ZoneAllocator::<__list_node<T>>::allocate(this, length)
    }
}

impl<T: Copy, U: Copy> Allocate<__tree_node<T, U>> for ZoneAllocator<__tree_node<T, U>> {
    #[inline(always)]
    unsafe fn allocate(this: *mut Self, length: usize) -> *mut __tree_node<T, U> {
        ZoneAllocator::<__tree_node<T, U>>::allocate(this, length)
    }
}

impl<T: Copy, U: Copy> Allocate<__tree_node_2<T, U>> for ZoneAllocator<__tree_node_2<T, U>> {
    #[inline(always)]
    unsafe fn allocate(this: *mut Self, length: usize) -> *mut __tree_node_2<T, U> {
        ZoneAllocator::<__tree_node_2<T, U>>::allocate(this, length)
    }
}

impl<T: Copy, U: Copy> Allocate<pair<T, U>> for ZoneAllocator<pair<T, U>> {
    #[inline(always)]
    unsafe fn allocate(this: *mut Self, length: usize) -> *mut pair<T, U> {
        ZoneAllocator::<pair<T, U>>::allocate(this, length)
    }
}

rt::forward!(ZoneAllocator<TupleValueNode> as Allocate<TupleValueNode>: allocate(this: *mut Self, length: usize) -> *mut TupleValueNode = Self::allocate);

rt::forward!(ZoneAllocator<usize> as Allocate<usize>: allocate(this: *mut Self, length: usize) -> *mut usize = Self::allocate);

rt::forward!(ZoneAllocator<DeoptimizationLiteral> as Allocate<DeoptimizationLiteral>: allocate(this: *mut Self, length: usize) -> *mut DeoptimizationLiteral = Self::allocate);

impl<T: Copy> Allocate<Handle<T>> for ZoneAllocator<Handle<T>> {
    #[inline(always)]
    unsafe fn allocate(this: *mut Self, length: usize) -> *mut Handle<T> {
        ZoneAllocator::<Handle<T>>::allocate(this, length)
    }
}

rt::forward!(ZoneAllocator<ExportClauseData> as Allocate<ExportClauseData>: allocate(this: *mut Self, length: usize) -> *mut ExportClauseData = Self::allocate);

rt::forward!(ZoneAllocator<CompressedEntry> as Allocate<CompressedEntry>: allocate(this: *mut Self, length: usize) -> *mut CompressedEntry = Self::allocate);

rt::forward!(ZoneAllocator<LoopStackEntry> as Allocate<LoopStackEntry>: allocate(this: *mut Self, length: usize) -> *mut LoopStackEntry = Self::allocate);

rt::forward!(ZoneAllocator<ExceptionHandler> as Allocate<ExceptionHandler>: allocate(this: *mut Self, length: usize) -> *mut ExceptionHandler = Self::allocate);

rt::forward!(ZoneAllocator<IteratorsStates> as Allocate<IteratorsStates>: allocate(this: *mut Self, length: usize) -> *mut IteratorsStates = Self::allocate);

rt::forward!(ZoneAllocator<DFSStackEntry> as Allocate<DFSStackEntry>: allocate(this: *mut Self, length: usize) -> *mut DFSStackEntry = Self::allocate);

rt::forward!(ZoneAllocator<EffectGraphReducerNodeState> as Allocate<EffectGraphReducerNodeState>: allocate(this: *mut Self, length: usize) -> *mut EffectGraphReducerNodeState = Self::allocate);

rt::forward!(ZoneAllocator<GraphReducerNodeState> as Allocate<GraphReducerNodeState>: allocate(this: *mut Self, length: usize) -> *mut GraphReducerNodeState = Self::allocate);

rt::forward!(ZoneAllocator<MapRef> as Allocate<MapRef>: allocate(this: *mut Self, length: usize) -> *mut MapRef = Self::allocate);

rt::forward!(ZoneAllocator<RepresentationSelectorNodeState> as Allocate<RepresentationSelectorNodeState>: allocate(this: *mut Self, length: usize) -> *mut RepresentationSelectorNodeState = Self::allocate);

rt::forward!(ZoneAllocator<RpoNumber> as Allocate<RpoNumber>: allocate(this: *mut Self, length: usize) -> *mut RpoNumber = Self::allocate);

rt::forward!(ZoneAllocator<OpIndex> as Allocate<OpIndex>: allocate(this: *mut Self, length: usize) -> *mut OpIndex = Self::allocate);

impl<T: Copy, U: Copy> Allocate<SnapshotTableSnapshotData<T, U>> for ZoneAllocator<SnapshotTableSnapshotData<T, U>> {
    #[inline(always)]
    unsafe fn allocate(this: *mut Self, length: usize) -> *mut SnapshotTableSnapshotData<T, U> {
        ZoneAllocator::<SnapshotTableSnapshotData<T, U>>::allocate(this, length)
    }
}

impl<T: Copy, U: Copy> Allocate<SnapshotTableEntry<T, U>> for ZoneAllocator<SnapshotTableEntry<T, U>> {
    #[inline(always)]
    unsafe fn allocate(this: *mut Self, length: usize) -> *mut SnapshotTableEntry<T, U> {
        ZoneAllocator::<SnapshotTableEntry<T, U>>::allocate(this, length)
    }
}

impl<T: Copy> Allocate<SnapshotTableEntryNoKeyData<T>> for ZoneAllocator<SnapshotTableEntryNoKeyData<T>> {
    #[inline(always)]
    unsafe fn allocate(this: *mut Self, length: usize) -> *mut SnapshotTableEntryNoKeyData<T> {
        ZoneAllocator::<SnapshotTableEntryNoKeyData<T>>::allocate(this, length)
    }
}

rt::forward!(ZoneAllocator<ShuffleWindow> as Allocate<ShuffleWindow>: allocate(this: *mut Self, length: usize) -> *mut ShuffleWindow = Self::allocate);

rt::forward!(ZoneAllocator<HandlerTableEntry> as Allocate<HandlerTableEntry>: allocate(this: *mut Self, length: usize) -> *mut HandlerTableEntry = Self::allocate);

rt::forward!(ZoneAllocator<Interval> as Allocate<Interval>: allocate(this: *mut Self, length: usize) -> *mut Interval = Self::allocate);

rt::forward!(ZoneAllocator<Value> as Allocate<Value>: allocate(this: *mut Self, length: usize) -> *mut Value = Self::allocate);

rt::forward!(ZoneAllocator<LiftoffVarState> as Allocate<LiftoffVarState>: allocate(this: *mut Self, length: usize) -> *mut LiftoffVarState = Self::allocate);

impl<T: Copy> Allocate<*mut T> for RecyclingZoneAllocator<*mut T> {
    #[inline(always)]
    unsafe fn allocate(this: *mut Self, n: usize) -> *mut *mut T { RecyclingZoneAllocator::<*mut T>::allocate(this, n) }
}

rt::forward!(RecyclingZoneAllocator<i32> as Allocate<i32>: allocate(this: *mut Self, n: usize) -> *mut i32 = Self::allocate);

rt::forward!(RecyclingZoneAllocator<__list_node<i32>> as Allocate<__list_node<i32>>: allocate(this: *mut Self, n: usize) -> *mut __list_node<i32> = Self::allocate);

rt::forward!(RecyclingZoneAllocator<__tree_node_2<i32>> as Allocate<__tree_node_2<i32>>: allocate(this: *mut Self, n: usize) -> *mut __tree_node_2<i32> = Self::allocate);

rt::forward!(RecyclingZoneAllocator<pair<*const PendingAssessment, i32>> as Allocate<pair<*const PendingAssessment, i32>>: allocate(this: *mut Self, n: usize) -> *mut pair<*const PendingAssessment, i32> = Self::allocate);

rt::forward!(RecyclingZoneAllocator<usize> as Allocate<usize>: allocate(this: *mut Self, n: usize) -> *mut usize = Self::allocate);

rt::forward!(RecyclingZoneAllocator<DeoptimizationLiteral> as Allocate<DeoptimizationLiteral>: allocate(this: *mut Self, n: usize) -> *mut DeoptimizationLiteral = Self::allocate);

impl<T: Copy> Allocate<Handle<T>> for RecyclingZoneAllocator<Handle<T>> {
    #[inline(always)]
    unsafe fn allocate(this: *mut Self, n: usize) -> *mut Handle<T> {
        RecyclingZoneAllocator::<Handle<T>>::allocate(this, n)
    }
}

rt::forward!(RecyclingZoneAllocator<CompressedEntry> as Allocate<CompressedEntry>: allocate(this: *mut Self, n: usize) -> *mut CompressedEntry = Self::allocate);

rt::forward!(RecyclingZoneAllocator<LoopStackEntry> as Allocate<LoopStackEntry>: allocate(this: *mut Self, n: usize) -> *mut LoopStackEntry = Self::allocate);

rt::forward!(RecyclingZoneAllocator<ExceptionHandler> as Allocate<ExceptionHandler>: allocate(this: *mut Self, n: usize) -> *mut ExceptionHandler = Self::allocate);

rt::forward!(RecyclingZoneAllocator<IteratorsStates> as Allocate<IteratorsStates>: allocate(this: *mut Self, n: usize) -> *mut IteratorsStates = Self::allocate);

rt::forward!(RecyclingZoneAllocator<DFSStackEntry> as Allocate<DFSStackEntry>: allocate(this: *mut Self, n: usize) -> *mut DFSStackEntry = Self::allocate);

rt::forward!(RecyclingZoneAllocator<EffectGraphReducerNodeState> as Allocate<EffectGraphReducerNodeState>: allocate(this: *mut Self, n: usize) -> *mut EffectGraphReducerNodeState = Self::allocate);

rt::forward!(RecyclingZoneAllocator<GraphReducerNodeState> as Allocate<GraphReducerNodeState>: allocate(this: *mut Self, n: usize) -> *mut GraphReducerNodeState = Self::allocate);

rt::forward!(RecyclingZoneAllocator<RepresentationSelectorNodeState> as Allocate<RepresentationSelectorNodeState>: allocate(this: *mut Self, n: usize) -> *mut RepresentationSelectorNodeState = Self::allocate);

rt::forward!(RecyclingZoneAllocator<RpoNumber> as Allocate<RpoNumber>: allocate(this: *mut Self, n: usize) -> *mut RpoNumber = Self::allocate);

rt::forward!(RecyclingZoneAllocator<OpIndex> as Allocate<OpIndex>: allocate(this: *mut Self, n: usize) -> *mut OpIndex = Self::allocate);

impl<T: Copy, U: Copy> Allocate<SnapshotTableSnapshotData<T, U>>
    for RecyclingZoneAllocator<SnapshotTableSnapshotData<T, U>>
{
    #[inline(always)]
    unsafe fn allocate(this: *mut Self, n: usize) -> *mut SnapshotTableSnapshotData<T, U> {
        RecyclingZoneAllocator::<SnapshotTableSnapshotData<T, U>>::allocate(this, n)
    }
}

impl<T: Copy, U: Copy> Allocate<SnapshotTableEntry<T, U>> for RecyclingZoneAllocator<SnapshotTableEntry<T, U>> {
    #[inline(always)]
    unsafe fn allocate(this: *mut Self, n: usize) -> *mut SnapshotTableEntry<T, U> {
        RecyclingZoneAllocator::<SnapshotTableEntry<T, U>>::allocate(this, n)
    }
}

impl<T: Copy> Allocate<SnapshotTableEntryNoKeyData<T>> for RecyclingZoneAllocator<SnapshotTableEntryNoKeyData<T>> {
    #[inline(always)]
    unsafe fn allocate(this: *mut Self, n: usize) -> *mut SnapshotTableEntryNoKeyData<T> {
        RecyclingZoneAllocator::<SnapshotTableEntryNoKeyData<T>>::allocate(this, n)
    }
}

rt::forward!(RecyclingZoneAllocator<HandlerTableEntry> as Allocate<HandlerTableEntry>: allocate(this: *mut Self, n: usize) -> *mut HandlerTableEntry = Self::allocate);
