// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/small-vector.h

use crate::include::v8_isolate::UseCounterFeature;
use crate::lib::algorithm::{copy, copy_ptr, move__2, move_backward};
use crate::lib::bit::bit_ceil;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{
    begin_small_zone_vector, distance, end_small_zone_vector, make_reverse_iterator, reverse_iterator,
};
use crate::lib::memory::{allocator, destroy_n, uninitialized_copy, uninitialized_fill, uninitialized_move};
use crate::lib::utility::pair;
use crate::src::base::address_region::AddressRegion;
use crate::src::base::logging::{OOMType, fatal_oom};
use crate::src::base::memcopy::mem_copy;
use crate::src::base::small_vector::{
    CallTargetVector, ParallelItemList, SmallVector, SmallVectorLeafNode_3, SmallVectorTreeNodeBase_3,
    SmallVectorZoneAllocator,
};
use crate::src::base::vector::ConstVector;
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
use crate::src::copies::lib::{algorithm, memory};
use crate::src::copies::lib::algorithm::move_frame_summary;
use crate::src::copies::lib::tuple::TupleValueNode;
use crate::src::deoptimizer::translated_state::TranslatedFrame;
use crate::src::execution::frames::FrameSummary;
use crate::src::handles::handles::{DirectHandle, DirectHandleUnchecked, Handle};
use crate::src::heap::local_heap::LocalHeap;
use crate::src::json::json_parser::{JsonProperty, JsonString};
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_code_generator::ExceptionHandlerTrampolineBuilderMove;
use crate::src::maglev::maglev_ir::{ControlNode, ValueNode};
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
use crate::src::wasm::baseline::liftoff_register::{LiftoffRegister, RegPairHalf};
use crate::src::wasm::baseline::liftoff_varstate::LiftoffVarState;
use crate::src::wasm::constant_expression_interface::ConstantExpressionInterfaceValue;
use crate::src::wasm::decoder::{FullValidationTag, NoValidationTag};
use crate::src::wasm::function_body_decoder_impl::DecodedLocalEntry;
use crate::src::wasm::turboshaft_graph_interface::Value;
use crate::src::wasm::value_type::ValueType;
use crate::src::wasm::wasm_engine::LogOutstandingCodesForIsolateScriptData;
use crate::src::zone::zone_allocator::{ZoneAllocator, ZoneBoolAllocator};
use crate::src::zone::zone_containers::SmallZoneVector;

pub const INLINE_SIZE_8: usize = 8;

pub const INLINE_SIZE_16: usize = 16;

pub const INLINE_SIZE_2: usize = 2;

pub const INLINE_SIZE_32: usize = 32;

pub const INLINE_SIZE_128: usize = 128;

pub const INLINE_SIZE_4: usize = 4;

pub const INLINE_SIZE_64: usize = 64;

pub const INLINE_SIZE_1: usize = 1;

pub const INLINE_SIZE_10: usize = 10;

pub const INLINE_SIZE_3: usize = 3;

impl SmallVector<UseCounterFeature, 26> {
    pub const INLINE_SIZE: usize = 26;
}

pub const INLINE_SIZE_5: usize = 5;

impl SmallVector<*mut Node, 19> {
    pub const INLINE_SIZE: usize = 19;
}

impl SmallVector<OpIndex, 6> {
    pub const INLINE_SIZE: usize = 6;
}

impl SmallVector<MachineRepresentation, 4> {
    #[inline]
    pub unsafe fn construct_copy_machine_representation(this: *mut Self, other: *const Self) {
        (*this).begin = Self::inline_storage_begin_mut(this);
        (*this).end = (*this).begin;
        (*this).end_of_storage = (*this).begin.add(INLINE_SIZE_4);
        Self::assign_small_vector(this, other);
    }
}

impl SmallVectorZoneAllocator<ShuffleWindow, 8> {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        (*this).allocator = (*other).allocator;
        (*this).begin = Self::inline_storage_begin_mut(this);
        (*this).end = (*this).begin;
        (*this).end_of_storage = (*this).begin.add(INLINE_SIZE_8);
        Self::assign(this, other);
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, other: *const Self) -> *mut Self {
        if this as *const Self == other {
            return this;
        }
        let other_size = Self::size(other);
        if Self::capacity(this) < other_size {
            // Create large-enough heap-allocated storage.
            (*this).begin = Self::allocate_dynamic_storage(this, other_size);
            (*this).end_of_storage = (*this).begin.add(other_size);
            uninitialized_copy::<*mut ShuffleWindow, ShuffleWindow>((*other).begin, (*other).end, (*this).begin);
        } else {
            copy_ptr::<ShuffleWindow, 10>((*other).begin, (*other).end, (*this).begin);
        }
        (*this).end = (*this).begin.add(other_size);
        this
    }
}

impl SmallVector<FrameSummary, 3> {
    #[inline]
    pub unsafe fn construct_move_frame_summary(this: *mut Self, other: *mut Self) {
        (*this).begin = Self::inline_storage_begin_mut(this);
        (*this).end = (*this).begin;
        (*this).end_of_storage = (*this).begin.add(INLINE_SIZE_3);
        Self::assign_move_frame_summary(this, other);
    }

    #[inline]
    pub unsafe fn assign_move_frame_summary(this: *mut Self, other: *mut Self) -> *mut Self {
        if this == other {
            return this;
        }
        if Self::is_big(other) {
            Self::free_storage_2(this);
            (*this).begin = (*other).begin;
            (*this).end = (*other).end;
            (*this).end_of_storage = (*other).end_of_storage;
        } else {
            let other_size = Self::size(other);
            let to_move = (other_size as isize).min(rt::ptr_diff((*this).end, (*this).begin));
            move_frame_summary((*other).begin, (*other).begin.offset(to_move), (*this).begin);
            if (*other).begin.offset(to_move) < (*other).end {
                uninitialized_move::<*mut FrameSummary, FrameSummary>(
                    (*other).begin.offset(to_move),
                    (*other).end,
                    (*this).begin.offset(to_move),
                );
            } else {
                destroy_n::<FrameSummary>(
                    (*this).begin.offset(to_move),
                    Self::size(this).wrapping_sub(to_move as usize),
                );
            }
            (*this).end = (*this).begin.add(other_size);
        }
        Self::reset_to_inline_storage_2::<{ INLINE_SIZE_3 }>(other);
        this
    }

