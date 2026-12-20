// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/zone/zone-containers.h

use crate::include::v8_fast_api_calls::CFunctionInfo;
use crate::lib::algorithm::{equal_with_last2, lexicographical_compare};
use crate::lib::iterator::{make_reverse_iterator, reverse_iterator};
use crate::lib::list::ListBFEntry;
use crate::lib::map::{
    MapBoundsCheckInfo, MapI32I32PairZoneAllocator, MapNodePtrPersistentMapNodeFieldOrElementValue,
    MultimapSourceTextModuleDescriptorEntry,
};
use crate::lib::queue::PriorityQueueMaglevCallSiteInfo;
use crate::lib::set::{MultisetLiveRange, SetBlock};
use crate::lib::unordered_map::UnorderedMapNodePtrValueNode;
use crate::lib::utility::{pair, swap_ref};
use crate::src::ast::ast::{ConditionalChainEntry, Expression};
use crate::src::ast::modules::AstRawStringComparer;
use crate::src::base::logging::{check, unimplemented};
use crate::src::base::memcopy::mem_copy;
use crate::src::base::small_vector::{SmallVector, SmallVectorZoneAllocator};
use crate::src::base::vector::{Vector, vector_of};
use crate::src::codegen::label::Label;
use crate::src::codegen::linkage_location::LinkageLocation;
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::source_position::SourcePosition;
use crate::src::common::globals::NO_SOURCE_POSITION;
use crate::src::compiler::node;
use crate::src::compiler::backend::code_generator::EffectHandlerInfo;
use crate::src::compiler::backend::instruction::RpoNumber;
use crate::src::compiler::backend::instruction_selector::PushParameter;
use crate::src::compiler::backend::register_allocator::{LiveRange, UnhandledLiveRangeOrdering};
use crate::src::compiler::bytecode_analysis::{LoopInfo, LoopStackEntry};
use crate::src::compiler::bytecode_graph_builder::{ExceptionHandler, IteratorsStates};
use crate::src::compiler::control_equivalence::DFSStackEntry;
use crate::src::compiler::escape_analysis::EffectGraphReducerNodeState;
use crate::src::compiler::graph_reducer::GraphReducerNodeState;
use crate::src::compiler::node::UsesConstIterator;
use crate::src::compiler::schedule::BasicBlock;
use crate::src::compiler::simplified_lowering::RepresentationSelectorNodeState;
use crate::src::compiler::turboshaft::graph::Block;
use crate::src::compiler::turboshaft::index::{Any, OpIndex, V};
use crate::src::compiler::turboshaft::instruction_selection_phase::{
    TurboshaftSpecialRPONumbererLoopInfo, TurboshaftSpecialRPONumbererSpecialRPOStackFrame,
};
use crate::src::compiler::turboshaft::operations::{Operation, SaturatedUint8};
use crate::src::compiler::turboshaft::representations::MaybeRegisterRepresentation;
use crate::src::compiler::turboshaft::snapshot_table::{SnapshotTableKeyObjectField, SnapshotTableKeyVariableData};
use crate::src::compiler::turboshaft::types::Type;
use crate::src::compiler::turboshaft::wasm_shuffle_reducer::{DemandState, MultiUserBits, ShuffleWindow};
use crate::src::copies::base::small_vector::INLINE_SIZE_4;
use crate::src::deoptimizer::frame_translation_builder::{
    FrameTranslationBuilderInstruction, SignedOperand, UnsignedOperand,
};
use crate::src::deoptimizer::translation_opcode::TranslationOpcode;
use crate::src::handles::handles::Handle;
use crate::src::maglev::maglev_graph::MaglevCallSiteInfoCompare;
use crate::src::maglev::maglev_graph_builder::{HandlerTableEntry, MaglevCallSiteInfo};
use crate::src::maglev::maglev_ir::{Node, Phi, ValueNode};
use crate::src::maglev::maglev_post_hoc_optimizations_processors::BoundsCheckInfo;
use crate::src::maglev::maglev_regalloc::BlockPatch;
use crate::src::objects::module::ModuleInStateEvaluatedSourceTextModuleEvaluatingAsync;
use crate::src::regexp::experimental::experimental_compiler::BFEntry;
use crate::src::wasm::baseline::liftoff_compiler::MovableLabel;
use crate::src::wasm::baseline::liftoff_varstate::LiftoffVarState;
use crate::src::wasm::effect_handler::EffectHandlerTagIndex;
use crate::src::wasm::value_type::{CanonicalTypeIndex, ModuleTypeIndex};
use crate::src::wasm::wasm_code_coverage::WasmCodeRange;
use crate::src::wasm::wasm_module_builder::{WasmElemSegmentEntry, WasmElemSegmentEntryKind, WasmModuleBuilderRecGroup};
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_allocator::{ZoneAllocator, ZoneAllocatorAstRawStringPtrPairSourceTextModuleDescriptorEntry_2};
use crate::src::zone::zone_containers::{
    SmallZoneVector, ZoneAbslFlatHashMapBlockIndex, ZoneAbslFlatHashMapElidedStringPart, ZoneAbslFlatHashSetValueNode,
    ZoneDeque, ZoneDequePendingAssessment, ZoneLinkedList, ZoneMap, ZoneMapLess, ZoneQueue, ZoneQueuePendingAssessment,
    ZoneSet, ZoneSetBlock, ZoneSetNode, ZoneSetRpoNumber, ZoneSetSourceTextModule, ZoneSetStoreOp, ZoneStack,
    ZoneUnorderedMapCharacterRange, ZoneUnorderedMapNodePtrValueNode, ZoneVector, ZoneVectorI32PairI32,
    ZoneVectorModuleTypeIndex, ZoneVectorOpIndexPairOpIndex, ZoneVectorPhi, ZoneVectorVariable,
};
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{FlatHashMapBlockIndex, FlatHashMapElidedStringPart};

impl ZoneVector<bool> {
    /// Constructs a new vector and fills it with {size} elements, each
    /// constructed via the default constructor.
    #[inline]
    pub unsafe fn with_size_bool(size: usize, zone: *mut Zone) -> Self {
        let mut this = Self {
            zone,
            data: if size > 0 { Zone::allocate_array_2::<bool>(zone, size) } else { std::ptr::null_mut::<bool>() },
            end: std::ptr::null_mut::<bool>(),
            capacity: std::ptr::null_mut::<bool>(),
        };
        this.capacity = this.data.add(size);
        this.end = this.capacity;
        let mut p = this.data;
        while p < this.end {
            Self::emplace_at(&raw mut this, p, false);
            p = p.add(1);
        }
        this
    }

