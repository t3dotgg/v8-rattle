// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/small-vector.h

use crate::include::v8_isolate::UseCounterFeature;
use crate::lib::algorithm::{copy, copy_ptr, copy_ptr_2, move_backward, move_ptr};
use crate::lib::bit::bit_ceil;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{
    begin_small_zone_vector, distance, end_small_zone_vector, make_reverse_iterator, reverse_iterator,
};
use crate::lib::memory::{allocator, destroy_n, uninitialized_copy, uninitialized_move, uninitialized_move_2};
use crate::lib::tuple::tuple_3;
use crate::lib::utility::pair;
use crate::src::base::address_region::AddressRegion;
use crate::src::base::logging::{OOMType, fatal_oom};
use crate::src::base::memcopy::mem_copy;
use crate::src::base::small_vector::{
    CallTargetVector, ParallelItemList, SmallVector, SmallVectorLeafNode_3, SmallVectorLeafNode_4, SmallVectorObject8,
    SmallVectorTreeNodeBase_3, SmallVectorTreeNodeBase_4, SmallVectorZoneAllocator,
};
use crate::src::base::vector::Vector;
use crate::src::codegen::label::Label;
use crate::src::codegen::machine_type::MachineRepresentation;
use crate::src::codegen::tnode::TNode;
use crate::src::common::globals::BranchHint;
use crate::src::compiler::backend::instruction::InstructionOperand;
use crate::src::compiler::backend::instruction_scheduler::ScheduleGraphNode;
use crate::src::compiler::heap_refs::MapRef;
use crate::src::compiler::node::{Edge, Node};
use crate::src::compiler::turboshaft::graph::Block;
use crate::src::compiler::turboshaft::index::{Any, OpIndex, Simd128, V};
use crate::src::compiler::turboshaft::operations::{
    FrameStateOp, LoadOp, Operation, PhiOp, Simd128LoadPairDeinterleaveOpKind, Simd128ShuffleOp, SwitchOpCase,
};
use crate::src::compiler::turboshaft::representations::{MemoryRepresentation, RegisterRepresentation};
use crate::src::compiler::turboshaft::snapshot_table::SnapshotTableSnapshot;
use crate::src::compiler::turboshaft::types::Type;
use crate::src::compiler::turboshaft::wasm_shuffle_reducer::{DeinterleaveLoadCandidate, DotCandidate, ShuffleWindow};
use crate::src::compiler::wasm_inlining_into_js::WasmIntoJSInlinerImplValue;
use crate::src::copies::lib::memory;
use crate::src::deoptimizer::translated_state::TranslatedFrame;
use crate::src::execution::frames::FrameSummary;
use crate::src::handles::handles::{DirectHandle, DirectHandleUnchecked, Handle, Handle_2};
use crate::src::heap::local_heap::LocalHeap;
use crate::src::json::json_stringifier::ContinuationRecord;
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_code_generator::ExceptionHandlerTrampolineBuilderMove;
use crate::src::maglev::maglev_interpreter_frame_state::PhiMaps;
use crate::src::maglev::maglev_ir::{ControlNode, ValueNode, VirtualObject};
use crate::src::maglev::maglev_kna_map::{LeafNode, LeafNodePropertyKey, TreeNodeBase, TreeNodeBasePropertyKey};
use crate::src::maglev::maglev_known_node_aspects::{AvailableExpression, NodeInfo};
use crate::src::maglev::maglev_phi_representation_selector::UntaggingKind;
use crate::src::maglev::maglev_regalloc_node_info::ValueLocation;
use crate::src::maglev::turbolev_escape_analysis::ObjectField;
use crate::src::objects::instance_type::InstanceType;
use crate::src::objects::map::Map;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::Boolean;
use crate::src::objects::string::String;
use crate::src::objects::tagged::Tagged;
use crate::src::regexp::regexp_ast::Interval;
use crate::src::wasm::baseline::liftoff_assembler::LiftoffStackSlotsSlot;
use crate::src::wasm::baseline::liftoff_register::RegPairHalf;
use crate::src::wasm::baseline::liftoff_varstate::LiftoffVarState;
use crate::src::wasm::constant_expression_interface::ConstantExpressionInterfaceValue;
use crate::src::wasm::decoder::{FullValidationTag, NoValidationTag};
use crate::src::wasm::function_body_decoder_impl::DecodedLocalEntry;
use crate::src::wasm::turboshaft_graph_interface::Value;
use crate::src::wasm::value_type::ValueType;
use crate::src::wasm::wasm_engine::LogOutstandingCodesForIsolateScriptData;
use crate::src::zone::zone_allocator::ZoneAllocator;
use crate::src::zone::zone_containers::SmallZoneVector;
use rt::{Place as _, Ptr, Text as _};

pub const INLINE_SIZE_8: usize = 8;

pub const INLINE_SIZE_4: usize = 4;

pub const INLINE_SIZE_16: usize = 16;

pub const INLINE_SIZE_2: usize = 2;

pub const INLINE_SIZE_32: usize = 32;

pub const INLINE_SIZE_128: usize = 128;

pub const INLINE_SIZE_64: usize = 64;

pub const INLINE_SIZE_1: usize = 1;

pub const INLINE_SIZE_10: usize = 10;

pub const INLINE_SIZE_3: usize = 3;

impl SmallVector<UseCounterFeature, 26> {
    pub const INLINE_SIZE: usize = 26;

    #[inline]
    pub unsafe fn construct(&self) {
        self.m().begin = self.inline_storage_begin_mut();
        self.m().end = self.begin;
        self.m().end_of_storage = self.begin.add(Self::INLINE_SIZE);
    }
}

pub const INLINE_SIZE_5: usize = 5;

impl SmallVector<Ptr<Node>, 19> {
    pub const INLINE_SIZE: usize = 19;
}

impl SmallVector<OpIndex, 6> {
    pub const INLINE_SIZE: usize = 6;
}