    #[inline]
    pub unsafe fn push_back_frame_summary(this: *mut Self, x: *mut FrameSummary) {
        if (*this).end == (*this).end_of_storage {
            Self::grow_and_push_back_frame_summary(this, &mut rt::scoped(*x).0);
            return;
        }
        Self::emplace_back_unchecked(this, x);
    }

    /// Grows the backing store by a factor of two. Returns the new end of the used
    /// storage (this reduces binary size).
    #[inline(never)]
    pub unsafe fn grow_frame_summary(this: *mut Self) { Self::grow_with_min_capacity_frame_summary(this, 0); }

    #[inline(never)]
    pub unsafe fn grow_and_push_back_frame_summary(this: *mut Self, x: *mut FrameSummary) {
        Self::grow_frame_summary(this);
        Self::emplace_back_unchecked(this, x);
    }

    /// Grows the backing store by a factor of two, and at least to {min_capacity}.
    #[inline(never)]
    pub unsafe fn grow_with_min_capacity_frame_summary(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end, (*this).begin) as usize;
        let new_capacity = bit_ceil::<usize>(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::allocate_dynamic_storage(this, new_capacity);
        if new_storage.is_null() {
            fatal_oom(OOMType::Process, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move::<*mut FrameSummary, FrameSummary>((*this).begin, (*this).end, new_storage);
        Self::free_storage_2(this);
        (*this).begin = new_storage;
        (*this).end = new_storage.add(in_use);
        (*this).end_of_storage = new_storage.add(new_capacity);
    }
}

impl SmallVector<pair<InstanceType, MapRef>, 3> {
    #[inline(always)]
    pub unsafe fn construct_with_init_instance_type(
        this: *mut Self,
        init: initializer_list<pair<InstanceType, MapRef>>,
        allocator: allocator<pair<InstanceType, MapRef>>,
    ) {
        (*this).begin = Self::inline_storage_begin_mut(this);
        (*this).end = (*this).begin;
        (*this).end_of_storage = (*this).begin.add(INLINE_SIZE_3);
        if init.size() > Self::capacity(this) {
            Self::grow_with_min_capacity_instance_type(this, init.size());
        }
        uninitialized_move::<*const pair<InstanceType, MapRef>, pair<InstanceType, MapRef>>(
            init.begin(),
            init.end(),
            (*this).begin,
        );
        (*this).end = (*this).begin.add(init.size());
    }

    #[inline]
    pub unsafe fn destroy_instance_type(this: *mut Self) { Self::free_storage_instance_type(this); }

    #[inline]
    pub unsafe fn assign_move_instance_type(this: *mut Self, other: *mut Self) -> *mut Self {
        if this == other {
            return this;
        }
        if Self::is_big(other) {
            Self::free_storage_instance_type(this);
            (*this).begin = (*other).begin;
            (*this).end = (*other).end;
            (*this).end_of_storage = (*other).end_of_storage;
        } else {
            let other_size = Self::size(other);
            let to_move = (other_size as isize).min(rt::ptr_diff((*this).end, (*this).begin));
            move__2::<pair<InstanceType, MapRef>>((*other).begin, (*other).begin.offset(to_move), (*this).begin);
            if (*other).begin.offset(to_move) < (*other).end {
                uninitialized_move::<*mut pair<InstanceType, MapRef>, pair<InstanceType, MapRef>>(
                    (*other).begin.offset(to_move),
                    (*other).end,
                    (*this).begin.offset(to_move),
                );
            }
            (*this).end = (*this).begin.add(other_size);
        }
        Self::reset_to_inline_storage_instance_type(other);
        this
    }

    #[inline(never)]
    pub unsafe fn grow_with_min_capacity_instance_type(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end, (*this).begin) as usize;
        let new_capacity = bit_ceil::<usize>(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::allocate_dynamic_storage(this, new_capacity);
        if new_storage.is_null() {
            fatal_oom(OOMType::Process, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move::<*mut pair<InstanceType, MapRef>, pair<InstanceType, MapRef>>(
            (*this).begin,
            (*this).end,
            new_storage,
        );
        Self::free_storage_instance_type(this);
        (*this).begin = new_storage;
        (*this).end = new_storage.add(in_use);
        (*this).end_of_storage = new_storage.add(new_capacity);
    }

    /// Mostly there is nothing to do, so the test isn't worth a call.
    #[inline(always)]
    pub unsafe fn free_storage_instance_type(this: *mut Self) {
        if Self::is_big(this) || !Self::empty(this) {
            Self::free_storage_slow(this);
        }
    }

    /// Clear and go back to inline storage. Dynamic storage is *not* freed. For
    /// internal use only.
    #[inline]
    pub unsafe fn reset_to_inline_storage_instance_type(this: *mut Self) {
        if !Self::is_big(this) {}
        (*this).begin = Self::inline_storage_begin_mut(this);
        (*this).end = (*this).begin;
        (*this).end_of_storage = (*this).begin.add(INLINE_SIZE_3);
    }
}

impl SmallVectorZoneAllocator<LiftoffVarState, 16> {
    #[inline]
    pub unsafe fn assign(this: *mut Self, other: *const Self) -> *mut Self {
        if this as *const Self == other {
            return this;
        }
        let other_size = Self::size(other);
        if Self::capacity(this) < other_size {
            // Create large-enough heap-allocated storage.
            (*this).begin = Self::allocate_dynamic_storage(this, other_size);
            (*this).end_of_storage = (*this).begin.add(other_size);
            uninitialized_copy::<*mut LiftoffVarState, LiftoffVarState>((*other).begin, (*other).end, (*this).begin);
        } else {
            copy::<*mut LiftoffVarState, *mut LiftoffVarState, *mut LiftoffVarState>(
                (*other).begin,
                (*other).end,
                (*this).begin,
            );
        }
        (*this).end = (*this).begin.add(other_size);
        this
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        if this == other {
            return this;
        }
        if Self::is_big(other) {
            (*this).begin = (*other).begin;
            (*this).end = (*other).end;
            (*this).end_of_storage = (*other).end_of_storage;
        } else {
            let other_size = Self::size(other);
            // Ranges cannot overlap and we can just emit a trivial memcpy. There is
            // always room for as much as fits inline, and a few words are copied
            // faster than counted.
            mem_copy(
                (*this).begin as *mut rt::c_void,
                (*other).begin as *const rt::c_void,
                other_size.wrapping_mul(size_of::<LiftoffVarState>()),
            );
            (*this).end = (*this).begin.add(other_size);
        }
        Self::reset_to_inline_storage(other);
        this
    }

    #[inline]
    pub unsafe fn get_allocator(this: *const Self) -> ZoneAllocator<LiftoffVarState> { (*this).allocator }

    #[inline]
    pub unsafe fn reset_to_inline_storage(this: *mut Self) {
        (*this).begin = Self::inline_storage_begin_mut(this);
        (*this).end = (*this).begin;
        (*this).end_of_storage = (*this).begin.add(INLINE_SIZE_16);
    }
}

impl SmallVectorZoneAllocator<TupleValueNode, 8> {
    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        if this == other {
            return this;
        }
        if Self::is_big(other) {
            (*this).begin = (*other).begin;
            (*this).end = (*other).end;
            (*this).end_of_storage = (*other).end_of_storage;
        } else {
            let other_size = Self::size(other);
            let to_move = (other_size as isize).min(rt::ptr_diff((*this).end, (*this).begin));
            move__2::<TupleValueNode>((*other).begin, (*other).begin.offset(to_move), (*this).begin);
            if (*other).begin.offset(to_move) < (*other).end {
                uninitialized_move::<*mut TupleValueNode, TupleValueNode>(
                    (*other).begin.offset(to_move),
                    (*other).end,
                    (*this).begin.offset(to_move),
                );
            }
            (*this).end = (*this).begin.add(other_size);
        }
        Self::reset_to_inline_storage(other);
        this
    }

    #[inline]
    pub unsafe fn reset_to_inline_storage(this: *mut Self) {
        if !Self::is_big(this) {}
        (*this).begin = Self::inline_storage_begin_mut(this);
        (*this).end = (*this).begin;
        (*this).end_of_storage = (*this).begin.add(INLINE_SIZE_8);
    }
}

impl SmallVector<ExceptionHandlerTrampolineBuilderMove, 16> {
    #[inline]
    pub unsafe fn rbegin(this: *const Self) -> reverse_iterator<*mut ExceptionHandlerTrampolineBuilderMove> {
        make_reverse_iterator::<*mut ExceptionHandlerTrampolineBuilderMove>((*this).end)
    }

    #[inline]
    pub unsafe fn rend(this: *const Self) -> reverse_iterator<*mut ExceptionHandlerTrampolineBuilderMove> {
        make_reverse_iterator::<*mut ExceptionHandlerTrampolineBuilderMove>((*this).begin)
    }

    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_value_node(
        this: *mut Self,
        args: *const ValueLocation,
        args_2: *mut *mut ValueNode,
    ) {
        let storage = (*this).end as *mut rt::c_void;
        (*this).end = (*this).end.add(1);
        rt::new_at(
            storage as *mut ExceptionHandlerTrampolineBuilderMove,
            ExceptionHandlerTrampolineBuilderMove::new(args, *args_2),
        );
    }
}

impl SmallVector<i32, 64> {
    #[inline]
    pub unsafe fn back(this: *const Self) -> *const i32 { (*this).end.offset(-1) }
}

impl SmallVectorZoneAllocator<MapRef, 2> {
    #[inline]
    pub unsafe fn at(this: *const Self, index: usize) -> *const MapRef { (*this).begin.add(index) }

    #[inline]
    pub unsafe fn index(this: *const Self, index: usize) -> *const MapRef { Self::at(this, index) }
}

impl SmallVector<DirectHandleUnchecked<Object>, 8> {
    #[inline]
    pub unsafe fn emplace_back_object(this: *mut Self, args: *mut DirectHandle<String>) {
        if (*this).end == (*this).end_of_storage {
            Self::grow_and_emplace_back_object(this, args);
            return;
        }
        Self::emplace_back_unchecked_object_direct_handle_unchecked(this, args);
    }

    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_object_direct_handle_unchecked(
        this: *mut Self,
        args: *mut DirectHandle<String>,
    ) {
        let storage = (*this).end as *mut rt::c_void;
        (*this).end = (*this).end.add(1);
        rt::new_at(
            storage as *mut DirectHandleUnchecked<Object>,
            DirectHandleUnchecked::<Object>::from_direct_handle(DirectHandle::<Object>::from_direct_handle(*args)),
        );
    }

    #[inline(never)]
    pub unsafe fn grow_and_emplace_back_object(this: *mut Self, args: *mut DirectHandle<String>) {
        Self::grow(this);
        Self::emplace_back_unchecked_object_direct_handle_unchecked(this, args);
    }
}

impl SmallVector<*mut Node, 2> {
    #[inline]
    pub unsafe fn emplace_back_node(this: *mut Self, args: *mut TNode<Boolean>) {
        if (*this).end == (*this).end_of_storage {
            Self::grow_and_emplace_back_node(this, args);
            return;
        }
        Self::emplace_back_unchecked_node(this, args);
    }

    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_node(this: *mut Self, args: *mut TNode<Boolean>) {
        let storage = (*this).end as *mut rt::c_void;
        (*this).end = (*this).end.add(1);
        rt::new_at(storage as *mut *mut Node, (*args).to_node_ptr());
    }

    #[inline(never)]
    pub unsafe fn grow_and_emplace_back_node(this: *mut Self, args: *mut TNode<Boolean>) {
        Self::grow(this);
        Self::emplace_back_unchecked_node(this, args);
    }
}

impl SmallVector<DeinterleaveLoadCandidate, 8> {
    #[inline]
    pub unsafe fn emplace_back_load_op(
        this: *mut Self,
        args: *mut Simd128LoadPairDeinterleaveOpKind,
        args_2: *const LoadOp,
        args_3: *const LoadOp,
        args_4: *const Simd128ShuffleOp,
        args_5: *const Simd128ShuffleOp,
    ) {
        if (*this).end == (*this).end_of_storage {
            Self::grow_and_emplace_back_load_op(this, args, args_2, args_3, args_4, args_5);
            return;
        }
        Self::emplace_back_unchecked_load_op(this, args, args_2, args_3, args_4, args_5);
    }

    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_load_op(
        this: *mut Self,
        args: *mut Simd128LoadPairDeinterleaveOpKind,
        args_2: *const LoadOp,
        args_3: *const LoadOp,
        args_4: *const Simd128ShuffleOp,
        args_5: *const Simd128ShuffleOp,
    ) {
        let storage = (*this).end as *mut rt::c_void;
        (*this).end = (*this).end.add(1);
        rt::new_at(storage as *mut DeinterleaveLoadCandidate, {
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
        this: *mut Self,
        args: *mut Simd128LoadPairDeinterleaveOpKind,
        args_2: *const LoadOp,
        args_3: *const LoadOp,
        args_4: *const Simd128ShuffleOp,
        args_5: *const Simd128ShuffleOp,
    ) {
        Self::grow(this);
        Self::emplace_back_unchecked_load_op(this, args, args_2, args_3, args_4, args_5);
    }
}

impl SmallVector<LiftoffRegister, 8> {
    #[inline]
    pub unsafe fn emplace_back_liftoff_register(this: *mut Self, args: *mut LiftoffRegister) {
        if (*this).end == (*this).end_of_storage {
            Self::grow_and_emplace_back_liftoff_register(this, args);
            return;
        }
        Self::emplace_back_unchecked(this, args);
    }

    #[inline(never)]
    pub unsafe fn grow_and_emplace_back_liftoff_register(this: *mut Self, args: *mut LiftoffRegister) {
        Self::grow_3(this);
        Self::emplace_back_unchecked(this, args);
    }
}

impl SmallVector<LiftoffStackSlotsSlot, 8> {
    #[inline]
    pub unsafe fn emplace_back_u32(
        this: *mut Self,
        args: *const LiftoffVarState,
        args_2: *mut u32,
        args_3: *mut RegPairHalf,
        args_4: *mut i32,
    ) {
        if (*this).end == (*this).end_of_storage {
            Self::grow_and_emplace_back_u32(this, args, args_2, args_3, args_4);
            return;
        }
        Self::emplace_back_unchecked_u32(this, args, args_2, args_3, args_4);
    }

    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_u32(
        this: *mut Self,
        args: *const LiftoffVarState,
        args_2: *mut u32,
        args_3: *mut RegPairHalf,
        args_4: *mut i32,
    ) {
        let storage = (*this).end as *mut rt::c_void;
        (*this).end = (*this).end.add(1);
        rt::new_at(storage as *mut LiftoffStackSlotsSlot, LiftoffStackSlotsSlot::new(*args, *args_2, *args_3, *args_4));
    }

    #[inline(never)]
    pub unsafe fn grow_and_emplace_back_u32(
        this: *mut Self,
        args: *const LiftoffVarState,
        args_2: *mut u32,
        args_3: *mut RegPairHalf,
        args_4: *mut i32,
    ) {
        Self::grow(this);
        Self::emplace_back_unchecked_u32(this, args, args_2, args_3, args_4);
    }
}

impl SmallVector<LogOutstandingCodesForIsolateScriptData, 2> {
    #[inline]
    pub unsafe fn push_back_script_data(this: *mut Self, mut x: LogOutstandingCodesForIsolateScriptData) {
        let _x = rt::guard(&raw mut x);
        if (*this).end == (*this).end_of_storage {
            Self::grow_and_push_back_script_data(this, LogOutstandingCodesForIsolateScriptData::new_move(&raw mut x));
            return;
        }
        Self::emplace_back_unchecked_move(this, &raw mut x);
    }

    #[inline(never)]
    pub unsafe fn grow_and_push_back_script_data(this: *mut Self, mut x: LogOutstandingCodesForIsolateScriptData) {
        let _x = rt::guard(&raw mut x);
        Self::grow_2(this);
        Self::emplace_back_unchecked_move(this, &raw mut x);
    }
}

impl SmallVector<TranslatedFrame, 3> {
    #[inline]
    pub unsafe fn push_back_translated_frame(this: *mut Self, x: *mut TranslatedFrame) {
        if (*this).end == (*this).end_of_storage {
            {
                rt::temp!(t, TranslatedFrame);
                TranslatedFrame::construct_move(t.p(), x);
                Self::grow_and_push_back_translated_frame(this, t.live());
            }
            return;
        }
        Self::emplace_back_unchecked_translated_frame(this, x);
    }

    #[inline]
    pub unsafe fn reserve_translated_frame(this: *mut Self, new_capacity: usize) {
        if new_capacity > Self::capacity(this) {
            Self::grow_with_min_capacity_translated_frame(this, new_capacity);
        }
    }

    #[inline(never)]
    pub unsafe fn grow_translated_frame(this: *mut Self) { Self::grow_with_min_capacity_translated_frame(this, 0); }

    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_translated_frame(this: *mut Self, args: *mut TranslatedFrame) {
        let storage = (*this).end as *mut rt::c_void;
        (*this).end = (*this).end.add(1);
        TranslatedFrame::construct_move(storage as *mut TranslatedFrame, args);
    }

    #[inline(never)]
    pub unsafe fn grow_and_push_back_translated_frame(this: *mut Self, x: *mut TranslatedFrame) {
        Self::grow_translated_frame(this);
        Self::emplace_back_unchecked_translated_frame(this, x);
    }

    #[inline(never)]
    pub unsafe fn grow_with_min_capacity_translated_frame(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end, (*this).begin) as usize;
        let new_capacity = bit_ceil::<usize>(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::allocate_dynamic_storage(this, new_capacity);
        if new_storage.is_null() {
            fatal_oom(OOMType::Process, c"base::SmallVector::Grow".as_ptr());
        }
        memory::uninitialized_move((*this).begin, (*this).end, new_storage);
        Self::free_storage_2(this);
        (*this).begin = new_storage;
        (*this).end = new_storage.add(in_use);
        (*this).end_of_storage = new_storage.add(new_capacity);
    }
}

impl SmallVector<OpIndex, 16> {
    #[inline]
    pub unsafe fn insert_with_end_object(
        this: *mut Self,
        mut pos: *mut OpIndex,
        begin: *mut V<Object>,
        end: *mut V<Object>,
    ) -> *mut OpIndex {
        let offset = rt::ptr_diff(pos, (*this).begin) as usize;
        let count = distance::<*mut V<Object>>(begin, end) as usize;
        let old_size = Self::size(this);
        Self::resize_2(this, old_size.wrapping_add(count));
        pos = (*this).begin.add(offset);
        let old_end = (*this).begin.add(old_size);
        move_backward::<*mut OpIndex>(pos, old_end, (*this).end);
        algorithm::copy(begin, end, pos);
        pos
    }
}

impl SmallVector<ValueType, 32> {
    #[inline]
    pub unsafe fn insert_initializer_list(
        this: *mut Self,
        pos: *mut ValueType,
        values: initializer_list<ValueType>,
    ) -> *mut ValueType {
        Self::insert_with_end::<*const ValueType, *const ValueType>(this, pos, values.begin(), values.end())
    }
}

impl SmallVectorZoneAllocator<Interval, 1> {
    #[inline]
    pub unsafe fn insert(
        this: *mut Self,
        pos: *mut Interval,
        values: *const SmallZoneVector<Interval, 1>,
    ) -> *mut Interval {
        Self::insert_pos::<*const Interval>(
            this,
            pos,
            begin_small_zone_vector::<Interval, 1>(values),
            end_small_zone_vector::<Interval, 1>(values),
        )
    }
}

impl SmallVectorZoneAllocator<*mut ScheduleGraphNode, 8> {
    #[inline]
    pub unsafe fn erase(this: *mut Self, pos: *mut *mut ScheduleGraphNode) -> *mut *mut ScheduleGraphNode {
        Self::erase_with_erase_end(this, pos, pos.add(1))
    }

    /// Resizes the SmallVector to the provided `new_size`. If `new_size` is larger
    /// than the current size, the new elements will be default-initialized.
    #[inline]
    pub unsafe fn resize_schedule_graph_node(this: *mut Self, new_size: usize) {
        if new_size > Self::capacity(this) {
            Self::grow_with_min_capacity(this, new_size);
        }
        let new_end = (*this).begin.add(new_size);
        (*this).end = new_end;
    }
}

impl SmallVector<i8, 128> {
    /// Resizes the SmallVector to the provided `new_size`. If `new_size` is larger
    /// than the current size, the new elements will not be default-initialized,
    /// (meaning the objects will only be allocated, not constructed.)
    /// This is only valid if `T` is an implicit lifetime type.
    #[inline]
    pub unsafe fn resize_no_init(this: *mut Self, new_size: usize) {
        if new_size > Self::capacity(this) {
            Self::grow_with_min_capacity_usize_2(this, new_size);
        }
        (*this).end = (*this).begin.add(new_size);
    }
}

impl SmallVector<*mut Label, 64> {
    #[inline]
    pub unsafe fn resize_no_init(this: *mut Self, new_size: usize) {
        if new_size > Self::capacity(this) {
            Self::grow_with_min_capacity(this, new_size);
        }
        (*this).end = (*this).begin.add(new_size);
    }
}

impl SmallVectorZoneAllocator<bool, 32> {
    #[inline]
    pub unsafe fn resize_bool(this: *mut Self, new_size: usize) {
        if new_size > Self::capacity(this) {
            Self::grow_with_min_capacity_bool(this, new_size);
        }
        let new_end = (*this).begin.add(new_size);
        (*this).end = new_end;
    }

    #[inline(never)]
    pub unsafe fn grow_with_min_capacity_bool(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end, (*this).begin) as usize;
        let new_capacity = bit_ceil::<usize>(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::allocate_dynamic_storage_bool(this, new_capacity);
        if new_storage.is_null() {
            fatal_oom(OOMType::Process, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move::<*mut bool, bool>((*this).begin, (*this).end, new_storage);
        (*this).begin = new_storage;
        (*this).end = new_storage.add(in_use);
        (*this).end_of_storage = new_storage.add(new_capacity);
    }

    #[inline]
    pub unsafe fn allocate_dynamic_storage_bool(this: *mut Self, number_of_elements: usize) -> *mut bool {
        ZoneBoolAllocator::allocate_bool(&raw mut (*this).allocator, number_of_elements)
    }
}

impl SmallVector<UntaggingKind, 8> {
    #[inline]
    pub unsafe fn resize_with_initial_value_8(this: *mut Self, new_size: usize, initial_value: *const UntaggingKind) {
        if new_size > Self::capacity(this) {
            Self::grow_with_min_capacity_usize_2(this, new_size);
        }
        let new_end = (*this).begin.add(new_size);
        if new_end > (*this).end {
            uninitialized_fill::<UntaggingKind>((*this).end, new_end, initial_value);
        }
        (*this).end = new_end;
    }
}

impl SmallVectorZoneAllocator<MapRef, 8> {
    #[inline]
    pub unsafe fn reserve(this: *mut Self, new_capacity: usize) {
        if new_capacity > Self::capacity(this) {
            Self::grow_with_min_capacity(this, new_capacity);
        }
    }
}

impl SmallVector<AddressRegion, 1> {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_usize(this: *mut Self, args: *mut usize, args_2: *mut usize) {
        let storage = (*this).end as *mut rt::c_void;
        (*this).end = (*this).end.add(1);
        rt::new_at(storage as *mut AddressRegion, AddressRegion::with_address(*args, *args_2));
    }
}

impl SmallVector<JsonProperty, 32> {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_object_handle(
        this: *mut Self,
        args: *const JsonString,
        args_2: *mut Handle<Object>,
    ) {
        let storage = (*this).end as *mut rt::c_void;
        (*this).end = (*this).end.add(1);
        rt::new_at(storage as *mut JsonProperty, JsonProperty::with_string_and_value(*args, *args_2));
    }
}

impl SmallVector<SwitchOpCase, 16> {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_block_u32(
        this: *mut Self,
        args: *mut u32,
        args_2: *mut *mut Block,
        args_3: *mut BranchHint,
    ) {
        let storage = (*this).end as *mut rt::c_void;
        (*this).end = (*this).end.add(1);
        rt::new_at(storage as *mut SwitchOpCase, SwitchOpCase::new(*args as i32, *args_2, *args_3));
    }
}

impl SmallVector<DotCandidate, 2> {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_simd128(
        this: *mut Self,
        args: *mut OpIndex,
        args_2: *mut V<Simd128>,
        args_3: *mut V<Simd128>,
    ) {
        let storage = (*this).end as *mut rt::c_void;
        (*this).end = (*this).end.add(1);
        rt::new_at(storage as *mut DotCandidate, {
            let mut v = rt::room!(DotCandidate);
            v.dot = *args;
            v.left = (*args_2).base;
            v.right = (*args_3).base;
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
        <SmallVector<DecodedLocalEntry<NoValidationTag>, 8>>::destroy(this)
    }
}

impl rt::Destroy for SmallVector<DecodedLocalEntry<FullValidationTag>, 8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<DecodedLocalEntry<FullValidationTag>, 8>) {
        <SmallVector<DecodedLocalEntry<FullValidationTag>, 8>>::destroy(this)
    }
}

impl rt::Destroy for SmallVector<LogOutstandingCodesForIsolateScriptData, 2> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<LogOutstandingCodesForIsolateScriptData, 2>) {
        <SmallVector<LogOutstandingCodesForIsolateScriptData, 2>>::destroy_2(this)
    }
}

impl rt::Destroy for SmallVector<bool, 8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<bool, 8>) { <SmallVector<bool, 8>>::destroy(this) }
}

impl rt::Destroy for SmallVector<i8, 128> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<i8, 128>) { <SmallVector<i8, 128>>::destroy(this) }
}

impl rt::Destroy for SmallVector<*const Block, 128> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<*const Block, 128>) { <SmallVector<*const Block, 128>>::destroy(this) }
}