    #[inline]
    pub unsafe fn insert_ptr_bool(this: *mut Self, pos: *const bool, count: usize, value: *const bool) -> *mut bool {
        let mut assignable: usize = 0;
        let position = Self::prepare_for_insertion_2(this, pos, count, &raw mut assignable);
        let mut dst = position;
        let mut stop = dst.add(assignable);
        while dst < stop {
            Self::copying_overwrite(this, dst, value);
            dst = dst.add(1);
        }
        stop = position.add(count);
        while dst < stop {
            Self::emplace_at(this, dst, *value);
            dst = dst.add(1);
        }
        position
    }
}

impl ZoneVector<*const CFunctionInfo> {
    #[inline]
    pub unsafe fn with_size_c_function_info(size: usize, zone: *mut Zone) -> Self {
        let mut this = Self {
            zone,
            data: if size > 0 {
                Zone::allocate_array::<*const CFunctionInfo>(zone, size)
            } else {
                std::ptr::null_mut::<*const CFunctionInfo>()
            },
            end: std::ptr::null_mut::<*const CFunctionInfo>(),
            capacity: std::ptr::null_mut::<*const CFunctionInfo>(),
        };
        this.capacity = this.data.add(size);
        this.end = this.capacity;
        let mut p = this.data;
        while p < this.end {
            Self::emplace_at(&raw mut this, p, std::ptr::null::<CFunctionInfo>());
            p = p.add(1);
        }
        this
    }
}

impl ZoneVector<i32> {
    #[inline]
    pub unsafe fn with_size_i32(size: usize, zone: *mut Zone) -> Self {
        let mut this = Self {
            zone,
            data: if size > 0 { Zone::allocate_array::<i32>(zone, size) } else { std::ptr::null_mut::<i32>() },
            end: std::ptr::null_mut::<i32>(),
            capacity: std::ptr::null_mut::<i32>(),
        };
        this.capacity = this.data.add(size);
        this.end = this.capacity;
        let mut p = this.data;
        while p < this.end {
            Self::emplace_at(&raw mut this, p, 0);
            p = p.add(1);
        }
        this
    }

    #[inline]
    pub unsafe fn resize_i32(this: *mut Self, new_size: usize) {
        Self::ensure_capacity(this, new_size);
        let new_end = (*this).data.add(new_size);
        let mut p = (*this).end;
        while p < new_end {
            Self::emplace_at(this, p, 0);
            p = p.add(1);
        }
        (*this).end = new_end;
    }

    #[inline]
    pub unsafe fn crbegin(this: *const Self) -> reverse_iterator<*const i32> {
        make_reverse_iterator::<*const i32>(Self::cend(this))
    }

    #[inline]
    pub unsafe fn crend(this: *const Self) -> reverse_iterator<*const i32> {
        make_reverse_iterator::<*const i32>(Self::cbegin(this))
    }

    #[inline]
    pub unsafe fn emplace_back_i32(this: *mut Self, args: *const i32) -> *mut i32 {
        Self::ensure_one_more_capacity(this);
        let ptr = (*this).end;
        (*this).end = ptr.add(1);
        rt::new_at(ptr, *args);
        ptr
    }
}

impl ZoneVector<u8> {
    #[inline]
    pub unsafe fn with_size_u8(size: usize, zone: *mut Zone) -> Self {
        let mut this = Self {
            zone,
            data: if size > 0 { Zone::allocate_array_2::<u8>(zone, size) } else { std::ptr::null_mut::<u8>() },
            end: std::ptr::null_mut::<u8>(),
            capacity: std::ptr::null_mut::<u8>(),
        };
        this.capacity = this.data.add(size);
        this.end = this.capacity;
        let mut p = this.data;
        while p < this.end {
            Self::emplace_at(&raw mut this, p, 0);
            p = p.add(1);
        }
        this
    }

    /// Constructs a new vector and fills it with the contents of the range
    /// [first, last).
    #[inline]
    pub unsafe fn with_first_str(mut first: *const u8, last: *const u8, zone: *mut Zone) -> Self {
        let mut this = Self {
            zone,
            data: std::ptr::null_mut::<u8>(),
            end: std::ptr::null_mut::<u8>(),
            capacity: std::ptr::null_mut::<u8>(),
        };
        let size = rt::ptr_diff(last, first) as usize;
        this.data = if size > 0 { Zone::allocate_array_2::<u8>(zone, size) } else { std::ptr::null_mut::<u8>() };
        this.capacity = this.data.add(size);
        this.end = this.capacity;
        let mut p = this.data;
        while p < this.end {
            Self::emplace_at(&raw mut this, p, *first);
            first = first.add(1);
            p = p.add(1);
        }
        this
    }

    #[inline]
    pub unsafe fn with_first_u8(mut first: *mut u8, last: *mut u8, zone: *mut Zone) -> Self {
        let mut this = Self {
            zone,
            data: std::ptr::null_mut::<u8>(),
            end: std::ptr::null_mut::<u8>(),
            capacity: std::ptr::null_mut::<u8>(),
        };
        let size = rt::ptr_diff(last, first) as usize;
        this.data = if size > 0 { Zone::allocate_array_2::<u8>(zone, size) } else { std::ptr::null_mut::<u8>() };
        this.capacity = this.data.add(size);
        this.end = this.capacity;
        let mut p = this.data;
        while p < this.end {
            Self::emplace_at(&raw mut this, p, *first);
            first = first.add(1);
            p = p.add(1);
        }
        this
    }

    /// Assignment operators.
    #[inline]
    pub unsafe fn assign_zone_vector_u8(this: *mut Self, other: *const Self) -> *mut Self {
        // Self-assignment would cause undefined behavior in the !copy_assignable
        // branch, but likely indicates a bug in calling code anyway.
        let src = (*other).data;
        if Self::capacity(this) >= Self::size(other) && (*this).zone == (*other).zone {
            let dst = (*this).data;
            let size = Self::size(other);
            if size != 0 {
                mem_copy(dst as *mut rt::c_void, src as *const rt::c_void, size * size_of::<u8>());
            }
            (*this).end = dst.add(size);
        } else {
            if !(*this).data.is_null() {}
            let new_cap = Self::capacity(other);
            if new_cap > 0 {
                (*this).data = Zone::allocate_array_2::<u8>((*this).zone, new_cap);
                Self::copy_to_new_storage_src_u8(this, (*this).data, (*other).data, (*other).end);
            } else {
                (*this).data = std::ptr::null_mut::<u8>();
            }
            (*this).capacity = (*this).data.add(new_cap);
            (*this).end = (*this).data.add(Self::size(other));
        }
        this
    }