impl SmallVectorZoneAllocator<ShuffleWindow, 8> {
    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) {
        self.m().allocator = other.allocator;
        self.m().begin = self.inline_storage_begin_mut();
        self.m().end = self.begin;
        self.m().end_of_storage = self.begin.add(INLINE_SIZE_8);
        self.assign(other);
    }

    #[inline]
    pub unsafe fn assign(&self, other: Ptr<Self>) -> Ptr<Self> {
        if self.p() == other {
            return self.p();
        }
        let other_size = other.size();
        if self.capacity() < other_size {
            // Create large-enough heap-allocated storage.
            self.m().begin = self.allocate_dynamic_storage(other_size);
            self.m().end_of_storage = self.begin.add(other_size);
            uninitialized_copy(other.begin, other.end, self.begin);
        } else {
            copy_ptr_2::<_, 10>(other.begin, other.end, self.begin);
        }
        self.m().end = self.begin.add(other_size);
        self.p()
    }
}

impl SmallVector<FrameSummary, 3> {
    #[inline]
    pub unsafe fn construct_move_frame_summary(&self, other: Ptr<Self>) {
        self.m().begin = self.inline_storage_begin_mut();
        self.m().end = self.begin;
        self.m().end_of_storage = self.begin.add(INLINE_SIZE_3);
        self.assign_move_frame_summary(other);
    }

    #[inline]
    pub unsafe fn assign_move_frame_summary(&self, other: Ptr<Self>) -> Ptr<Self> {
        if self.p() == other {
            return self.p();
        }
        if other.is_big() {
            self.free_storage();
            self.m().begin = other.begin;
            self.m().end = other.end;
            self.m().end_of_storage = other.end_of_storage;
        } else {
            // DCHECK_GE(capacity(), other.size());  // Sanity check.
            let other_size = other.size();
            let to_move = (other_size as isize).min(rt::ptr_diff(self.end, self.begin));
            move_ptr::<FrameSummary>(other.begin, other.begin.offset(to_move), self.begin);
            if other.begin.offset(to_move) < other.end {
                uninitialized_move(other.begin.offset(to_move), other.end, self.begin.offset(to_move));
            } else {
                destroy_n(self.begin.offset(to_move), self.size().wrapping_sub(to_move as usize));
            }
            self.m().end = self.begin.add(other_size);
        }
        other.reset_to_inline_storage_2::<{ INLINE_SIZE_3 }>();
        self.p()
    }

    #[inline]
    pub unsafe fn push_back_frame_summary(&self, x: Ptr<FrameSummary>) {
        if self.end == self.end_of_storage {
            self.grow_and_push_back_frame_summary(Ptr::to(&mut rt::scoped(*x).0));
            return;
        }
        self.emplace_back_unchecked(x);
    }

    /// Grows the backing store by a factor of two. Returns the new end of the used
    /// storage (this reduces binary size).
    #[inline(never)]
    pub unsafe fn grow_frame_summary(&self) { self.grow_with_min_capacity_frame_summary(0); }

    #[inline(never)]
    pub unsafe fn grow_and_push_back_frame_summary(&self, x: Ptr<FrameSummary>) {
        self.grow_frame_summary();
        self.emplace_back_unchecked(x);
    }

    /// Grows the backing store by a factor of two, and at least to {min_capacity}.
    #[inline(never)]
    pub unsafe fn grow_with_min_capacity_frame_summary(&self, min_capacity: usize) {
        let in_use = rt::ptr_diff(self.end, self.begin) as usize;
        let new_capacity = bit_ceil(min_capacity.max(2usize.wrapping_mul(self.capacity())));
        let new_storage = self.allocate_dynamic_storage(new_capacity);
        if new_storage.is_null() {
            fatal_oom(OOMType::Process, c"base::SmallVector::Grow".p());
        }
        uninitialized_move(self.begin, self.end, new_storage);
        self.free_storage();
        self.m().begin = new_storage;
        self.m().end = new_storage.add(in_use);
        self.m().end_of_storage = new_storage.add(new_capacity);
    }
}

impl SmallVector<pair<InstanceType, MapRef>, 3> {
    #[inline(always)]
    pub unsafe fn construct_with_init_instance_type(
        &self,
        init: initializer_list<pair<InstanceType, MapRef>>,
        allocator: allocator<pair<InstanceType, MapRef>>,
    ) {
        self.m().begin = self.inline_storage_begin_mut();
        self.m().end = self.begin;
        self.m().end_of_storage = self.begin.add(INLINE_SIZE_3);
        if init.size() > self.capacity() {
            self.grow_with_min_capacity_instance_type(init.size());
        }
        // DCHECK_GE(capacity(), init.size());  // Sanity check.
        uninitialized_move(init.begin(), init.end(), self.begin);
        self.m().end = self.begin.add(init.size());
    }

    #[inline]
    pub unsafe fn destroy_instance_type(&self) { self.free_storage_instance_type(); }

    #[inline]
    pub unsafe fn assign_move_instance_type(&self, other: Ptr<Self>) -> Ptr<Self> {
        if self.p() == other {
            return self.p();
        }
        if other.is_big() {
            self.free_storage_instance_type();
            self.m().begin = other.begin;
            self.m().end = other.end;
            self.m().end_of_storage = other.end_of_storage;
        } else {
            // DCHECK_GE(capacity(), other.size());  // Sanity check.
            let other_size = other.size();
            let to_move = (other_size as isize).min(rt::ptr_diff(self.end, self.begin));
            move_ptr::<pair<InstanceType, MapRef>>(other.begin, other.begin.offset(to_move), self.begin);
            if other.begin.offset(to_move) < other.end {
                uninitialized_move(other.begin.offset(to_move), other.end, self.begin.offset(to_move));
            }
            self.m().end = self.begin.add(other_size);
        }
        other.reset_to_inline_storage_instance_type();
        self.p()
    }

    #[inline(never)]
    pub unsafe fn grow_with_min_capacity_instance_type(&self, min_capacity: usize) {
        let in_use = rt::ptr_diff(self.end, self.begin) as usize;
        let new_capacity = bit_ceil(min_capacity.max(2usize.wrapping_mul(self.capacity())));
        let new_storage = self.allocate_dynamic_storage(new_capacity);
        if new_storage.is_null() {
            fatal_oom(OOMType::Process, c"base::SmallVector::Grow".p());
        }
        uninitialized_move(self.begin, self.end, new_storage);
        self.free_storage_instance_type();
        self.m().begin = new_storage;
        self.m().end = new_storage.add(in_use);
        self.m().end_of_storage = new_storage.add(new_capacity);
    }

