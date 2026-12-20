// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/zone/zone-allocator.h

use crate::include::v8_maybe::NewWithZone;
use crate::lib::forward_list::__forward_list_node;
use crate::lib::hash_table::__hash_node;
use crate::lib::tree::__tree_node;
use crate::lib::utility::pair;
use crate::src::ast::ast_value_factory::AstRawString;
use crate::src::base::doubly_threaded_list::DoublyThreadedList;
use crate::src::base::growing_circular_queue::{Allocate, Deallocate};
use crate::src::compiler::backend::instruction::{InstructionOperand, ParallelMove};
use crate::src::compiler::branch_elimination::BranchCondition;
use crate::src::compiler::csa_load_elimination::CsaLoadEliminationFieldInfo;
use crate::src::compiler::node::Node;
use crate::src::compiler::persistent_map::PersistentMap;
use crate::src::compiler::schedule::BasicBlock;
use crate::src::compiler::turboshaft::wasm_load_elimination_reducer;
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::compiler::turboshaft::late_load_elimination_reducer::{MapMaskAndOr, OffsetListTraits};
use crate::src::compiler::turboshaft::operations::StoreOp;
use crate::src::compiler::turboshaft::snapshot_table::{
    MaybeSnapshot, NoKeyData, SnapshotTableKey, SnapshotTableKeyOpIndex, SnapshotTableKeyOpIndex_2,
    SnapshotTableKeyStoreObservability, SnapshotTableSnapshot,
};
use crate::src::compiler::turboshaft::wasm_revec_reducer::StoreLoadInfo;
use crate::src::compiler::wasm_gc_operator_reducer::NodeWithType;
use crate::src::compiler::wasm_load_elimination::FieldOrElementValue;
use crate::src::handles::handles::Handle;
use crate::src::interpreter::bytecode_register::Register;
use crate::src::maglev::maglev_basic_block;
use crate::src::maglev::maglev_ir::{DeoptFrame, InlinedAllocation, NodeBase, Phi, ValueNode};
use crate::src::maglev::turbolev_escape_analysis::ObjectField;
use crate::src::objects::module::{InState, InState2, Module, ModuleStatus};
use crate::src::objects::objects::Object;
use crate::src::objects::source_text_module::SourceTextModule;
use crate::src::objects::string::String;
use crate::src::objects::tagged::Tagged;
use crate::src::parsing::scanner::ScannerLocation;
use crate::src::wasm::value_type::ValueType;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{SmallZoneVector, ZoneMap};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::New;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneAllocator<T> {
    pub zone: *mut Zone,
    pub _of: std::marker::PhantomData<T>,
}

pub type ZoneBoolAllocator = ZoneAllocator<bool>;

pub type ZoneIntAllocator = ZoneAllocator<i32>;

pub type ZoneAllocatorSourceTextModuleForwardListNodeEvaluating =
    ZoneAllocator<__forward_list_node<Handle<InState<SourceTextModule, { ModuleStatus::Evaluating as i32 }>>>>;

pub type ZoneAllocatorSourceTextModuleForwardListNodeLinking =
    ZoneAllocator<__forward_list_node<Handle<InState<SourceTextModule, { ModuleStatus::Linking as i32 }>>>>;

pub type ZoneAllocatorModule = ZoneAllocator<__hash_node<Handle<Module>, Handle<Module>>>;

pub type ZoneAllocatorStringHashNode = ZoneAllocator<__hash_node<Handle<String>, Handle<String>>>;

pub type ZoneAllocatorSourceTextModuleHashNode =
    ZoneAllocator<__hash_node<Tagged<SourceTextModule>, Tagged<SourceTextModule>>>;

pub type ZoneAllocatorSourceTextModuleTreeNode =
    ZoneAllocator<__tree_node<Handle<SourceTextModule>, Handle<SourceTextModule>>>;

pub type ZoneAllocatorStoreOp = ZoneAllocator<__tree_node<StoreLoadInfo<StoreOp>, StoreLoadInfo<StoreOp>>>;

pub type ZoneAllocatorI32OpIndex =
    ZoneAllocator<pair<i32, DoublyThreadedList<SnapshotTableKeyOpIndex, OffsetListTraits>>>;

pub type ZoneAllocatorI32OpIndex_2 = ZoneAllocator<
    pair<i32, DoublyThreadedList<SnapshotTableKeyOpIndex_2, wasm_load_elimination_reducer::OffsetListTraits>>,
>;

pub type ZoneAllocatorI32I32 = ZoneAllocator<pair<i32, *mut ZoneMap<i32, *mut BasicBlock>>>;

pub type ZoneAllocatorI32Node = ZoneAllocator<pair<i32, PersistentMap<*mut Node, FieldOrElementValue>>>;