    #[inline]
    pub unsafe fn resize_u8(this: *mut Self, new_size: usize) {
        Self::ensure_capacity_2(this, new_size);
        let new_end = (*this).data.add(new_size);
        let mut p = (*this).end;
        while p < new_end {
            Self::emplace_at(this, p, 0);
            p = p.add(1);
        }
        (*this).end = new_end;
    }

    #[inline]
    pub unsafe fn insert_str(this: *mut Self, pos: *const u8, first: *const u8, last: *const u8) -> *mut u8 {
        let count = rt::ptr_diff(last, first) as usize;
        let mut assignable: usize = 0;
        let position = Self::prepare_for_insertion_2(this, pos, count, &raw mut assignable);
        mem_copy(position as *mut rt::c_void, first as *const rt::c_void, count * size_of::<u8>());
        position
    }

    #[inline(always)]
    pub unsafe fn copy_to_new_storage_src_u8(this: *mut Self, dst: *mut u8, src: *const u8, src_end: *const u8) {
        mem_copy(
            dst as *mut rt::c_void,
            src as *const rt::c_void,
            rt::ptr_diff(src_end, src) as usize * size_of::<u8>(),
        );
    }
}

impl ZoneVector<u32> {
    #[inline]
    pub unsafe fn with_size_u32(size: usize, zone: *mut Zone) -> Self {
        let mut this = Self {
            zone,
            data: if size > 0 { Zone::allocate_array::<u32>(zone, size) } else { std::ptr::null_mut::<u32>() },
            end: std::ptr::null_mut::<u32>(),
            capacity: std::ptr::null_mut::<u32>(),
        };
        this.capacity = this.data.add(size);
        this.end = this.capacity;
        let mut p = this.data;
        while p < this.end {
            Self::emplace_at(&raw mut this, p, 0);
            p = p.add(1);
        }
        this
    }
}

impl ZoneVector<usize> {
    #[inline]
    pub unsafe fn with_size_usize(size: usize, zone: *mut Zone) -> Self {
        let mut this = Self {
            zone,
            data: if size > 0 { Zone::allocate_array::<usize>(zone, size) } else { std::ptr::null_mut::<usize>() },
            end: std::ptr::null_mut::<usize>(),
            capacity: std::ptr::null_mut::<usize>(),
        };
        this.capacity = this.data.add(size);
        this.end = this.capacity;
        let mut p = this.data;
        while p < this.end {
            Self::emplace_at(&raw mut this, p, 0);
            p = p.add(1);
        }
        this
    }
}

impl ZoneVector<SaturatedUint8> {
    #[inline]
    pub unsafe fn with_size_saturated_uint8(size: usize, zone: *mut Zone) -> Self {
        let mut this = Self {
            zone,
            data: if size > 0 {
                Zone::allocate_array_2::<SaturatedUint8>(zone, size)
            } else {
                std::ptr::null_mut::<SaturatedUint8>()
            },
            end: std::ptr::null_mut::<SaturatedUint8>(),
            capacity: std::ptr::null_mut::<SaturatedUint8>(),
        };
        this.capacity = this.data.add(size);
        this.end = this.capacity;
        let mut p = this.data;
        while p < this.end {
            Self::emplace_at(&raw mut this, p, SaturatedUint8::new());
            p = p.add(1);
        }
        this
    }
}

impl ZoneVectorOpIndexPairOpIndex {
    #[inline]
    pub unsafe fn with_first_op_index(
        mut first: *mut pair<OpIndex, OpIndex>,
        last: *mut pair<OpIndex, OpIndex>,
        zone: *mut Zone,
    ) -> Self {
        let mut this = Self {
            zone,
            data: std::ptr::null_mut::<pair<OpIndex, OpIndex>>(),
            end: std::ptr::null_mut::<pair<OpIndex, OpIndex>>(),
            capacity: std::ptr::null_mut::<pair<OpIndex, OpIndex>>(),
        };
        let size = rt::ptr_diff(last, first) as usize;
        this.data = if size > 0 {
            Zone::allocate_array::<pair<OpIndex, OpIndex>>(zone, size)
        } else {
            std::ptr::null_mut::<pair<OpIndex, OpIndex>>()
        };
        this.capacity = this.data.add(size);
        this.end = this.capacity;
        let mut p = this.data;
        while p < this.end {
            Self::emplace_at(&raw mut this, p, *first);
            first = first.add(1);
            p = p.add(1);
        }
        this
    }

    #[inline]
    pub unsafe fn emplace_back_op_index_ref(
        this: *mut Self,
        args: *mut V<Any>,
        args_2: *mut OpIndex,
    ) -> *mut pair<OpIndex, OpIndex> {
        Self::ensure_one_more_capacity_3(this);
        let ptr = (*this).end;
        (*this).end = ptr.add(1);
        rt::new_at(ptr, pair::<OpIndex, OpIndex>::with_u1_7::<Any>(*args, *args_2));
        ptr
    }

    #[inline]
    pub unsafe fn insert_op_index(
        this: *mut Self,
        pos: *const pair<OpIndex, OpIndex>,
        first: *mut pair<OpIndex, OpIndex>,
        last: *mut pair<OpIndex, OpIndex>,
    ) -> *mut pair<OpIndex, OpIndex> {
        let count = rt::ptr_diff(last, first) as usize;
        let mut assignable: usize = 0;
        let position = Self::prepare_for_insertion_op_index(this, pos, count, &raw mut assignable);
        Self::copying_overwrite_with_src_end(this, position, first, first.add(assignable));
        Self::copy_to_new_storage_src_pair_ptr(this, position.add(assignable), first.add(assignable), last);
        position
    }