impl rt::Destroy for SmallVector<*const Block, 16> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<*const Block, 16>) { <SmallVector<*const Block, 16>>::destroy(this) }
}

impl rt::Destroy for SmallVector<*const FrameStateOp, 32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<*const FrameStateOp, 32>) {
        <SmallVector<*const FrameStateOp, 32>>::destroy(this)
    }
}

impl rt::Destroy for SmallVector<*const Operation, 16> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<*const Operation, 16>) {
        <SmallVector<*const Operation, 16>>::destroy(this)
    }
}

impl rt::Destroy for SmallVector<*const BasicBlock, 16> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<*const BasicBlock, 16>) {
        <SmallVector<*const BasicBlock, 16>>::destroy(this)
    }
}

impl rt::Destroy for SmallVector<f64, 16> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<f64, 16>) { <SmallVector<f64, 16>>::destroy(this) }
}

impl rt::Destroy for SmallVector<f32, 16> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<f32, 16>) { <SmallVector<f32, 16>>::destroy(this) }
}

impl rt::Destroy for SmallVector<i32, 16> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<i32, 16>) { <SmallVector<i32, 16>>::destroy(this) }
}

impl rt::Destroy for SmallVector<i32, 2> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<i32, 2>) { <SmallVector<i32, 2>>::destroy(this) }
}