pub type ZoneAllocatorI32ValueNode = ZoneAllocator<pair<i32, SnapshotTableKey<*const ValueNode, NoKeyData>>>;

pub type ZoneAllocatorI32Pair = ZoneAllocator<pair<pair<i32, i8>, *mut Node>>;

pub type ZoneAllocatorIsize = ZoneAllocator<pair<pair<isize, i8>, *mut Node>>;

pub type ZoneAllocatorNodePairBranchCondition = ZoneAllocator<pair<pair<*mut Node, usize>, BranchCondition>>;

pub type ZoneAllocatorNodePairNodeWithType = ZoneAllocator<pair<pair<*mut Node, usize>, NodeWithType>>;

pub type ZoneAllocatorParallelMove =
    ZoneAllocator<pair<pair<*mut ParallelMove, InstructionOperand>, InstructionOperand>>;

pub type ZoneAllocatorOpIndexPair = ZoneAllocator<pair<pair<OpIndex, i32>, SnapshotTableKeyStoreObservability>>;

pub type ZoneAllocatorU32 = ZoneAllocator<pair<u32, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>>;

pub type ZoneAllocatorAstRawString =
    ZoneAllocator<pair<*const AstRawString, pair<*const AstRawString, ScannerLocation>>>;

pub type ZoneAllocatorStringPair = ZoneAllocator<pair<Handle<String>, Handle<Object>>>;

pub type ZoneAllocatorOpIndexBool = ZoneAllocator<pair<OpIndex, SnapshotTableKey<bool, NoKeyData>>>;

pub type ZoneAllocatorOpIndexMapMaskAndOr = ZoneAllocator<pair<OpIndex, SnapshotTableKey<MapMaskAndOr, NoKeyData>>>;

pub type ZoneAllocatorOpIndexValueType = ZoneAllocator<pair<OpIndex, SnapshotTableKey<ValueType, NoKeyData>>>;

pub type ZoneAllocatorNodeFieldInfo =
    ZoneAllocator<pair<*mut Node, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>>;

pub type ZoneAllocatorNodeFieldOrElementValue =
    ZoneAllocator<pair<*mut Node, PersistentMap<*mut Node, FieldOrElementValue>>>;

pub type ZoneAllocatorBasicBlock =
    ZoneAllocator<pair<*mut maglev_basic_block::BasicBlock, MaybeSnapshot<*mut ValueNode, ObjectField>>>;

pub type ZoneAllocatorDeoptFrame = ZoneAllocator<pair<*mut DeoptFrame, pair<Register, i32>>>;

pub type ZoneAllocatorInlinedAllocation =
    ZoneAllocator<pair<*mut InlinedAllocation, SmallZoneVector<*mut InlinedAllocation, 2>>>;

pub type ZoneAllocatorNodeBase = ZoneAllocator<pair<*mut NodeBase, SnapshotTableSnapshot<*mut ValueNode, ObjectField>>>;

pub type ZoneAllocatorPhi = ZoneAllocator<pair<*mut Phi, SnapshotTableKey<*mut ValueNode, NoKeyData>>>;

pub type ZoneAllocatorSourceTextModulePtr = ZoneAllocator<
    *mut Handle<
        InState2<SourceTextModule, { ModuleStatus::EvaluatingAsync as i32 }, { ModuleStatus::Evaluated as i32 }>,
    >,
>;

pub type ZoneAllocatorSourceTextModuleHandle = ZoneAllocator<
    Handle<InState2<SourceTextModule, { ModuleStatus::EvaluatingAsync as i32 }, { ModuleStatus::Evaluated as i32 }>>,
>;

impl<T: Copy> ZoneAllocator<T> {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { zone, _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn from_other<U: Copy>(other: ZoneAllocator<U>) -> Self { Self::new(other.zone()) }

    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut T { Zone::allocate_array::<T>((*this).zone, length) }

    #[inline]
    pub unsafe fn eq(self, other: Self) -> bool { self.zone == other.zone }