    #[inline]
    pub unsafe fn prepare_for_insertion_op_index(
        this: *mut Self,
        pos: *const pair<OpIndex, OpIndex>,
        count: usize,
        assignable: *mut usize,
    ) -> *mut pair<OpIndex, OpIndex> {
        check!(
            usize::MAX.wrapping_sub(Self::size(this)) >= count,
            c"std::numeric_limits<size_t>::max() - size() >= count"
        );
        let index = rt::ptr_diff(pos, (*this).data) as usize;
        let to_shift = rt::ptr_diff(Self::end(this), pos) as usize;
        if Self::capacity(this) < Self::size(this).wrapping_add(count) {
            *assignable = 0; // Fresh memory is not assignable (must be constructed).
            let old_data = (*this).data;
            let old_end = (*this).end;
            let old_size = Self::size(this);
            let new_capacity = Self::new_capacity(this, old_size.wrapping_add(count));
            (*this).data = Zone::allocate_array::<pair<OpIndex, OpIndex>>((*this).zone, new_capacity);
            (*this).end = (*this).data.add(old_size).add(count);
            if !old_data.is_null() {
                Self::move_to_new_storage_with_src_end_ptr(this, (*this).data, old_data, pos);
                Self::move_to_new_storage_with_src_end_ptr(
                    this,
                    (*this).data.add(index).add(count),
                    pos as *mut pair<OpIndex, OpIndex>,
                    old_end,
                );
            }
            (*this).capacity = (*this).data.add(new_capacity);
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
            let assignable_slots = to_shift.min(count);
            *assignable = assignable_slots;
            // Construct elements in previously-unused area ("HIJ" in the example
            // above). This frees up assignable slots.
            let mut dst = (*this).end.add(count);
            let mut src = (*this).end;
            let stop = dst.offset((assignable_slots as isize).wrapping_neg());
            while dst > stop {
                dst = dst.sub(1);
                src = src.sub(1);
                Self::move_to_new_storage_2(this, dst, src);
            }
            // Move (by assignment) elements into previously used area. This is
            // "DEFG" in "case 2" in the example above.
            while src as *const pair<OpIndex, OpIndex> > pos {
                dst = dst.sub(1);
                src = src.sub(1);
                Self::moving_overwrite(this, dst, src);
            }
            // Not destructing {src} here because that'll happen either in a
            // future iteration (when that spot becomes {dst}) or in {insert()}.
            (*this).end = (*this).end.add(count);
        }
        (*this).data.add(index)
    }
}

impl ZoneVectorVariable {
    #[inline]
    pub unsafe fn assign_zone_vector_variable(this: *mut Self, other: *const Self) -> *mut Self {
        // Self-assignment would cause undefined behavior in the !copy_assignable
        // branch, but likely indicates a bug in calling code anyway.
        let mut src = (*other).data;
        if Self::capacity(this) >= Self::size(other) && (*this).zone == (*other).zone {
            let mut dst = (*this).data;
            while dst < (*this).end && src < (*other).end {
                let a = src as *const pair<SnapshotTableKeyVariableData, OpIndex>;
                pair::<SnapshotTableKeyVariableData, OpIndex>::assign(dst, a);
                src = src.add(1);
                dst = dst.add(1);
            }
            while src < (*other).end {
                Self::emplace_at(this, dst, *src);
                dst = dst.add(1);
                src = src.add(1);
            }
            (*this).end = dst;
        } else {
            if !(*this).data.is_null() {}
            let new_cap = Self::capacity(other);
            if new_cap > 0 {
                (*this).data =
                    Zone::allocate_array::<pair<SnapshotTableKeyVariableData, OpIndex>>((*this).zone, new_cap);
                Self::copy_to_new_storage_src_pair_ptr(this, (*this).data, (*other).data, (*other).end);
            } else {
                (*this).data = std::ptr::null_mut::<pair<SnapshotTableKeyVariableData, OpIndex>>();
            }
            (*this).capacity = (*this).data.add(new_cap);
            (*this).end = (*this).data.add(Self::size(other));
        }
        this
    }
}

impl ZoneVector<LoopInfo> {
    #[inline]
    pub unsafe fn release(this: *mut Self) -> Vector<LoopInfo> {
        let ret_ = vector_of::<ZoneVector<LoopInfo>, LoopInfo>(this);
        (*this).capacity = std::ptr::null_mut::<LoopInfo>();
        (*this).end = std::ptr::null_mut::<LoopInfo>();
        (*this).data = (*this).end;
        ret_
    }

    #[inline]
    pub unsafe fn emplace_back_i32_ref(
        this: *mut Self,
        args: *mut i32,
        args_2: *mut i32,
        args_3: *mut i32,
        args_4: *mut i32,
        args_5: *mut u16,
        args_6: *mut i32,
        args_7: *mut *mut Zone,
    ) -> *mut LoopInfo {
        Self::ensure_one_more_capacity_3(this);
        let ptr = (*this).end;
        (*this).end = ptr.add(1);
        LoopInfo::construct_with_register_count(
            ptr,
            *args,
            *args_2,
            *args_3,
            *args_4,
            *args_5 as i32,
            *args_6,
            *args_7,
        );
        ptr
    }
}

impl ZoneVectorPhi {
    #[inline]
    pub unsafe fn swap(this: *mut Self, other: *mut Self) {
        swap_ref::<*mut pair<*mut Phi, SnapshotTableKeyObjectField>>(&raw mut (*this).data, &raw mut (*other).data);
        swap_ref::<*mut pair<*mut Phi, SnapshotTableKeyObjectField>>(&raw mut (*this).end, &raw mut (*other).end);
        swap_ref::<*mut pair<*mut Phi, SnapshotTableKeyObjectField>>(
            &raw mut (*this).capacity,
            &raw mut (*other).capacity,
        );
    }
}

impl ZoneVector<SourcePosition> {
    #[inline]
    pub unsafe fn resize_source_position(this: *mut Self, new_size: usize) {
        Self::ensure_capacity(this, new_size);
        let new_end = (*this).data.add(new_size);
        let mut p = (*this).end;
        while p < new_end {
            Self::emplace_at(this, p, SourcePosition::new(NO_SOURCE_POSITION, SourcePosition::NOT_INLINED));
            p = p.add(1);
        }
        (*this).end = new_end;
    }
}

impl ZoneVector<PushParameter> {
    #[inline]
    pub unsafe fn resize_push_parameter(this: *mut Self, new_size: usize) {
        Self::ensure_capacity(this, new_size);
        let new_end = (*this).data.add(new_size);
        let mut p = (*this).end;
        while p < new_end {
            Self::emplace_at(
                this,
                p,
                PushParameter::new(OpIndex::new(), LinkageLocation::for_any_register(MachineType::None_())),
            );
            p = p.add(1);
        }
        (*this).end = new_end;
    }
}