impl rt::Destroy for SmallVector<i32, 32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<i32, 32>) { <SmallVector<i32, 32>>::destroy(this) }
}

impl rt::Destroy for SmallVector<i32, 4> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<i32, 4>) { <SmallVector<i32, 4>>::destroy(this) }
}

impl rt::Destroy for SmallVector<i32, 8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<i32, 8>) { <SmallVector<i32, 8>>::destroy(this) }
}

impl rt::Destroy for SmallVector<pair<*const PhiOp, OpIndex>, 16> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<pair<*const PhiOp, OpIndex>, 16>) {
        <SmallVector<pair<*const PhiOp, OpIndex>, 16>>::destroy(this)
    }
}

impl rt::Destroy for SmallVector<pair<InstanceType, MapRef>, 3> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<pair<InstanceType, MapRef>, 3>) {
        <SmallVector<pair<InstanceType, MapRef>, 3>>::destroy_instance_type(this)
    }
}

impl rt::Destroy for SmallVector<u8, 32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<u8, 32>) { <SmallVector<u8, 32>>::destroy(this) }
}

impl rt::Destroy for SmallVector<u8, 64> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<u8, 64>) { <SmallVector<u8, 64>>::destroy(this) }
}

impl rt::Destroy for SmallVector<u32, 16> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<u32, 16>) { <SmallVector<u32, 16>>::destroy(this) }
}