    /// Mostly there is nothing to do, so the test isn't worth a call.
    #[inline(always)]
    pub unsafe fn free_storage_instance_type(&self) {
        if self.is_big() || !self.empty() {
            self.free_storage_slow();
        }
    }

    /// Clear and go back to inline storage. Dynamic storage is *not* freed. For
    /// internal use only.
    #[inline]
    pub unsafe fn reset_to_inline_storage_instance_type(&self) {
        if !self.is_big() {}
        self.m().begin = self.inline_storage_begin_mut();
        self.m().end = self.begin;
        self.m().end_of_storage = self.begin.add(INLINE_SIZE_3);
    }
}

impl SmallVectorZoneAllocator<LiftoffVarState, 16> {
    #[inline]
    pub unsafe fn assign(&self, other: Ptr<Self>) -> Ptr<Self> {
        if self.p() == other {
            return self.p();
        }
        let other_size = other.size();
        if self.capacity() < other_size {
            // Create large-enough heap-allocated storage.
            self.m().begin = self.allocate_dynamic_storage(other_size);
            self.m().end_of_storage = self.begin.add(other_size);
            uninitialized_copy(other.begin, other.end, self.begin);
        } else {
            copy::<_, _, LiftoffVarState>(other.begin, other.end, self.begin);
        }
        self.m().end = self.begin.add(other_size);
        self.p()
    }

    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        if self.p() == other {
            return self.p();
        }
        if other.is_big() {
            self.m().begin = other.begin;
            self.m().end = other.end;
            self.m().end_of_storage = other.end_of_storage;
        } else {
            // DCHECK_GE(capacity(), other.size());  // Sanity check.
            let other_size = other.size();
            // Ranges cannot overlap and we can just emit a trivial memcpy. There is
            // always room for as much as fits inline, and a few words are copied
            // faster than counted.
            mem_copy(self.begin.cast(), other.begin.cast(), other_size.wrapping_mul(size_of::<LiftoffVarState>()));
            self.m().end = self.begin.add(other_size);
        }
        other.reset_to_inline_storage();
        self.p()
    }

    #[inline]
    pub unsafe fn get_allocator(&self) -> ZoneAllocator<LiftoffVarState> { self.allocator }

    #[inline]
    pub unsafe fn reset_to_inline_storage(&self) {
        self.m().begin = self.inline_storage_begin_mut();
        self.m().end = self.begin;
        self.m().end_of_storage = self.begin.add(INLINE_SIZE_16);
    }
}

impl SmallVectorZoneAllocator<tuple_3<Ptr<ValueNode>>, 8> {
    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        if self.p() == other {
            return self.p();
        }
        if other.is_big() {
            self.m().begin = other.begin;
            self.m().end = other.end;
            self.m().end_of_storage = other.end_of_storage;
        } else {
            // DCHECK_GE(capacity(), other.size());  // Sanity check.
            let other_size = other.size();
            let to_move = (other_size as isize).min(rt::ptr_diff(self.end, self.begin));
            move_ptr::<tuple_3<Ptr<ValueNode>>>(other.begin, other.begin.offset(to_move), self.begin);
            if other.begin.offset(to_move) < other.end {
                uninitialized_move(other.begin.offset(to_move), other.end, self.begin.offset(to_move));
            }
            self.m().end = self.begin.add(other_size);
        }
        other.reset_to_inline_storage();
        self.p()
    }

    #[inline]
    pub unsafe fn reset_to_inline_storage(&self) {
        if !self.is_big() {}
        self.m().begin = self.inline_storage_begin_mut();
        self.m().end = self.begin;
        self.m().end_of_storage = self.begin.add(INLINE_SIZE_8);
    }
}

impl SmallVector<ExceptionHandlerTrampolineBuilderMove, 16> {
    #[inline]
    pub unsafe fn rbegin(&self) -> reverse_iterator<Ptr<ExceptionHandlerTrampolineBuilderMove>> {
        make_reverse_iterator(self.end)
    }

    #[inline]
    pub unsafe fn rend(&self) -> reverse_iterator<Ptr<ExceptionHandlerTrampolineBuilderMove>> {
        make_reverse_iterator(self.begin)
    }

    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_value_node(&self, args: Ptr<ValueLocation>, args_2: Ptr<Ptr<ValueNode>>) {
        let storage = self.end.cast::<rt::c_void>();
        self.m().end = self.end.add(1);
        rt::new_at(
            storage.cast::<ExceptionHandlerTrampolineBuilderMove>(),
            ExceptionHandlerTrampolineBuilderMove::new(args, *args_2),
        );
    }
}

impl SmallVectorZoneAllocator<MapRef, 2> {
    #[inline]
    // DCHECK_GT(size(), index);
    pub unsafe fn at(&self, index: usize) -> Ptr<MapRef> { self.begin.add(index) }

    #[inline]
    pub unsafe fn index(&self, index: usize) -> Ptr<MapRef> { self.at(index) }
}

impl SmallVectorObject8 {
    #[inline]
    pub unsafe fn emplace_back_object(&self, args: Ptr<DirectHandle<String>>) {
        if self.end == self.end_of_storage {
            self.grow_and_emplace_back_object(args);
            return;
        }
        self.emplace_back_unchecked_object(args);
    }

    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_object(&self, args: Ptr<DirectHandle<String>>) {
        let storage = self.end.cast::<rt::c_void>();
        self.m().end = self.end.add(1);
        rt::new_at(
            storage.cast::<DirectHandleUnchecked<Object, Handle<Object>>>(),
            DirectHandleUnchecked::from_direct_handle(DirectHandle::<Object, Handle<Object>>::from_direct_handle(
                *args,
            )),
        );
    }

    #[inline(never)]
    pub unsafe fn grow_and_emplace_back_object(&self, args: Ptr<DirectHandle<String>>) {
        self.grow();
        self.emplace_back_unchecked_object(args);
    }
}