impl ZoneVector<MaybeRegisterRepresentation> {
    #[inline]
    pub unsafe fn resize_maybe_register_representation(this: *mut Self, new_size: usize) {
        Self::ensure_capacity_2(this, new_size);
        let new_end = (*this).data.add(new_size);
        let mut p = (*this).end;
        while p < new_end {
            Self::emplace_at(this, p, MaybeRegisterRepresentation::new());
            p = p.add(1);
        }
        (*this).end = new_end;
    }
}

impl ZoneVector<Type> {
    #[inline]
    pub unsafe fn resize_type(this: *mut Self, new_size: usize) {
        Self::ensure_capacity(this, new_size);
        let new_end = (*this).data.add(new_size);
        let mut p = (*this).end;
        while p < new_end {
            Self::emplace_at_type(this, p);
            p = p.add(1);
        }
        (*this).end = new_end;
    }

    #[inline]
    pub unsafe fn emplace_at_type(this: *mut Self, target: *mut Type) { Type::construct(target); }
}

impl ZoneVector<TurboshaftSpecialRPONumbererLoopInfo> {
    #[inline]
    pub unsafe fn resize_with_value_loop_info(
        this: *mut Self,
        new_size: usize,
        value: *const TurboshaftSpecialRPONumbererLoopInfo,
    ) {
        Self::ensure_capacity_4(this, new_size);
        let new_end = (*this).data.add(new_size);
        let mut p = (*this).end;
        while p < new_end {
            Self::emplace_at_ptr_2::<*const TurboshaftSpecialRPONumbererLoopInfo>(this, p, value);
            p = p.add(1);
        }
        let mut p = new_end;
        while p < (*this).end {
            TurboshaftSpecialRPONumbererLoopInfo::destroy(p);
            p = p.add(1);
        }
        (*this).end = new_end;
    }
}

impl ZoneVectorI32PairI32 {
    #[inline]
    pub unsafe fn assign_i32(this: *mut Self, new_size: usize, value: *const pair<i32, i32>) {
        if Self::capacity(this) >= new_size {
            let new_end = (*this).data.add(new_size);
            let assignable = (*this).data.add(Self::size(this).min(new_size));
            let mut p = (*this).data;
            while p < assignable {
                Self::copying_overwrite_pair_ptr(this, p, value);
                p = p.add(1);
            }
            let mut p = assignable;
            while p < new_end {
                Self::copy_to_new_storage_2(this, p, value);
                p = p.add(1);
            }
            (*this).end = new_end;
        } else {
            Self::clear(this);
            Self::ensure_capacity_3(this, new_size);
            let new_end = (*this).data.add(new_size);
            let mut p = (*this).data;
            while p < new_end {
                Self::emplace_at(this, p, *value);
                p = p.add(1);
            }
            (*this).end = new_end;
        }
    }
}

impl ZoneVector<TurboshaftSpecialRPONumbererSpecialRPOStackFrame> {
    #[inline]
    pub unsafe fn pop_back_special_rpo_stack_frame(this: *mut Self) {
        (*this).end = (*this).end.sub(1);
        TurboshaftSpecialRPONumbererSpecialRPOStackFrame::destroy((*this).end);
    }

    #[inline]
    pub unsafe fn emplace_back_i32(
        this: *mut Self,
        args: *mut *const Block,
        args_2: *mut i32,
        args_3: *mut SmallVector<*mut Block, 4>,
    ) -> *mut TurboshaftSpecialRPONumbererSpecialRPOStackFrame {
        Self::ensure_one_more_capacity_special_rpo_stack_frame(this);
        let ptr = (*this).end;
        (*this).end = ptr.add(1);
        {
            rt::temp!(t, SmallVector<*mut Block, 4>);
            TurboshaftSpecialRPONumbererSpecialRPOStackFrame::construct(ptr, *args, *args_2 as usize, {
                <SmallVector<*mut Block, 4>>::construct_move::<{ INLINE_SIZE_4 }, 32>(t.p(), args_3);
                t.live()
            });
        }
        ptr
    }

    #[inline(always)]
    pub unsafe fn ensure_one_more_capacity_special_rpo_stack_frame(this: *mut Self) {
        if (*this).end < (*this).capacity {
            return;
        }
        Self::grow_4(this, Self::capacity(this).wrapping_add(1));
    }
}

impl ZoneVectorModuleTypeIndex {
    #[inline]
    pub unsafe fn emplace_back_i32_ref(
        this: *mut Self,
        args: *mut ModuleTypeIndex,
        args_2: *mut i32,
    ) -> *mut pair<ModuleTypeIndex, u32> {
        Self::ensure_one_more_capacity_3(this);
        let ptr = (*this).end;
        (*this).end = ptr.add(1);
        rt::new_at(ptr, pair::<ModuleTypeIndex, u32>::with_u1_4(*args, *args_2));
        ptr
    }
}

impl ZoneVector<ConditionalChainEntry> {
    #[inline]
    pub unsafe fn emplace_back_expression(
        this: *mut Self,
        args: *mut *mut Expression,
        args_2: *mut *mut Expression,
        args_3: *mut i32,
    ) -> *mut ConditionalChainEntry {
        Self::ensure_one_more_capacity(this);
        let ptr = (*this).end;
        (*this).end = ptr.add(1);
        rt::new_at(ptr, ConditionalChainEntry::new(*args, *args_2, *args_3));
        ptr
    }
}

impl ZoneVector<FrameTranslationBuilderInstruction> {
    #[inline]
    pub unsafe fn emplace_back_signed_operand_signed_operand(
        this: *mut Self,
        args: *mut TranslationOpcode,
        args_2: *mut SignedOperand,
        args_3: *mut SignedOperand,
        args_4: *mut SignedOperand,
        args_5: *mut UnsignedOperand,
        args_6: *mut SignedOperand,
        args_7: *mut SignedOperand,
    ) -> *mut FrameTranslationBuilderInstruction {
        Self::ensure_one_more_capacity(this);
        let ptr = (*this).end;
        (*this).end = ptr.add(1);
        rt::new_at(
            ptr,
            FrameTranslationBuilderInstruction::new_signed_operand_signed_operand(
                *args, *args_2, *args_3, *args_4, *args_5, *args_6, *args_7,
            ),
        );
        ptr
    }