impl rt::Destroy for SmallVector<u32, 8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<u32, 8>) { <SmallVector<u32, 8>>::destroy(this) }
}

impl rt::Destroy for SmallVector<usize, 16> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<usize, 16>) { <SmallVector<usize, 16>>::destroy(this) }
}

impl rt::Destroy for SmallVector<usize, 32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<usize, 32>) { <SmallVector<usize, 32>>::destroy(this) }
}

impl rt::Destroy for SmallVector<usize, 8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<usize, 8>) { <SmallVector<usize, 8>>::destroy(this) }
}

impl rt::Destroy for SmallVector<UseCounterFeature, 26> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<UseCounterFeature, 26>) {
        <SmallVector<UseCounterFeature, 26>>::destroy(this)
    }
}

impl rt::Destroy for SmallVector<UseCounterFeature, 8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<UseCounterFeature, 8>) {
        <SmallVector<UseCounterFeature, 8>>::destroy(this)
    }
}

impl rt::Destroy for SmallVector<AddressRegion, 1> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<AddressRegion, 1>) { <SmallVector<AddressRegion, 1>>::destroy(this) }
}

impl rt::Destroy for SmallVector<ConstVector<u8>, 16> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<ConstVector<u8>, 16>) { <SmallVector<ConstVector<u8>, 16>>::destroy(this) }
}