impl SmallVector<Ptr<Node>, 2> {
    #[inline]
    pub unsafe fn emplace_back_node(&self, args: Ptr<TNode<Boolean>>) {
        if self.end == self.end_of_storage {
            self.grow_and_emplace_back_node(args);
            return;
        }
        self.emplace_back_unchecked_node(args);
    }

    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_node(&self, args: Ptr<TNode<Boolean>>) {
        let storage = self.end.cast::<rt::c_void>();
        self.m().end = self.end.add(1);
        rt::new_at(storage.cast::<Ptr<Node>>(), args.to_node_ptr());
    }

    #[inline(never)]
    pub unsafe fn grow_and_emplace_back_node(&self, args: Ptr<TNode<Boolean>>) {
        self.grow();
        self.emplace_back_unchecked_node(args);
    }
}

impl SmallVector<DeinterleaveLoadCandidate, 8> {
    #[inline]
    pub unsafe fn emplace_back_load_op(
        &self,
        args: Ptr<Simd128LoadPairDeinterleaveOpKind>,
        args_2: Ptr<LoadOp>,
        args_3: Ptr<LoadOp>,
        args_4: Ptr<Simd128ShuffleOp>,
        args_5: Ptr<Simd128ShuffleOp>,
    ) {
        if self.end == self.end_of_storage {
            self.grow_and_emplace_back_load_op(args, args_2, args_3, args_4, args_5);
            return;
        }
        self.emplace_back_unchecked_load_op(args, args_2, args_3, args_4, args_5);
    }

    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_load_op(
        &self,
        args: Ptr<Simd128LoadPairDeinterleaveOpKind>,
        args_2: Ptr<LoadOp>,
        args_3: Ptr<LoadOp>,
        args_4: Ptr<Simd128ShuffleOp>,
        args_5: Ptr<Simd128ShuffleOp>,
    ) {
        let storage = self.end.cast::<rt::c_void>();
        self.m().end = self.end.add(1);
        rt::new_at(storage.cast::<DeinterleaveLoadCandidate>(), {
            let mut v = rt::room!(DeinterleaveLoadCandidate);
            v.kind = *args;
            v.left = args_2;
            v.right = args_3;
            v.even_shfop = args_4;
            v.odd_shfop = args_5;
            v
        });
    }

    #[inline(never)]
    pub unsafe fn grow_and_emplace_back_load_op(
        &self,
        args: Ptr<Simd128LoadPairDeinterleaveOpKind>,
        args_2: Ptr<LoadOp>,
        args_3: Ptr<LoadOp>,
        args_4: Ptr<Simd128ShuffleOp>,
        args_5: Ptr<Simd128ShuffleOp>,
    ) {
        self.grow();
        self.emplace_back_unchecked_load_op(args, args_2, args_3, args_4, args_5);
    }
}

impl SmallVector<LiftoffStackSlotsSlot, 8> {
    #[inline]
    pub unsafe fn emplace_back_u32(
        &self,
        args: Ptr<LiftoffVarState>,
        args_2: Ptr<u32>,
        args_3: Ptr<RegPairHalf>,
        args_4: Ptr<i32>,
    ) {
        if self.end == self.end_of_storage {
            self.grow_and_emplace_back_u32(args, args_2, args_3, args_4);
            return;
        }
        self.emplace_back_unchecked_u32(args, args_2, args_3, args_4);
    }

    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_u32(
        &self,
        args: Ptr<LiftoffVarState>,
        args_2: Ptr<u32>,
        args_3: Ptr<RegPairHalf>,
        args_4: Ptr<i32>,
    ) {
        let storage = self.end.cast::<rt::c_void>();
        self.m().end = self.end.add(1);
        rt::new_at(
            storage.cast::<LiftoffStackSlotsSlot>(),
            LiftoffStackSlotsSlot::new(*args, *args_2, *args_3, *args_4),
        );
    }

    #[inline(never)]
    pub unsafe fn grow_and_emplace_back_u32(
        &self,
        args: Ptr<LiftoffVarState>,
        args_2: Ptr<u32>,
        args_3: Ptr<RegPairHalf>,
        args_4: Ptr<i32>,
    ) {
        self.grow();
        self.emplace_back_unchecked_u32(args, args_2, args_3, args_4);
    }
}

impl SmallVector<LogOutstandingCodesForIsolateScriptData, 2> {
    #[inline]
    pub unsafe fn push_back_script_data(&self, mut x: LogOutstandingCodesForIsolateScriptData) {
        let _x = rt::guard(x.p());
        if self.end == self.end_of_storage {
            self.grow_and_push_back_script_data(LogOutstandingCodesForIsolateScriptData::new_move(x.p()));
            return;
        }
        self.emplace_back_unchecked_script_data(x.p());
    }

    #[inline(never)]
    pub unsafe fn grow_script_data(&self) { self.grow_with_min_capacity_script_data(0); }

    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_script_data(&self, args: Ptr<LogOutstandingCodesForIsolateScriptData>) {
        let storage = self.end.cast::<rt::c_void>();
        self.m().end = self.end.add(1);
        rt::new_at(
            storage.cast::<LogOutstandingCodesForIsolateScriptData>(),
            LogOutstandingCodesForIsolateScriptData::new_move(args),
        );
    }

    #[inline(never)]
    pub unsafe fn grow_and_push_back_script_data(&self, mut x: LogOutstandingCodesForIsolateScriptData) {
        let _x = rt::guard(x.p());
        self.grow_script_data();
        self.emplace_back_unchecked_script_data(x.p());
    }

    #[inline(never)]
    pub unsafe fn grow_with_min_capacity_script_data(&self, min_capacity: usize) {
        let in_use = rt::ptr_diff(self.end, self.begin) as usize;
        let new_capacity = bit_ceil(min_capacity.max(2usize.wrapping_mul(self.capacity())));
        let new_storage = self.allocate_dynamic_storage(new_capacity);
        if new_storage.is_null() {
            fatal_oom(OOMType::Process, c"base::SmallVector::Grow".p());
        }
        uninitialized_move_2(self.begin, self.end, new_storage);
        self.free_storage();
        self.m().begin = new_storage;
        self.m().end = new_storage.add(in_use);
        self.m().end_of_storage = new_storage.add(new_capacity);
    }
}

impl SmallVector<ContinuationRecord, 16> {
    pub unsafe fn push_back_raw(p0: *mut Self, p1: ContinuationRecord) { (*p0).push_back(p1) }
}