    #[inline]
    pub unsafe fn emplace_back_frame_translation_builder_instruction(
        this: *mut Self,
        args: *mut TranslationOpcode,
    ) -> *mut FrameTranslationBuilderInstruction {
        Self::ensure_one_more_capacity(this);
        let ptr = (*this).end;
        (*this).end = ptr.add(1);
        rt::new_at(ptr, FrameTranslationBuilderInstruction::new(*args));
        ptr
    }
}

impl ZoneVector<ZoneVector<bool>> {
    #[inline]
    pub unsafe fn emplace_back_zone(this: *mut Self, args: *mut i32, args_2: *mut *mut Zone) -> *mut ZoneVector<bool> {
        Self::ensure_one_more_capacity_3(this);
        let ptr = (*this).end;
        (*this).end = ptr.add(1);
        rt::new_at(ptr, ZoneVector::<bool>::with_size_bool(*args as usize, *args_2));
        ptr
    }
}

impl ZoneVector<ZoneVector<OpIndex>> {
    #[inline]
    pub unsafe fn emplace_back_op_index_zone_vector(this: *mut Self, args: *mut *mut Zone) -> *mut ZoneVector<OpIndex> {
        Self::ensure_one_more_capacity_3(this);
        let ptr = (*this).end;
        (*this).end = ptr.add(1);
        rt::new_at(ptr, ZoneVector::<OpIndex>::new(*args));
        ptr
    }
}

impl ZoneVector<EffectHandlerInfo> {
    #[inline]
    pub unsafe fn emplace_back_mutrtcvoid(
        this: *mut Self,
        args: *mut EffectHandlerTagIndex,
        args_2: *mut *mut rt::c_void,
        args_3: *mut i32,
        args_4: *mut CanonicalTypeIndex,
    ) -> *mut EffectHandlerInfo {
        Self::ensure_one_more_capacity(this);
        let ptr = (*this).end;
        (*this).end = ptr.add(1);
        rt::new_at(ptr, EffectHandlerInfo::new(*args, std::ptr::null_mut::<Label>(), *args_3, *args_4));
        ptr
    }
}

impl ZoneVector<MultiUserBits> {
    #[inline]
    pub unsafe fn emplace_back_demand_state(
        this: *mut Self,
        args: *mut *const Operation,
        args_2: *mut DemandState,
        args_3: *mut i32,
    ) -> *mut MultiUserBits {
        Self::ensure_one_more_capacity(this);
        let ptr = (*this).end;
        (*this).end = ptr.add(1);
        rt::new_at(ptr, MultiUserBits::new(*args, *args_2, *args_3 as u32));
        ptr
    }
}

impl ZoneVector<BlockPatch> {
    #[inline]
    pub unsafe fn emplace_back_node(this: *mut Self, args: *mut isize, args_2: *mut *mut Node) -> *mut BlockPatch {
        Self::ensure_one_more_capacity(this);
        let ptr = (*this).end;
        (*this).end = ptr.add(1);
        rt::new_at(ptr, {
            let mut v = rt::room!(BlockPatch);
            v.diff = *args;
            v.new_node = *args_2;
            v
        });
        ptr
    }
}

impl ZoneVector<WasmCodeRange> {
    #[inline]
    pub unsafe fn emplace_back_u32(this: *mut Self, args: *mut u32, args_2: *mut u32) -> *mut WasmCodeRange {
        Self::ensure_one_more_capacity(this);
        let ptr = (*this).end;
        (*this).end = ptr.add(1);
        rt::new_at(ptr, WasmCodeRange::with_start(*args as i32, *args_2 as i32));
        ptr
    }
}

impl ZoneVector<WasmModuleBuilderRecGroup> {
    #[inline]
    pub unsafe fn emplace_back_u32_ref_u32(
        this: *mut Self,
        args: *mut u32,
        args_2: *mut u32,
    ) -> *mut WasmModuleBuilderRecGroup {
        Self::ensure_one_more_capacity(this);
        let ptr = (*this).end;
        (*this).end = ptr.add(1);
        rt::new_at(ptr, {
            let mut v = rt::room!(WasmModuleBuilderRecGroup);
            v.start_index = *args;
            v.size = *args_2;
            v
        });
        ptr
    }
}

impl ZoneVector<WasmElemSegmentEntry> {
    #[inline]
    pub unsafe fn emplace_back_i32(
        this: *mut Self,
        args: *mut WasmElemSegmentEntryKind,
        args_2: *mut i32,
    ) -> *mut WasmElemSegmentEntry {
        Self::ensure_one_more_capacity(this);
        let ptr = (*this).end;
        (*this).end = ptr.add(1);
        rt::new_at(ptr, WasmElemSegmentEntry::new(*args, *args_2 as u32));
        ptr
    }
}

impl ZoneVector<*mut node::Node> {
    #[inline]
    pub unsafe fn insert_const_iterator(
        this: *mut Self,
        pos: *const *mut node::Node,
        mut first: UsesConstIterator,
        last: UsesConstIterator,
    ) -> *mut *mut node::Node {
        let position: *mut *mut node::Node;
        if pos == Self::end(this) as *const *mut node::Node {
            position = (*this).end;
            while first.ne(last) {
                Self::ensure_one_more_capacity(this);
                let v = (*this).end;
                (*this).end = v.add(1);
                Self::emplace_at(this, v, UsesConstIterator::post_inc(&raw mut first, 0).deref());
            }
        } else {
            unimplemented!();
        }
        position
    }
}

pub const MIN_CAPACITY: usize = 2;

pub unsafe fn eq(lhs: *const ZoneVector<u16>, rhs: *const ZoneVector<u16>) -> bool {
    equal_with_last2::<*const u16, *const u16>(
        ZoneVector::<u16>::begin_const(lhs),
        ZoneVector::<u16>::end_const(lhs),
        ZoneVector::<u16>::begin_const(rhs),
        ZoneVector::<u16>::end_const(rhs),
    )
}

pub unsafe fn lt(lhs: *const ZoneVector<u16>, rhs: *const ZoneVector<u16>) -> bool {
    lexicographical_compare::<*const u16>(
        ZoneVector::<u16>::begin_const(lhs),
        ZoneVector::<u16>::end_const(lhs),
        ZoneVector::<u16>::begin_const(rhs),
        ZoneVector::<u16>::end_const(rhs),
    )
}

/// A wrapper subclass for std::deque to make it easy to construct one
/// that uses a zone allocator.
impl rt::Destroy for ZoneDeque<i32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneDeque<i32>) { ZoneDeque::<i32>::destroy::<128, 128>(this) }
}