impl rt::Destroy for ParallelItemList {
    #[inline(always)]
    unsafe fn destroy(this: *mut ParallelItemList) { ParallelItemList::destroy(this) }
}

impl rt::Destroy for SmallVector<Handle<Map>, 8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<Handle<Map>, 8>) { <SmallVector<Handle<Map>, 8>>::destroy(this) }
}

impl rt::Destroy for SmallVector<Handle<Object>, 16> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<Handle<Object>, 16>) { <SmallVector<Handle<Object>, 16>>::destroy(this) }
}

impl rt::Destroy for SmallVector<*mut Label, 64> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<*mut Label, 64>) { <SmallVector<*mut Label, 64>>::destroy(this) }
}

impl rt::Destroy for SmallVector<*mut LocalHeap, 4> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<*mut LocalHeap, 4>) { <SmallVector<*mut LocalHeap, 4>>::destroy(this) }
}

impl rt::Destroy for SmallVector<MachineRepresentation, 4> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<MachineRepresentation, 4>) {
        <SmallVector<MachineRepresentation, 4>>::destroy(this)
    }
}

impl rt::Destroy for SmallVector<Tagged<Map>, 16> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<Tagged<Map>, 16>) { <SmallVector<Tagged<Map>, 16>>::destroy(this) }
}