impl SmallVector<TranslatedFrame, 3> {
    #[inline]
    pub unsafe fn push_back_translated_frame(&self, x: Ptr<TranslatedFrame>) {
        if self.end == self.end_of_storage {
            {
                rt::object!(t = TranslatedFrame::construct_move(x));
                self.grow_and_push_back_translated_frame(t);
            }
            return;
        }
        self.emplace_back_unchecked_translated_frame(x);
    }

    #[inline]
    pub unsafe fn reserve_translated_frame(&self, new_capacity: usize) {
        if new_capacity > self.capacity() {
            self.grow_with_min_capacity_translated_frame(new_capacity);
        }
    }

    #[inline(never)]
    pub unsafe fn grow_translated_frame(&self) { self.grow_with_min_capacity_translated_frame(0); }

    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_translated_frame(&self, args: Ptr<TranslatedFrame>) {
        let storage = self.end.cast::<rt::c_void>();
        self.m().end = self.end.add(1);
        storage.cast::<TranslatedFrame>().construct_move(args);
    }

    #[inline(never)]
    pub unsafe fn grow_and_push_back_translated_frame(&self, x: Ptr<TranslatedFrame>) {
        self.grow_translated_frame();
        self.emplace_back_unchecked_translated_frame(x);
    }

    #[inline(never)]
    pub unsafe fn grow_with_min_capacity_translated_frame(&self, min_capacity: usize) {
        let in_use = rt::ptr_diff(self.end, self.begin) as usize;
        let new_capacity = bit_ceil(min_capacity.max(2usize.wrapping_mul(self.capacity())));
        let new_storage = self.allocate_dynamic_storage(new_capacity);
        if new_storage.is_null() {
            fatal_oom(OOMType::Process, c"base::SmallVector::Grow".p());
        }
        memory::uninitialized_move(self.begin, self.end, new_storage);
        self.free_storage();
        self.m().begin = new_storage;
        self.m().end = new_storage.add(in_use);
        self.m().end_of_storage = new_storage.add(new_capacity);
    }
}

impl SmallVector<OpIndex, 16> {
    #[inline]
    pub unsafe fn insert_with_end_op_index(
        &self,
        mut pos: Ptr<OpIndex>,
        begin: Ptr<V<Object>>,
        end: Ptr<V<Object>>,
    ) -> Ptr<OpIndex> {
        // DCHECK_LE(pos, end);
        let offset = rt::ptr_diff(pos, self.begin) as usize;
        let count = distance(begin, end) as usize;
        let old_size = self.size();
        self.resize_2(old_size.wrapping_add(count));
        pos = self.begin.add(offset);
        let old_end = self.begin.add(old_size);
        // DCHECK_LE(old_end, end);
        move_backward(pos, old_end, self.end);
        copy_ptr(begin, end, pos);
        pos
    }
}

impl SmallVectorZoneAllocator<Interval, 1> {
    #[inline]
    pub unsafe fn insert(&self, pos: Ptr<Interval>, values: Ptr<SmallZoneVector<Interval, 1>>) -> Ptr<Interval> {
        self.insert_pos(pos, begin_small_zone_vector(values), end_small_zone_vector(values))
    }
}

impl SmallVectorZoneAllocator<Ptr<ScheduleGraphNode>, 8> {
    #[inline]
    pub unsafe fn erase(&self, pos: Ptr<Ptr<ScheduleGraphNode>>) -> Ptr<Ptr<ScheduleGraphNode>> {
        self.erase_with_erase_end(pos, pos.add(1))
    }
}

impl SmallVectorZoneAllocator<MapRef, 8> {
    #[inline]
    pub unsafe fn reserve(&self, new_capacity: usize) {
        if new_capacity > self.capacity() {
            self.grow_with_min_capacity(new_capacity);
        }
    }
}

impl SmallVector<SwitchOpCase, 16> {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_block_u32(
        &self,
        args: Ptr<u32>,
        args_2: Ptr<Ptr<Block>>,
        args_3: Ptr<BranchHint>,
    ) {
        let storage = self.end.cast::<rt::c_void>();
        self.m().end = self.end.add(1);
        rt::new_at(storage.cast::<SwitchOpCase>(), SwitchOpCase::new(*args as i32, *args_2, *args_3));
    }
}

impl SmallVector<DotCandidate, 2> {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_simd128(
        &self,
        args: Ptr<OpIndex>,
        args_2: Ptr<V<Simd128>>,
        args_3: Ptr<V<Simd128>>,
    ) {
        let storage = self.end.cast::<rt::c_void>();
        self.m().end = self.end.add(1);
        rt::new_at(storage.cast::<DotCandidate>(), {
            let mut v = rt::room!(DotCandidate);
            v.dot = *args;
            v.left = args_2.base;
            v.right = args_3.base;
            v
        });
    }
}

/// Minimal SmallVector implementation. Uses inline storage first, switches to
/// dynamic storage when it overflows.
/// The alignment is necessary for 32-bit MSVC: When passing SmallVector by
/// value, it ends up being 4-byte aligned only (and so does `inline_storage`),
/// unless we specify alignment here.
impl rt::Destroy for SmallVector<DecodedLocalEntry<NoValidationTag>, 8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<DecodedLocalEntry<NoValidationTag>, 8>) {
        <SmallVector<DecodedLocalEntry<NoValidationTag>, 8>>::destroy(&*this)
    }
}

impl rt::Destroy for SmallVector<DecodedLocalEntry<FullValidationTag>, 8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<DecodedLocalEntry<FullValidationTag>, 8>) {
        <SmallVector<DecodedLocalEntry<FullValidationTag>, 8>>::destroy(&*this)
    }
}

impl rt::Destroy for SmallVector<PhiMaps, 4> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<PhiMaps, 4>) { <SmallVector<PhiMaps, 4>>::destroy(&*this) }
}

impl rt::Destroy for SmallVector<LogOutstandingCodesForIsolateScriptData, 2> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<LogOutstandingCodesForIsolateScriptData, 2>) {
        <SmallVector<LogOutstandingCodesForIsolateScriptData, 2>>::destroy_2(&*this)
    }
}