    #[inline]
    pub unsafe fn zone(self) -> *mut Zone { self.zone }
}

impl ZoneBoolAllocator {
    #[inline]
    pub unsafe fn allocate_bool(this: *mut Self, length: usize) -> *mut bool {
        Zone::allocate_array_2::<bool>((*this).zone, length)
    }
}

impl<T: Copy> NewWithZone<*mut Zone, (), false, (), (), false> for ZoneAllocator<T> {
    #[inline(always)]
    unsafe fn new(zone: *mut Zone) -> Self { ZoneAllocator::<T>::new(zone) }
}

impl<U: Copy, T: Copy> New<ZoneAllocator<U>, U> for ZoneAllocator<T> {
    #[inline(always)]
    unsafe fn new(other: ZoneAllocator<U>) -> Self { ZoneAllocator::<T>::from_other::<U>(other) }
}

impl<T: Copy> Allocate<T> for ZoneAllocator<T> {
    #[inline(always)]
    unsafe fn allocate(this: *mut Self, length: usize) -> *mut T { ZoneAllocator::<T>::allocate(this, length) }
}

/// A recycling zone allocator maintains a free list of deallocated chunks
/// to reuse on subsequent allocations. The free list management is purposely
/// very simple and works best for data-structures which regularly allocate and
/// free blocks of similar sized memory (such as std::deque).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecyclingZoneAllocator<T> {
    pub base: ZoneAllocator<T>,
    pub free_list: *mut FreeBlock<T>,
    pub _of: std::marker::PhantomData<T>,
}

pub type RecyclingZoneAllocatorPtr = RecyclingZoneAllocator<
    *mut Handle<
        InState2<SourceTextModule, { ModuleStatus::EvaluatingAsync as i32 }, { ModuleStatus::Evaluated as i32 }>,
    >,
>;

pub type RecyclingZoneAllocator_2 = RecyclingZoneAllocator<
    Handle<InState2<SourceTextModule, { ModuleStatus::EvaluatingAsync as i32 }, { ModuleStatus::Evaluated as i32 }>>,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FreeBlock<T> {
    pub next: *mut FreeBlock<T>,
    pub size: usize,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> RecyclingZoneAllocator<T> {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        Self {
            base: ZoneAllocator::<T>::new(zone),
            free_list: std::ptr::null_mut::<FreeBlock<T>>(),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn from_recycling_zone_allocator<U: Copy>(other: RecyclingZoneAllocator<U>) -> Self {
        Self {
            base: ZoneAllocator::<T>::from_other::<U>(other.base),
            free_list: std::ptr::null_mut::<FreeBlock<T>>(),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn allocate(this: *mut Self, n: usize) -> *mut T {
        // Only check top block in free list, since this will be equal to or larger
        // than the other blocks in the free list.
        if !(*this).free_list.is_null() && (*(*this).free_list).size >= n {
            let return_val = (*this).free_list as *mut T;
            (*this).free_list = (*(*this).free_list).next;
            return return_val;
        }
        ZoneAllocator::<T>::allocate(this as *mut ZoneAllocator<T>, n)
    }

    #[inline]
    pub unsafe fn deallocate(this: *mut Self, p: *mut T, n: usize) {
        if size_of::<T>().wrapping_mul(n) < size_of::<FreeBlock<T>>() {
            return;
        }
        // Only add block to free_list if it is equal or larger than previous block
        // so that allocation stays O(1) only having to look at the top block.
        if (*this).free_list.is_null() || (*(*this).free_list).size <= n {
            // Store the free-list within the block being deallocated.
            let new_free_block = p as *mut FreeBlock<T>;
            (*new_free_block).size = n;
            (*new_free_block).next = (*this).free_list;
            (*this).free_list = new_free_block;
        }
    }
}

impl<T: Copy> NewWithZone<*mut Zone, (), false, (), (), false> for RecyclingZoneAllocator<T> {
    #[inline(always)]
    unsafe fn new(zone: *mut Zone) -> Self { RecyclingZoneAllocator::<T>::new(zone) }
}

impl<U: Copy, T: Copy> New<RecyclingZoneAllocator<U>, U> for RecyclingZoneAllocator<T> {
    #[inline(always)]
    unsafe fn new(other: RecyclingZoneAllocator<U>) -> Self {
        RecyclingZoneAllocator::<T>::from_recycling_zone_allocator::<U>(other)
    }
}

impl<T: Copy> Allocate<T> for RecyclingZoneAllocator<T> {
    #[inline(always)]
    unsafe fn allocate(this: *mut Self, n: usize) -> *mut T { RecyclingZoneAllocator::<T>::allocate(this, n) }
}

impl<T: Copy> Deallocate<T> for RecyclingZoneAllocator<T> {
    #[inline(always)]
    unsafe fn deallocate(this: *mut Self, p: *mut T, n: usize) { RecyclingZoneAllocator::<T>::deallocate(this, p, n) }
}

pub type FreeBlockPtr = FreeBlock<
    *mut Handle<
        InState2<SourceTextModule, { ModuleStatus::EvaluatingAsync as i32 }, { ModuleStatus::Evaluated as i32 }>,
    >,
>;

pub type FreeBlock_2 = FreeBlock<
    Handle<InState2<SourceTextModule, { ModuleStatus::EvaluatingAsync as i32 }, { ModuleStatus::Evaluated as i32 }>>,
>;