impl rt::Destroy for SmallVector<Tagged<Map>, 64> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<Tagged<Map>, 64>) { <SmallVector<Tagged<Map>, 64>>::destroy(this) }
}

impl rt::Destroy for SmallVector<Tagged<String>, 32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<Tagged<String>, 32>) { <SmallVector<Tagged<String>, 32>>::destroy(this) }
}

impl rt::Destroy for SmallVector<WasmIntoJSInlinerImplValue, 4> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<WasmIntoJSInlinerImplValue, 4>) {
        <SmallVector<WasmIntoJSInlinerImplValue, 4>>::destroy(this)
    }
}

impl rt::Destroy for SmallVector<Edge, 4> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<Edge, 4>) { <SmallVector<Edge, 4>>::destroy(this) }
}

impl rt::Destroy for SmallVector<InstructionOperand, 3> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<InstructionOperand, 3>) {
        <SmallVector<InstructionOperand, 3>>::destroy(this)
    }
}

impl rt::Destroy for SmallVector<*mut ScheduleGraphNode, 8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<*mut ScheduleGraphNode, 8>) {
        <SmallVector<*mut ScheduleGraphNode, 8>>::destroy(this)
    }
}

impl rt::Destroy for SmallVector<MapRef, 1> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<MapRef, 1>) { <SmallVector<MapRef, 1>>::destroy(this) }
}

impl rt::Destroy for SmallVector<MapRef, 3> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<MapRef, 3>) { <SmallVector<MapRef, 3>>::destroy(this) }
}

impl rt::Destroy for SmallVector<MapRef, 8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<MapRef, 8>) { <SmallVector<MapRef, 8>>::destroy(this) }
}

impl rt::Destroy for SmallVector<*mut Node, 1> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<*mut Node, 1>) { <SmallVector<*mut Node, 1>>::destroy(this) }
}

impl rt::Destroy for SmallVector<*mut Node, 10> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<*mut Node, 10>) { <SmallVector<*mut Node, 10>>::destroy(this) }
}

impl rt::Destroy for SmallVector<*mut Node, 16> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<*mut Node, 16>) { <SmallVector<*mut Node, 16>>::destroy(this) }
}

impl rt::Destroy for SmallVector<*mut Node, 19> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<*mut Node, 19>) { <SmallVector<*mut Node, 19>>::destroy(this) }
}

impl rt::Destroy for SmallVector<*mut Node, 2> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<*mut Node, 2>) { <SmallVector<*mut Node, 2>>::destroy(this) }
}

impl rt::Destroy for SmallVector<*mut Node, 4> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<*mut Node, 4>) { <SmallVector<*mut Node, 4>>::destroy(this) }
}

impl rt::Destroy for SmallVector<*mut Node, 8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<*mut Node, 8>) { <SmallVector<*mut Node, 8>>::destroy(this) }
}

impl rt::Destroy for SmallVector<*mut Block, 32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<*mut Block, 32>) { <SmallVector<*mut Block, 32>>::destroy(this) }
}

impl rt::Destroy for SmallVector<*mut Block, 4> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<*mut Block, 4>) { <SmallVector<*mut Block, 4>>::destroy(this) }
}

impl rt::Destroy for SmallVector<*mut Block, 5> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<*mut Block, 5>) { <SmallVector<*mut Block, 5>>::destroy(this) }
}

impl rt::Destroy for SmallVector<*mut Block, 8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<*mut Block, 8>) { <SmallVector<*mut Block, 8>>::destroy(this) }
}

impl rt::Destroy for SmallVector<MemoryRepresentation, 4> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<MemoryRepresentation, 4>) {
        <SmallVector<MemoryRepresentation, 4>>::destroy(this)
    }
}

impl rt::Destroy for SmallVector<MemoryRepresentation, 5> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<MemoryRepresentation, 5>) {
        <SmallVector<MemoryRepresentation, 5>>::destroy(this)
    }
}

impl rt::Destroy for SmallVector<OpIndex, 1> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<OpIndex, 1>) { <SmallVector<OpIndex, 1>>::destroy(this) }
}

impl rt::Destroy for SmallVector<OpIndex, 16> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<OpIndex, 16>) { <SmallVector<OpIndex, 16>>::destroy(this) }
}

impl rt::Destroy for SmallVector<OpIndex, 32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<OpIndex, 32>) { <SmallVector<OpIndex, 32>>::destroy(this) }
}

impl rt::Destroy for SmallVector<OpIndex, 4> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<OpIndex, 4>) { <SmallVector<OpIndex, 4>>::destroy(this) }
}

impl rt::Destroy for SmallVector<OpIndex, 6> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<OpIndex, 6>) { <SmallVector<OpIndex, 6>>::destroy(this) }
}

impl rt::Destroy for SmallVector<OpIndex, 64> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<OpIndex, 64>) { <SmallVector<OpIndex, 64>>::destroy(this) }
}

impl rt::Destroy for SmallVector<OpIndex, 8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<OpIndex, 8>) { <SmallVector<OpIndex, 8>>::destroy(this) }
}

impl rt::Destroy for SmallVector<RegisterRepresentation, 2> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<RegisterRepresentation, 2>) {
        <SmallVector<RegisterRepresentation, 2>>::destroy(this)
    }
}

impl rt::Destroy for SmallVector<SnapshotTableSnapshot<*mut ValueNode, ObjectField>, 4> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<SnapshotTableSnapshot<*mut ValueNode, ObjectField>, 4>) {
        <SmallVector<SnapshotTableSnapshot<*mut ValueNode, ObjectField>, 4>>::destroy(this)
    }
}

impl rt::Destroy for SmallVector<SnapshotTableSnapshot<ValueType>, 8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<SnapshotTableSnapshot<ValueType>, 8>) {
        <SmallVector<SnapshotTableSnapshot<ValueType>, 8>>::destroy(this)
    }
}