impl rt::Destroy for SmallVector<bool, 8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<bool, 8>) { <SmallVector<bool, 8>>::destroy(&*this) }
}

impl rt::Destroy for SmallVector<i8, 128> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<i8, 128>) { <SmallVector<i8, 128>>::destroy(&*this) }
}

impl rt::Destroy for SmallVector<Ptr<Block>, 128> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<Ptr<Block>, 128>) { <SmallVector<Ptr<Block>, 128>>::destroy(&*this) }
}

impl rt::Destroy for SmallVector<Ptr<Block>, 16> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<Ptr<Block>, 16>) { <SmallVector<Ptr<Block>, 16>>::destroy(&*this) }
}

impl rt::Destroy for SmallVector<Ptr<FrameStateOp>, 32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<Ptr<FrameStateOp>, 32>) {
        <SmallVector<Ptr<FrameStateOp>, 32>>::destroy(&*this)
    }
}

impl rt::Destroy for SmallVector<Ptr<Operation>, 16> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<Ptr<Operation>, 16>) { <SmallVector<Ptr<Operation>, 16>>::destroy(&*this) }
}

impl rt::Destroy for SmallVector<Ptr<BasicBlock>, 16> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<Ptr<BasicBlock>, 16>) {
        <SmallVector<Ptr<BasicBlock>, 16>>::destroy(&*this)
    }
}

impl rt::Destroy for SmallVector<f64, 16> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<f64, 16>) { <SmallVector<f64, 16>>::destroy(&*this) }
}

impl rt::Destroy for SmallVector<f32, 16> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<f32, 16>) { <SmallVector<f32, 16>>::destroy(&*this) }
}

impl rt::Destroy for SmallVector<i32, 16> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<i32, 16>) { <SmallVector<i32, 16>>::destroy(&*this) }
}

impl rt::Destroy for SmallVector<i32, 2> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<i32, 2>) { <SmallVector<i32, 2>>::destroy(&*this) }
}

impl rt::Destroy for SmallVector<i32, 32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<i32, 32>) { <SmallVector<i32, 32>>::destroy(&*this) }
}

impl rt::Destroy for SmallVector<i32, 4> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<i32, 4>) { <SmallVector<i32, 4>>::destroy(&*this) }
}

impl rt::Destroy for SmallVector<i32, 8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<i32, 8>) { <SmallVector<i32, 8>>::destroy(&*this) }
}

impl rt::Destroy for SmallVector<pair<Ptr<PhiOp>, OpIndex>, 16> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<pair<Ptr<PhiOp>, OpIndex>, 16>) {
        <SmallVector<pair<Ptr<PhiOp>, OpIndex>, 16>>::destroy(&*this)
    }
}

impl rt::Destroy for SmallVector<pair<InstanceType, MapRef>, 3> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<pair<InstanceType, MapRef>, 3>) {
        <SmallVector<pair<InstanceType, MapRef>, 3>>::destroy_instance_type(&*this)
    }
}

impl rt::Destroy for SmallVector<u8, 32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<u8, 32>) { <SmallVector<u8, 32>>::destroy(&*this) }
}

impl rt::Destroy for SmallVector<u8, 64> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<u8, 64>) { <SmallVector<u8, 64>>::destroy(&*this) }
}

impl rt::Destroy for SmallVector<u32, 16> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<u32, 16>) { <SmallVector<u32, 16>>::destroy(&*this) }
}

impl rt::Destroy for SmallVector<u32, 8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<u32, 8>) { <SmallVector<u32, 8>>::destroy(&*this) }
}

impl rt::Destroy for SmallVector<usize, 16> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<usize, 16>) { <SmallVector<usize, 16>>::destroy(&*this) }
}

impl rt::Destroy for SmallVector<usize, 32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<usize, 32>) { <SmallVector<usize, 32>>::destroy(&*this) }
}

impl rt::Destroy for SmallVector<usize, 8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<usize, 8>) { <SmallVector<usize, 8>>::destroy(&*this) }
}

impl rt::Destroy for SmallVector<UseCounterFeature, 26> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<UseCounterFeature, 26>) {
        <SmallVector<UseCounterFeature, 26>>::destroy(&*this)
    }
}

impl rt::Destroy for SmallVector<UseCounterFeature, 8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<UseCounterFeature, 8>) {
        <SmallVector<UseCounterFeature, 8>>::destroy(&*this)
    }
}

impl rt::Destroy for SmallVector<AddressRegion, 1> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<AddressRegion, 1>) { <SmallVector<AddressRegion, 1>>::destroy(&*this) }
}

impl rt::Destroy for SmallVector<Vector<u8>, 16> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<Vector<u8>, 16>) { <SmallVector<Vector<u8>, 16>>::destroy(&*this) }
}

impl rt::Destroy for ParallelItemList {
    #[inline(always)]
    unsafe fn destroy(this: *mut ParallelItemList) { ParallelItemList::destroy(&*this) }
}

impl rt::Destroy for SmallVector<Handle_2<Map>, 8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<Handle_2<Map>, 8>) { <SmallVector<Handle_2<Map>, 8>>::destroy(&*this) }
}

impl rt::Destroy for SmallVector<Handle<Object>, 16> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<Handle<Object>, 16>) { <SmallVector<Handle<Object>, 16>>::destroy(&*this) }
}

impl rt::Destroy for SmallVector<Ptr<Label>, 64> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<Ptr<Label>, 64>) { <SmallVector<Ptr<Label>, 64>>::destroy(&*this) }
}

impl rt::Destroy for SmallVector<Ptr<LocalHeap>, 4> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<Ptr<LocalHeap>, 4>) { <SmallVector<Ptr<LocalHeap>, 4>>::destroy(&*this) }
}

impl rt::Destroy for SmallVector<MachineRepresentation, 4> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<MachineRepresentation, 4>) {
        <SmallVector<MachineRepresentation, 4>>::destroy(&*this)
    }
}

impl rt::Destroy for SmallVector<Tagged<Map>, 16> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<Tagged<Map>, 16>) { <SmallVector<Tagged<Map>, 16>>::destroy(&*this) }
}

impl rt::Destroy for SmallVector<Tagged<Map>, 64> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<Tagged<Map>, 64>) { <SmallVector<Tagged<Map>, 64>>::destroy(&*this) }
}