impl rt::Destroy for ZoneDequePendingAssessment {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneDequePendingAssessment) { ZoneDequePendingAssessment::destroy::<32, 32>(this) }
}

impl rt::Destroy for ZoneDeque<usize> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneDeque<usize>) { ZoneDeque::<usize>::destroy::<64, 64>(this) }
}

impl rt::Destroy for ZoneDeque<Handle<ModuleInStateEvaluatedSourceTextModuleEvaluatingAsync>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneDeque<Handle<ModuleInStateEvaluatedSourceTextModuleEvaluatingAsync>>) {
        ZoneDeque::<Handle<ModuleInStateEvaluatedSourceTextModuleEvaluatingAsync>>::destroy::<64, 64>(this)
    }
}

impl rt::Destroy for ZoneDeque<*mut BasicBlock> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneDeque<*mut BasicBlock>) { ZoneDeque::<*mut BasicBlock>::destroy::<64, 64>(this) }
}

impl rt::Destroy for ZoneDeque<LoopStackEntry> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneDeque<LoopStackEntry>) { ZoneDeque::<LoopStackEntry>::destroy::<64, 64>(this) }
}

impl rt::Destroy for ZoneDeque<ExceptionHandler> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneDeque<ExceptionHandler>) { ZoneDeque::<ExceptionHandler>::destroy::<32, 32>(this) }
}

impl rt::Destroy for ZoneDeque<IteratorsStates> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneDeque<IteratorsStates>) { ZoneDeque::<IteratorsStates>::destroy::<12, 12>(this) }
}

impl rt::Destroy for ZoneDeque<DFSStackEntry> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneDeque<DFSStackEntry>) { ZoneDeque::<DFSStackEntry>::destroy::<9, 9>(this) }
}

impl rt::Destroy for ZoneDeque<EffectGraphReducerNodeState> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneDeque<EffectGraphReducerNodeState>) {
        ZoneDeque::<EffectGraphReducerNodeState>::destroy::<32, 32>(this)
    }
}

impl rt::Destroy for ZoneDeque<GraphReducerNodeState> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneDeque<GraphReducerNodeState>) {
        ZoneDeque::<GraphReducerNodeState>::destroy::<32, 32>(this)
    }
}

impl rt::Destroy for ZoneDeque<*mut node::Node> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneDeque<*mut node::Node>) { ZoneDeque::<*mut node::Node>::destroy::<64, 64>(this) }
}

impl rt::Destroy for ZoneDeque<RepresentationSelectorNodeState> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneDeque<RepresentationSelectorNodeState>) {
        ZoneDeque::<RepresentationSelectorNodeState>::destroy::<32, 32>(this)
    }
}

impl rt::Destroy for ZoneDeque<RpoNumber> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneDeque<RpoNumber>) { ZoneDeque::<RpoNumber>::destroy::<128, 128>(this) }
}

impl rt::Destroy for ZoneDeque<HandlerTableEntry> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneDeque<HandlerTableEntry>) {
        ZoneDeque::<HandlerTableEntry>::destroy::<64, 64>(this)
    }
}

impl ZoneLinkedList<BFEntry> {
    #[inline]
    pub unsafe fn destroy_bf_entry(this: *mut Self) { ListBFEntry::destroy_2(this as *mut ListBFEntry); }
}

/// A wrapper subclass for std::list to make it easy to construct one
/// that uses a zone allocator.
/// TODO(all): This should be renamed to ZoneList once we got rid of our own
/// home-grown ZoneList that actually is a ZoneVector.
impl rt::Destroy for ZoneLinkedList<u32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneLinkedList<u32>) { ZoneLinkedList::<u32>::destroy(this) }
}

/// A wrapper subclass for std::priority_queue to make it easy to construct one
/// that uses a zone allocator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZonePriorityQueue {
    pub base: PriorityQueueMaglevCallSiteInfo,
}

impl ZonePriorityQueue {
    /// Constructs an empty list.
    #[inline]
    pub unsafe fn construct(this: *mut Self, zone: *mut Zone) {
        PriorityQueueMaglevCallSiteInfo::construct(
            this as *mut PriorityQueueMaglevCallSiteInfo,
            &rt::zeroed!(MaglevCallSiteInfoCompare),
            &mut ZoneVector::<*mut MaglevCallSiteInfo>::new(zone),
        );
    }
}

/// A wrapper subclass for std::queue to make it easy to construct one
/// that uses a zone allocator.
impl rt::Destroy for ZoneQueuePendingAssessment {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneQueuePendingAssessment) { ZoneQueuePendingAssessment::destroy::<32, 32>(this) }
}

impl rt::Destroy for ZoneQueue<*mut BasicBlock> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneQueue<*mut BasicBlock>) { ZoneQueue::<*mut BasicBlock>::destroy::<64, 64>(this) }
}

impl rt::Destroy for ZoneQueue<*mut node::Node> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneQueue<*mut node::Node>) { ZoneQueue::<*mut node::Node>::destroy::<64, 64>(this) }
}

/// A wrapper subclass for std::stack to make it easy to construct one that uses
/// a zone allocator.
impl rt::Destroy for ZoneStack<Handle<ModuleInStateEvaluatedSourceTextModuleEvaluatingAsync>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneStack<Handle<ModuleInStateEvaluatedSourceTextModuleEvaluatingAsync>>) {
        ZoneStack::<Handle<ModuleInStateEvaluatedSourceTextModuleEvaluatingAsync>>::destroy::<64, 64>(this)
    }
}

impl rt::Destroy for ZoneStack<DFSStackEntry> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneStack<DFSStackEntry>) { ZoneStack::<DFSStackEntry>::destroy::<9, 9>(this) }
}

impl rt::Destroy for ZoneStack<*mut node::Node> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneStack<*mut node::Node>) { ZoneStack::<*mut node::Node>::destroy::<64, 64>(this) }
}

impl rt::Destroy for ZoneStack<RepresentationSelectorNodeState> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneStack<RepresentationSelectorNodeState>) {
        ZoneStack::<RepresentationSelectorNodeState>::destroy::<32, 32>(this)
    }
}

impl rt::Destroy for ZoneStack<RpoNumber> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneStack<RpoNumber>) { ZoneStack::<RpoNumber>::destroy::<128, 128>(this) }
}