impl rt::Destroy for SmallVector<SwitchOpCase, 16> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<SwitchOpCase, 16>) { <SmallVector<SwitchOpCase, 16>>::destroy(this) }
}

impl rt::Destroy for SmallVector<Type, 4> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<Type, 4>) { <SmallVector<Type, 4>>::destroy(this) }
}

impl rt::Destroy for SmallVector<V<Object>, 16> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<V<Object>, 16>) { <SmallVector<V<Object>, 16>>::destroy(this) }
}

impl rt::Destroy for SmallVector<V<Any>, 8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<V<Any>, 8>) { <SmallVector<V<Any>, 8>>::destroy(this) }
}

impl rt::Destroy for SmallVector<ExceptionHandlerTrampolineBuilderMove, 16> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<ExceptionHandlerTrampolineBuilderMove, 16>) {
        <SmallVector<ExceptionHandlerTrampolineBuilderMove, 16>>::destroy(this)
    }
}

impl rt::Destroy for SmallVector<*mut BasicBlock, 2> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<*mut BasicBlock, 2>) { <SmallVector<*mut BasicBlock, 2>>::destroy(this) }
}

impl rt::Destroy for SmallVector<*mut ControlNode, 16> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<*mut ControlNode, 16>) {
        <SmallVector<*mut ControlNode, 16>>::destroy(this)
    }
}

impl rt::Destroy for SmallVectorLeafNode_3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVectorLeafNode_3) { SmallVectorLeafNode_3::destroy(this) }
}

impl rt::Destroy for SmallVectorTreeNodeBase_3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVectorTreeNodeBase_3) { SmallVectorTreeNodeBase_3::destroy(this) }
}

impl rt::Destroy for SmallVector<*mut LeafNode<TupleValueNode, *mut ValueNode>, 64> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<*mut LeafNode<TupleValueNode, *mut ValueNode>, 64>) {
        <SmallVector<*mut LeafNode<TupleValueNode, *mut ValueNode>, 64>>::destroy(this)
    }
}

impl rt::Destroy for SmallVector<*mut TreeNodeBase<TupleValueNode, *mut ValueNode>, 64> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<*mut TreeNodeBase<TupleValueNode, *mut ValueNode>, 64>) {
        <SmallVector<*mut TreeNodeBase<TupleValueNode, *mut ValueNode>, 64>>::destroy(this)
    }
}

impl rt::Destroy for SmallVector<*mut LeafNode<u32, AvailableExpression>, 64> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<*mut LeafNode<u32, AvailableExpression>, 64>) {
        <SmallVector<*mut LeafNode<u32, AvailableExpression>, 64>>::destroy(this)
    }
}

impl rt::Destroy for SmallVector<*mut TreeNodeBase<u32, AvailableExpression>, 64> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<*mut TreeNodeBase<u32, AvailableExpression>, 64>) {
        <SmallVector<*mut TreeNodeBase<u32, AvailableExpression>, 64>>::destroy(this)
    }
}

impl rt::Destroy for SmallVector<*mut LeafNodePropertyKey, 64> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<*mut LeafNodePropertyKey, 64>) {
        <SmallVector<*mut LeafNodePropertyKey, 64>>::destroy(this)
    }
}

impl rt::Destroy for SmallVector<*mut TreeNodeBasePropertyKey, 64> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<*mut TreeNodeBasePropertyKey, 64>) {
        <SmallVector<*mut TreeNodeBasePropertyKey, 64>>::destroy(this)
    }
}

impl rt::Destroy for SmallVector<*mut LeafNode<*mut ValueNode, NodeInfo>, 64> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<*mut LeafNode<*mut ValueNode, NodeInfo>, 64>) {
        <SmallVector<*mut LeafNode<*mut ValueNode, NodeInfo>, 64>>::destroy(this)
    }
}

impl rt::Destroy for SmallVector<*mut TreeNodeBase<*mut ValueNode, NodeInfo>, 64> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<*mut TreeNodeBase<*mut ValueNode, NodeInfo>, 64>) {
        <SmallVector<*mut TreeNodeBase<*mut ValueNode, NodeInfo>, 64>>::destroy(this)
    }
}

impl rt::Destroy for SmallVector<*mut LeafNode<*mut ValueNode, *mut ValueNode>, 64> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<*mut LeafNode<*mut ValueNode, *mut ValueNode>, 64>) {
        <SmallVector<*mut LeafNode<*mut ValueNode, *mut ValueNode>, 64>>::destroy(this)
    }
}

impl rt::Destroy for SmallVector<*mut TreeNodeBase<*mut ValueNode, *mut ValueNode>, 64> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<*mut TreeNodeBase<*mut ValueNode, *mut ValueNode>, 64>) {
        <SmallVector<*mut TreeNodeBase<*mut ValueNode, *mut ValueNode>, 64>>::destroy(this)
    }
}

impl rt::Destroy for SmallVector<UntaggingKind, 8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<UntaggingKind, 8>) { <SmallVector<UntaggingKind, 8>>::destroy(this) }
}

impl rt::Destroy for SmallVector<*mut ValueNode, 16> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<*mut ValueNode, 16>) { <SmallVector<*mut ValueNode, 16>>::destroy(this) }
}

impl rt::Destroy for SmallVector<*mut ValueNode, 8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<*mut ValueNode, 8>) { <SmallVector<*mut ValueNode, 8>>::destroy(this) }
}

impl rt::Destroy for SmallVector<Value, 8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<Value, 8>) { <SmallVector<Value, 8>>::destroy(this) }
}

impl rt::Destroy for CallTargetVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallTargetVector) { CallTargetVector::destroy(this) }
}

impl rt::Destroy for SmallVector<ConstantExpressionInterfaceValue, 8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<ConstantExpressionInterfaceValue, 8>) {
        <SmallVector<ConstantExpressionInterfaceValue, 8>>::destroy(this)
    }
}

impl rt::Destroy for SmallVector<ValueType, 32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<ValueType, 32>) { <SmallVector<ValueType, 32>>::destroy(this) }
}

impl rt::Destroy for SmallVector<ValueType, 8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector<ValueType, 8>) { <SmallVector<ValueType, 8>>::destroy(this) }
}