impl rt::Destroy for SmallVector<WasmIntoJSInlinerImplValue, 4> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<WasmIntoJSInlinerImplValue, 4>) {
        <SmallVector<WasmIntoJSInlinerImplValue, 4>>::destroy(&*this)
    }
}

impl rt::Destroy for SmallVector<Edge, 4> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<Edge, 4>) { <SmallVector<Edge, 4>>::destroy(&*this) }
}

impl rt::Destroy for SmallVector<InstructionOperand, 3> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<InstructionOperand, 3>) {
        <SmallVector<InstructionOperand, 3>>::destroy(&*this)
    }
}

impl rt::Destroy for SmallVector<Ptr<ScheduleGraphNode>, 8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<Ptr<ScheduleGraphNode>, 8>) {
        <SmallVector<Ptr<ScheduleGraphNode>, 8>>::destroy(&*this)
    }
}

impl rt::Destroy for SmallVector<MapRef, 1> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<MapRef, 1>) { <SmallVector<MapRef, 1>>::destroy(&*this) }
}

impl rt::Destroy for SmallVector<MapRef, 3> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<MapRef, 3>) { <SmallVector<MapRef, 3>>::destroy(&*this) }
}

impl rt::Destroy for SmallVector<MapRef, 8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<MapRef, 8>) { <SmallVector<MapRef, 8>>::destroy(&*this) }
}

impl rt::Destroy for SmallVector<Ptr<Node>, 1> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<Ptr<Node>, 1>) { <SmallVector<Ptr<Node>, 1>>::destroy(&*this) }
}

impl rt::Destroy for SmallVector<Ptr<Node>, 10> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<Ptr<Node>, 10>) { <SmallVector<Ptr<Node>, 10>>::destroy(&*this) }
}

impl rt::Destroy for SmallVector<Ptr<Node>, 16> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<Ptr<Node>, 16>) { <SmallVector<Ptr<Node>, 16>>::destroy(&*this) }
}

impl rt::Destroy for SmallVector<Ptr<Node>, 19> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<Ptr<Node>, 19>) { <SmallVector<Ptr<Node>, 19>>::destroy(&*this) }
}

impl rt::Destroy for SmallVector<Ptr<Node>, 2> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<Ptr<Node>, 2>) { <SmallVector<Ptr<Node>, 2>>::destroy(&*this) }
}

impl rt::Destroy for SmallVector<Ptr<Node>, 4> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<Ptr<Node>, 4>) { <SmallVector<Ptr<Node>, 4>>::destroy(&*this) }
}

impl rt::Destroy for SmallVector<Ptr<Node>, 8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<Ptr<Node>, 8>) { <SmallVector<Ptr<Node>, 8>>::destroy(&*this) }
}

impl rt::Destroy for SmallVector<Ptr<Block>, 32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<Ptr<Block>, 32>) { <SmallVector<Ptr<Block>, 32>>::destroy(&*this) }
}

impl rt::Destroy for SmallVector<Ptr<Block>, 4> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<Ptr<Block>, 4>) { <SmallVector<Ptr<Block>, 4>>::destroy(&*this) }
}

impl rt::Destroy for SmallVector<Ptr<Block>, 5> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<Ptr<Block>, 5>) { <SmallVector<Ptr<Block>, 5>>::destroy(&*this) }
}

impl rt::Destroy for SmallVector<Ptr<Block>, 8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<Ptr<Block>, 8>) { <SmallVector<Ptr<Block>, 8>>::destroy(&*this) }
}

impl rt::Destroy for SmallVector<MemoryRepresentation, 4> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<MemoryRepresentation, 4>) {
        <SmallVector<MemoryRepresentation, 4>>::destroy(&*this)
    }
}

impl rt::Destroy for SmallVector<MemoryRepresentation, 5> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<MemoryRepresentation, 5>) {
        <SmallVector<MemoryRepresentation, 5>>::destroy(&*this)
    }
}

impl rt::Destroy for SmallVector<OpIndex, 1> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<OpIndex, 1>) { <SmallVector<OpIndex, 1>>::destroy(&*this) }
}

impl rt::Destroy for SmallVector<OpIndex, 16> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<OpIndex, 16>) { <SmallVector<OpIndex, 16>>::destroy(&*this) }
}

impl rt::Destroy for SmallVector<OpIndex, 32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<OpIndex, 32>) { <SmallVector<OpIndex, 32>>::destroy(&*this) }
}

impl rt::Destroy for SmallVector<OpIndex, 4> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<OpIndex, 4>) { <SmallVector<OpIndex, 4>>::destroy(&*this) }
}

impl rt::Destroy for SmallVector<OpIndex, 6> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<OpIndex, 6>) { <SmallVector<OpIndex, 6>>::destroy(&*this) }
}

impl rt::Destroy for SmallVector<OpIndex, 64> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<OpIndex, 64>) { <SmallVector<OpIndex, 64>>::destroy(&*this) }
}

impl rt::Destroy for SmallVector<OpIndex, 8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<OpIndex, 8>) { <SmallVector<OpIndex, 8>>::destroy(&*this) }
}

impl rt::Destroy for SmallVector<RegisterRepresentation, 2> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<RegisterRepresentation, 2>) {
        <SmallVector<RegisterRepresentation, 2>>::destroy(&*this)
    }
}

impl rt::Destroy for SmallVector<SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>, 4> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>, 4>) {
        <SmallVector<SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>, 4>>::destroy(&*this)
    }
}

impl rt::Destroy for SmallVector<SnapshotTableSnapshot<ValueType>, 8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<SnapshotTableSnapshot<ValueType>, 8>) {
        <SmallVector<SnapshotTableSnapshot<ValueType>, 8>>::destroy(&*this)
    }
}

impl rt::Destroy for SmallVector<SwitchOpCase, 16> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<SwitchOpCase, 16>) { <SmallVector<SwitchOpCase, 16>>::destroy(&*this) }
}

impl rt::Destroy for SmallVector<Type, 4> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<Type, 4>) { <SmallVector<Type, 4>>::destroy(&*this) }
}