impl ZoneSetBlock {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        SetBlock::construct_copy(this as *mut SetBlock, p1 as *const SetBlock);
    }
}

/// A wrapper subclass for std::set to make it easy to construct one that uses
/// a zone allocator.
impl rt::Destroy for ZoneSetBlock {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneSetBlock) { ZoneSetBlock::destroy(this) }
}

impl rt::Destroy for ZoneSetSourceTextModule {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneSetSourceTextModule) { ZoneSetSourceTextModule::destroy(this) }
}

impl rt::Destroy for ZoneSetNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneSetNode) { ZoneSetNode::destroy(this) }
}

impl rt::Destroy for ZoneSetRpoNumber {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneSetRpoNumber) { ZoneSetRpoNumber::destroy_2(this) }
}

impl rt::Destroy for ZoneSetStoreOp {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneSetStoreOp) { ZoneSetStoreOp::destroy(this) }
}

impl rt::Destroy for ZoneSet<*mut ValueNode> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneSet<*mut ValueNode>) { <ZoneSet<*mut ValueNode>>::destroy(this) }
}

/// A wrapper subclass for std::multiset to make it easy to construct one that
/// uses a zone allocator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneMultiset {
    pub base: MultisetLiveRange,
}

impl ZoneMultiset {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MultisetLiveRange::destroy(this as *mut MultisetLiveRange); }

    /// Constructs an empty multiset.
    #[inline]
    pub unsafe fn construct(this: *mut Self, zone: *mut Zone) {
        MultisetLiveRange::construct_with_comp(
            this as *mut MultisetLiveRange,
            rt::zeroed!(UnhandledLiveRangeOrdering),
            ZoneAllocator::<*mut LiveRange>::new(zone),
        );
    }
}

impl ZoneMapLess<i32, i32> {
    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        MapI32I32PairZoneAllocator::construct_move(
            this as *mut MapI32I32PairZoneAllocator,
            p1 as *mut MapI32I32PairZoneAllocator,
        );
    }
}

/// A wrapper subclass for std::map to make it easy to construct one that uses
/// a zone allocator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneMapNodePtrPersistentMapNodeFieldOrElementValue {
    pub base: MapNodePtrPersistentMapNodeFieldOrElementValue,
}

impl ZoneMap<*mut ValueNode, BoundsCheckInfo> {
    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        MapBoundsCheckInfo::construct_move(this as *mut MapBoundsCheckInfo, p1 as *mut MapBoundsCheckInfo);
    }
}

impl rt::Destroy for ZoneMapLess<u32, MovableLabel> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneMapLess<u32, MovableLabel>) { ZoneMapLess::<u32, MovableLabel>::destroy(this) }
}

impl ZoneUnorderedMapNodePtrValueNode {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        UnorderedMapNodePtrValueNode::construct_copy(
            this as *mut UnorderedMapNodePtrValueNode,
            p1 as *const UnorderedMapNodePtrValueNode,
        );
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        UnorderedMapNodePtrValueNode::construct_move(
            this as *mut UnorderedMapNodePtrValueNode,
            p1 as *mut UnorderedMapNodePtrValueNode,
        );
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *const Self) -> *mut Self {
        UnorderedMapNodePtrValueNode::assign(
            this as *mut UnorderedMapNodePtrValueNode,
            p1 as *const UnorderedMapNodePtrValueNode,
        );
        this
    }
}

/// A wrapper subclass for std::unordered_map to make it easy to construct one
/// that uses a zone allocator.
impl rt::Destroy for ZoneUnorderedMapCharacterRange {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneUnorderedMapCharacterRange) { ZoneUnorderedMapCharacterRange::destroy(this) }
}

/// A wrapper subclass for std::multimap to make it easy to construct one that
/// uses a zone allocator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneMultimap {
    pub base: MultimapSourceTextModuleDescriptorEntry,
}

impl ZoneMultimap {
    /// Constructs an empty multimap.
    #[inline]
    pub unsafe fn construct(this: *mut Self, zone: *mut Zone) {
        MultimapSourceTextModuleDescriptorEntry::construct_with_comp(
            this as *mut MultimapSourceTextModuleDescriptorEntry,
            rt::zeroed!(AstRawStringComparer),
            ZoneAllocatorAstRawStringPtrPairSourceTextModuleDescriptorEntry_2::new(zone),
        );
    }
}

impl SmallZoneVector<ShuffleWindow, 8> {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        SmallVectorZoneAllocator::<ShuffleWindow, 8>::construct_copy(
            this as *mut SmallVectorZoneAllocator<ShuffleWindow, 8>,
            p1 as *const SmallVectorZoneAllocator<ShuffleWindow, 8>,
        );
    }
}

impl SmallZoneVector<LiftoffVarState, 16> {
    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *const Self) -> *mut Self {
        SmallVectorZoneAllocator::<LiftoffVarState, 16>::assign(
            this as *mut SmallVectorZoneAllocator<LiftoffVarState, 16>,
            p1 as *const SmallVectorZoneAllocator<LiftoffVarState, 16>,
        );
        this
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self {
        SmallVectorZoneAllocator::<LiftoffVarState, 16>::assign_move(
            this as *mut SmallVectorZoneAllocator<LiftoffVarState, 16>,
            p1 as *mut SmallVectorZoneAllocator<LiftoffVarState, 16>,
        );
        this
    }
}

impl ZoneAbslFlatHashMapBlockIndex {
    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        Self {
            base: FlatHashMapBlockIndex::new_move::<false, (), ()>(p1 as *mut FlatHashMapBlockIndex),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self {
        FlatHashMapBlockIndex::assign_move(this as *mut FlatHashMapBlockIndex, p1 as *mut FlatHashMapBlockIndex);
        this
    }
}

impl ZoneAbslFlatHashMapElidedStringPart {
    #[inline]
    pub unsafe fn destroy_string(this: *mut Self) {
        FlatHashMapElidedStringPart::destroy_string(this as *mut FlatHashMapElidedStringPart);
    }
}

/// A wrapper subclass for absl::flat_hash_set to make it easy to construct one
/// that uses a zone allocator. If you want to use a user-defined type as key
/// (K), you'll need to define a AbslHashValue function for it (see
/// https://abseil.io/docs/cpp/guides/hash).
impl rt::Destroy for ZoneAbslFlatHashSetValueNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneAbslFlatHashSetValueNode) { ZoneAbslFlatHashSetValueNode::destroy(this) }
}