impl rt::Destroy for SmallVector<V<Object>, 16> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<V<Object>, 16>) { <SmallVector<V<Object>, 16>>::destroy(&*this) }
}

impl rt::Destroy for SmallVector<V<Any>, 8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<V<Any>, 8>) { <SmallVector<V<Any>, 8>>::destroy(&*this) }
}

impl rt::Destroy for SmallVector<ExceptionHandlerTrampolineBuilderMove, 16> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<ExceptionHandlerTrampolineBuilderMove, 16>) {
        <SmallVector<ExceptionHandlerTrampolineBuilderMove, 16>>::destroy(&*this)
    }
}

impl rt::Destroy for SmallVector<Ptr<BasicBlock>, 2> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<Ptr<BasicBlock>, 2>) { <SmallVector<Ptr<BasicBlock>, 2>>::destroy(&*this) }
}

impl rt::Destroy for SmallVector<Ptr<ControlNode>, 16> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<Ptr<ControlNode>, 16>) {
        <SmallVector<Ptr<ControlNode>, 16>>::destroy(&*this)
    }
}

impl rt::Destroy for SmallVectorLeafNode_3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVectorLeafNode_3) { SmallVectorLeafNode_3::destroy(&*this) }
}

impl rt::Destroy for SmallVectorTreeNodeBase_3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVectorTreeNodeBase_3) { SmallVectorTreeNodeBase_3::destroy(&*this) }
}

impl rt::Destroy for SmallVectorLeafNode_4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVectorLeafNode_4) { SmallVectorLeafNode_4::destroy(&*this) }
}

impl rt::Destroy for SmallVectorTreeNodeBase_4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVectorTreeNodeBase_4) { SmallVectorTreeNodeBase_4::destroy(&*this) }
}

impl rt::Destroy for SmallVector<Ptr<LeafNode<u32, AvailableExpression>>, 64> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<Ptr<LeafNode<u32, AvailableExpression>>, 64>) {
        <SmallVector<Ptr<LeafNode<u32, AvailableExpression>>, 64>>::destroy(&*this)
    }
}

impl rt::Destroy for SmallVector<Ptr<TreeNodeBase<u32, AvailableExpression>>, 64> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<Ptr<TreeNodeBase<u32, AvailableExpression>>, 64>) {
        <SmallVector<Ptr<TreeNodeBase<u32, AvailableExpression>>, 64>>::destroy(&*this)
    }
}

impl rt::Destroy for SmallVector<Ptr<LeafNodePropertyKey>, 64> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<Ptr<LeafNodePropertyKey>, 64>) {
        <SmallVector<Ptr<LeafNodePropertyKey>, 64>>::destroy(&*this)
    }
}

impl rt::Destroy for SmallVector<Ptr<TreeNodeBasePropertyKey>, 64> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<Ptr<TreeNodeBasePropertyKey>, 64>) {
        <SmallVector<Ptr<TreeNodeBasePropertyKey>, 64>>::destroy(&*this)
    }
}

impl rt::Destroy for SmallVector<Ptr<LeafNode<Ptr<ValueNode>, NodeInfo>>, 64> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<Ptr<LeafNode<Ptr<ValueNode>, NodeInfo>>, 64>) {
        <SmallVector<Ptr<LeafNode<Ptr<ValueNode>, NodeInfo>>, 64>>::destroy(&*this)
    }
}

impl rt::Destroy for SmallVector<Ptr<TreeNodeBase<Ptr<ValueNode>, NodeInfo>>, 64> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<Ptr<TreeNodeBase<Ptr<ValueNode>, NodeInfo>>, 64>) {
        <SmallVector<Ptr<TreeNodeBase<Ptr<ValueNode>, NodeInfo>>, 64>>::destroy(&*this)
    }
}

impl rt::Destroy for SmallVector<Ptr<LeafNode<Ptr<ValueNode>, Ptr<ValueNode>>>, 64> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<Ptr<LeafNode<Ptr<ValueNode>, Ptr<ValueNode>>>, 64>) {
        <SmallVector<Ptr<LeafNode<Ptr<ValueNode>, Ptr<ValueNode>>>, 64>>::destroy(&*this)
    }
}

impl rt::Destroy for SmallVector<Ptr<TreeNodeBase<Ptr<ValueNode>, Ptr<ValueNode>>>, 64> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<Ptr<TreeNodeBase<Ptr<ValueNode>, Ptr<ValueNode>>>, 64>) {
        <SmallVector<Ptr<TreeNodeBase<Ptr<ValueNode>, Ptr<ValueNode>>>, 64>>::destroy(&*this)
    }
}

impl rt::Destroy for SmallVector<UntaggingKind, 8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<UntaggingKind, 8>) { <SmallVector<UntaggingKind, 8>>::destroy(&*this) }
}

impl rt::Destroy for SmallVector<Ptr<ValueNode>, 16> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<Ptr<ValueNode>, 16>) { <SmallVector<Ptr<ValueNode>, 16>>::destroy(&*this) }
}

impl rt::Destroy for SmallVector<Ptr<ValueNode>, 8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<Ptr<ValueNode>, 8>) { <SmallVector<Ptr<ValueNode>, 8>>::destroy(&*this) }
}

impl rt::Destroy for SmallVector<Ptr<VirtualObject>, 8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<Ptr<VirtualObject>, 8>) {
        <SmallVector<Ptr<VirtualObject>, 8>>::destroy(&*this)
    }
}

impl rt::Destroy for SmallVector<Value, 8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<Value, 8>) { <SmallVector<Value, 8>>::destroy(&*this) }
}

impl rt::Destroy for CallTargetVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallTargetVector) { CallTargetVector::destroy(&*this) }
}

impl rt::Destroy for SmallVector<ConstantExpressionInterfaceValue, 8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<ConstantExpressionInterfaceValue, 8>) {
        <SmallVector<ConstantExpressionInterfaceValue, 8>>::destroy(&*this)
    }
}

impl rt::Destroy for SmallVector<ValueType, 32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<ValueType, 32>) { <SmallVector<ValueType, 32>>::destroy(&*this) }
}

impl rt::Destroy for SmallVector<ValueType, 8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<ValueType, 8>) { <SmallVector<ValueType, 8>>::destroy(&*this) }
}
