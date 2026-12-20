// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/small-vector.h

use crate::include::v8_maybe;
use crate::include::v8_maybe::{Destroy, NewWithZone};
use crate::lib::iterator;
use crate::lib::absl::types::internal::span::Data;
use crate::lib::algorithm::{
    CopyTrivialImpl, Rewrap, UnwrapRange, __unwrap_iter_impl, copy, copy_4, fill_n, move_, move_backward,
};
use crate::lib::bit::bit_ceil;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{
    PushBack, Rbegin, Rbegin_2, Rend, Rend_2, __wrap_iter, distance, make_reverse_iterator, reverse_iterator,
};
use crate::lib::memory::{
    Construct_2, allocator, destroy, uninitialized_copy, uninitialized_default_construct, uninitialized_fill,
    uninitialized_move, uninitialized_move_2,
};
use crate::lib::span::span;
use crate::lib::stack::Back;
use crate::lib::utility::pair;
use crate::src::base::address_region::AddressRegion;
use crate::src::base::logging::{OOMType, fatal_oom};
use crate::src::common::globals::BranchHint;
use crate::src::compiler::graph_assembler::Index;
use crate::src::handles::handles::{DirectHandle, DirectHandleUnchecked, Handle};
use crate::src::heap::memory_pool::ConstructMove;
use crate::src::maglev::maglev_known_node_aspects;
use crate::src::maglev::maglev_kna_map::{LeafNode, LeafNode_2, TreeNodeBase};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_mutation_helpers::Size;
#[cfg(feature = "unittests")]
use crate::lib::algorithm::copy_i32;
#[cfg(feature = "unittests")]
use crate::test_::unittests::base::small_vector_unittest::Construct;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::base::small_vector_unittest::NonTrivial;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::{algorithm, memory};
#[cfg(feature = "unittests")]
use crate::test_::unittests::maglev::maglev_kna_map_unittest::{MockAvailableExpression, MockNodeInfo};
#[cfg(feature = "v8")]
use crate::include::v8_isolate::UseCounterFeature;
#[cfg(feature = "v8")]
use crate::src::base::memcopy::mem_copy;
#[cfg(feature = "v8")]
use crate::src::base::vector::ConstVector;
#[cfg(feature = "v8")]
use crate::src::compiler::backend::instruction_scheduler::ScheduleGraphNode;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::graph::Block;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::index::{OpIndex, Simd128, V};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::operations::SwitchOpCase;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::wasm_shuffle_reducer::DotCandidate;
#[cfg(feature = "v8")]
use crate::src::copies::base::small_vector::{INLINE_SIZE_1, INLINE_SIZE_16, INLINE_SIZE_32, INLINE_SIZE_4, INLINE_SIZE_8};
#[cfg(feature = "v8")]
use crate::src::copies::lib::tuple::TupleValueNode;
#[cfg(feature = "v8")]
use crate::src::deoptimizer::translated_state::TranslatedValue;
#[cfg(feature = "v8")]
use crate::src::heap::mark_compact::ParallelItem;
#[cfg(feature = "v8")]
use crate::src::json::json_parser::{JsonProperty, JsonString};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_basic_block::BasicBlock;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_code_generator::ExceptionHandlerTrampolineBuilderMove;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_ir::ValueNode;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_regalloc_node_info::ValueLocation;
#[cfg(feature = "v8")]
use crate::src::objects::fixed_array::FixedArray;
#[cfg(feature = "v8")]
use crate::src::objects::fixed_primitive_array::FixedDoubleArray;
#[cfg(feature = "v8")]
use crate::src::objects::heap_number::HeapNumber;
#[cfg(feature = "v8")]
use crate::src::objects::objects::Object;
#[cfg(feature = "v8")]
use crate::src::objects::oddball::Undefined;
#[cfg(feature = "v8")]
use crate::src::objects::smi::Smi;
#[cfg(feature = "v8")]
use crate::src::objects::union::{Union, Union3};
#[cfg(feature = "v8")]
use crate::src::parsing::func_name_inferrer::FuncNameInferrerName;
#[cfg(feature = "v8")]
use crate::src::regexp::regexp_ast::{Interval, Tree};
#[cfg(feature = "v8")]
use crate::src::wasm::baseline::liftoff_varstate::LiftoffVarState;
#[cfg(feature = "v8")]
use crate::src::wasm::function_body_decoder_impl::DecodedLocalEntry;
#[cfg(feature = "v8")]
use crate::src::wasm::value_type::{ValueKind, ValueType};
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_module::CallTarget;
#[cfg(feature = "v8")]
use crate::src::zone::zone_allocator::ZoneAllocator;
#[cfg(feature = "v8")]
use crate::test_::unittests::base::small_vector_unittest;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::algorithm::{copy_3, fill_n_ptr, move__2, move_backward_2, move_backward_3};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::iterator::{begin_initializer_list, distance_2, end_initializer_list};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::memory::destroy_n;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::copies::base::small_vector::INLINE_SIZE_10;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::test_::unittests::base::small_vector_unittest::ImplicitLifetimeNonTrivialConstructor;

/// Minimal SmallVector implementation. Uses inline storage first, switches to
/// dynamic storage when it overflows.
/// The alignment is necessary for 32-bit MSVC: When passing SmallVector by
/// value, it ends up being 4-byte aligned only (and so does `inline_storage`),
/// unless we specify alignment here.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector<T, const SIZE: usize, U = rt::Room<T>> {
    // Invariants:
    // 1. The elements in the range between `begin_` (included) and `end_` (not
    //    included) will be initialized at all times.
    // 2. All other elements outside the range, both in the inline storage and in
    //    the dynamic storage (if it exists), will be uninitialized at all times.
    pub begin: *mut T,
    pub end: *mut T,
    pub end_of_storage: *mut T,
    pub inline_storage: [U; SIZE],
}

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVectorZoneAllocator<T, const SIZE: usize> {
    pub allocator: ZoneAllocator<T>,
    // Invariants:
    // 1. The elements in the range between `begin_` (included) and `end_` (not
    //    included) will be initialized at all times.
    // 2. All other elements outside the range, both in the inline storage and in
    //    the dynamic storage (if it exists), will be uninitialized at all times.
    pub begin: *mut T,
    pub end: *mut T,
    pub end_of_storage: *mut T,
    pub inline_storage: [rt::Room<T>; SIZE],
}

#[cfg(feature = "v8")]
pub type ParallelItemList = SmallVector<*mut ParallelItem, 4>;

#[cfg(feature = "v8")]
pub type SmallVectorFixedArray = SmallVector<V<Union<FixedArray, FixedDoubleArray>>, 2>;

#[cfg(feature = "v8")]
pub type SmallVectorHeapNumber = SmallVector<V<Union<HeapNumber, Undefined>>, 2>;

#[cfg(feature = "v8")]
pub type SmallVectorSmi = SmallVector<V<Union3<Smi, HeapNumber, Undefined>>, 2>;

pub type SmallVectorLeafNode = SmallVector<*mut LeafNode_2<i32, i32, 4>, 64>;

pub type SmallVectorTreeNodeBase = SmallVector<*mut TreeNodeBase<i32, i32, 4>, 64>;

#[cfg(feature = "unittests")]
pub type SmallVectorLeafNode_2 = SmallVector<*mut LeafNode_2<i32, MockNodeInfo, 4>, 64>;

#[cfg(feature = "unittests")]
pub type SmallVectorTreeNodeBase_2 = SmallVector<*mut TreeNodeBase<i32, MockNodeInfo, 4>, 64>;

#[cfg(feature = "v8")]
pub type SmallVectorLeafNode_3 = SmallVector<*mut LeafNode<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>, 64>;

#[cfg(feature = "v8")]
pub type SmallVectorTreeNodeBase_3 =
    SmallVector<*mut TreeNodeBase<pair<*mut ValueNode, *mut ValueNode>, *mut ValueNode>, 64>;

#[cfg(feature = "unittests")]
pub type SmallVectorLeafNode_4 = SmallVector<*mut LeafNode_2<u32, MockAvailableExpression, 4>, 64>;

#[cfg(feature = "unittests")]
pub type SmallVectorTreeNodeBase_4 = SmallVector<*mut TreeNodeBase<u32, MockAvailableExpression, 4>, 64>;

#[cfg(feature = "v8")]
pub type CallTargetVector = SmallVector<CallTarget, 4>;

impl<T: Copy, const SIZE: usize, U: Copy> SmallVector<T, SIZE, U> {
    #[inline]
    pub unsafe fn construct<const N: usize>(this: *mut Self) {
        (*this).begin = Self::inline_storage_begin_mut(this);
        (*this).end = (*this).begin;
        (*this).end_of_storage = (*this).begin.add(N);
    }

    /// Constructs a SmallVector with `size` elements. These elements will be
    /// default-initialized(!), differently to e.g. `std::vector`. If
    /// value-initialization is desired, use the constructor overload with an
    /// explicit `initial_value` instead.
    #[inline(always)]
    pub unsafe fn construct_with_size<const N: usize>(this: *mut Self, size: usize, allocator: allocator<T>)
    where
        Self: Resize,
    {
        (*this).begin = Self::inline_storage_begin_mut(this);
        (*this).end = (*this).begin;
        (*this).end_of_storage = (*this).begin.add(N);
        <Self as Resize>::resize(this, size);
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn construct_with_init<const N: usize>(
        this: *mut Self,
        init: initializer_list<T>,
        allocator: allocator<T>,
    ) {
        (*this).begin = Self::inline_storage_begin_mut(this);
        (*this).end = (*this).begin;
        (*this).end_of_storage = (*this).begin.add(N);
        if init.size() > Self::capacity(this) {
            Self::grow_with_min_capacity(this, init.size());
        }
        uninitialized_move::<*const T, T>(init.begin(), init.end(), (*this).begin);
        (*this).end = (*this).begin.add(init.size());
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Self::free_storage(this); }

    #[inline]
    pub unsafe fn destroy_2(this: *mut Self)
    where
        T: Destroy<(), (), (), 0, 0, 0>,
    {
        Self::free_storage_2(this);
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, other: *const Self) -> *mut Self {
        if this as *const Self == other {
            return this;
        }
        let other_size = Self::size(other);
        if Self::capacity(this) < other_size {
            // Create large-enough heap-allocated storage.
            Self::free_storage(this);
            (*this).begin = Self::allocate_dynamic_storage(this, other_size);
            (*this).end_of_storage = (*this).begin.add(other_size);
            uninitialized_copy::<*mut T, T>((*other).begin, (*other).end, (*this).begin);
        } else {
            copy::<*mut T, *mut T, *mut T>((*other).begin, (*other).end, (*this).begin);
        }
        (*this).end = (*this).begin.add(other_size);
        this
    }

    #[inline]
    pub unsafe fn begin_mut(this: *mut Self) -> *mut T { (*this).begin }

    #[inline]
    pub unsafe fn end_mut(this: *mut Self) -> *mut T { (*this).end }

    #[inline]
    pub unsafe fn rbegin_mut(this: *mut Self) -> reverse_iterator<*mut T> {
        make_reverse_iterator::<*mut T>((*this).end)
    }

    #[inline]
    pub unsafe fn rend_mut(this: *mut Self) -> reverse_iterator<*mut T> {
        make_reverse_iterator::<*mut T>((*this).begin)
    }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end, (*this).begin) as usize }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).end == (*this).begin }

    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { rt::ptr_diff((*this).end_of_storage, (*this).begin) as usize }

    #[inline]
    pub unsafe fn front(this: *mut Self) -> *mut T { (*this).begin.add(0) }

    #[inline]
    pub unsafe fn back_mut(this: *mut Self) -> *mut T { (*this).end.offset(-1) }

    #[inline]
    pub unsafe fn at_mut(this: *mut Self, index: usize) -> *mut T { (*this).begin.add(index) }

    #[inline]
    pub unsafe fn index_mut(this: *mut Self, index: usize) -> *mut T { (*this).begin.add(index) }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn emplace_back(this: *mut Self, args: *mut T) {
        if (*this).end == (*this).end_of_storage {
            Self::grow_and_emplace_back_4(this, args);
            return;
        }
        Self::emplace_back_unchecked(this, args);
    }

    #[inline]
    pub unsafe fn emplace_back_4<V: Copy, Args0: Copy>(this: *mut Self, args: *mut V)
    where
        Self: GrowAndEmplaceBack<V, Args0>,
        T: New<V>,
    {
        if (*this).end == (*this).end_of_storage {
            <Self as GrowAndEmplaceBack<V, Args0>>::grow_and_emplace_back(this, args);
            return;
        }
        Self::emplace_back_unchecked_3::<V>(this, args);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: T) {
        if (*this).end == (*this).end_of_storage {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked(this, &raw mut x);
    }

    #[inline]
    pub unsafe fn pop_back(this: *mut Self, count: usize) {
        (*this).end = (*this).end.offset((count as isize).wrapping_neg());
    }

    #[inline]
    pub unsafe fn insert(this: *mut Self, pos: *mut T, value: *const T) -> *mut T
    where
        Self: Resize,
    {
        Self::insert_usize(this, pos, 1, value)
    }

    #[inline]
    pub unsafe fn insert_usize(this: *mut Self, mut pos: *mut T, count: usize, value: *const T) -> *mut T
    where
        Self: Resize,
    {
        let offset = rt::ptr_diff(pos, (*this).begin) as usize;
        let old_size = Self::size(this);
        <Self as Resize>::resize(this, old_size.wrapping_add(count));
        pos = (*this).begin.add(offset);
        let old_end = (*this).begin.add(old_size);
        move_backward::<*mut T>(pos, old_end, (*this).end);
        fill_n::<*mut T, usize, T>(pos, count, value);
        pos
    }

    #[inline]
    pub unsafe fn insert_with_end<It: Copy, V: Copy>(this: *mut Self, mut pos: *mut T, begin: It, end: It) -> *mut T
    where
        It: Distance + UnwrapRange<V>,
        Self: Resize,
        V: CopyTrivialImpl<T>,
        __unwrap_iter_impl<It>: Rewrap<It, V>,
    {
        let offset = rt::ptr_diff(pos, (*this).begin) as usize;
        let count = <It as Distance>::distance(begin, end) as usize;
        let old_size = Self::size(this);
        <Self as Resize>::resize(this, old_size.wrapping_add(count));
        pos = (*this).begin.add(offset);
        let old_end = (*this).begin.add(old_size);
        move_backward::<*mut T>(pos, old_end, (*this).end);
        copy::<It, *mut T, V>(begin, end, pos);
        pos
    }

    /// Resizes the SmallVector to the provided `new_size`. If `new_size` is larger
    /// than the current size, the new elements will be default-initialized.
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn resize_2(this: *mut Self, new_size: usize)
    where
        T: v8_maybe::New,
    {
        if new_size > Self::capacity(this) {
            Self::grow_with_min_capacity(this, new_size);
        }
        let new_end = (*this).begin.add(new_size);
        if new_end > (*this).end {
            uninitialized_default_construct::<T>((*this).end, new_end);
        }
        (*this).end = new_end;
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn resize(this: *mut Self, new_size: usize) {
        if new_size > Self::capacity(this) {
            Self::grow_with_min_capacity(this, new_size);
        }
        let new_end = (*this).begin.add(new_size);
        (*this).end = new_end;
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn resize_with_initial_value(this: *mut Self, new_size: usize, initial_value: *const T) {
        if new_size > Self::capacity(this) {
            Self::grow_with_min_capacity(this, new_size);
        }
        let new_end = (*this).begin.add(new_size);
        if new_end > (*this).end {
            uninitialized_fill::<T>((*this).end, new_end, initial_value);
        }
        (*this).end = new_end;
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn reserve(this: *mut Self, new_capacity: usize) {
        if new_capacity > Self::capacity(this) {
            Self::grow_with_min_capacity(this, new_capacity);
        }
    }

    /// Clear without reverting back to inline storage.
    #[inline]
    pub unsafe fn clear(this: *mut Self) { (*this).end = (*this).begin; }

    #[inline]
    pub unsafe fn clear_2(this: *mut Self)
    where
        T: Destroy<(), (), (), 0, 0, 0>,
    {
        destroy::<T>((*this).begin, (*this).end);
        (*this).end = (*this).begin;
    }

    /// Grows the backing store by a factor of two. Returns the new end of the used
    /// storage (this reduces binary size).
    #[cfg(feature = "v8")]
    #[inline(never)]
    pub unsafe fn grow_2(this: *mut Self)
    where
        T: NewWithZone<*mut T, (), false, (), (), false> + Destroy<(), (), (), 0, 0, 0>,
    {
        Self::grow_with_min_capacity_usize(this, 0);
    }

    #[cfg(feature = "v8")]
    #[inline(never)]
    pub unsafe fn grow(this: *mut Self) { Self::grow_with_min_capacity(this, 0); }

    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_move(this: *mut Self, args: *mut T)
    where
        T: NewWithZone<*mut T, (), false, (), (), false>,
    {
        let storage = (*this).end as *mut rt::c_void;
        (*this).end = (*this).end.add(1);
        rt::new_at(storage as *mut T, <T as NewWithZone<*mut T, (), false, (), (), false>>::new(args));
    }

    #[inline(always)]
    pub unsafe fn emplace_back_unchecked(this: *mut Self, args: *mut T) {
        let storage = (*this).end as *mut rt::c_void;
        (*this).end = (*this).end.add(1);
        rt::new_at(storage as *mut T, *args);
    }

    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_3<V: Copy>(this: *mut Self, args: *mut V)
    where
        T: New<V>,
    {
        let storage = (*this).end as *mut rt::c_void;
        (*this).end = (*this).end.add(1);
        rt::new_at(storage as *mut T, <T as New<V>>::new(*args));
    }

    #[cfg(feature = "v8")]
    #[inline(never)]
    pub unsafe fn grow_and_emplace_back_4(this: *mut Self, args: *mut T) {
        Self::grow(this);
        Self::emplace_back_unchecked(this, args);
    }

    #[cfg(feature = "v8")]
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: T) {
        Self::grow(this);
        Self::emplace_back_unchecked(this, &raw mut x);
    }

    /// Grows the backing store by a factor of two, and at least to {min_capacity}.
    #[cfg(feature = "v8")]
    #[inline(never)]
    pub unsafe fn grow_with_min_capacity(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end, (*this).begin) as usize;
        let new_capacity = bit_ceil::<usize>(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::allocate_dynamic_storage(this, new_capacity);
        if new_storage.is_null() {
            fatal_oom(OOMType::Process, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move::<*mut T, T>((*this).begin, (*this).end, new_storage);
        Self::free_storage(this);
        (*this).begin = new_storage;
        (*this).end = new_storage.add(in_use);
        (*this).end_of_storage = new_storage.add(new_capacity);
    }

    #[cfg(feature = "v8")]
    #[inline(never)]
    pub unsafe fn grow_with_min_capacity_usize(this: *mut Self, min_capacity: usize)
    where
        T: NewWithZone<*mut T, (), false, (), (), false> + Destroy<(), (), (), 0, 0, 0>,
    {
        let in_use = rt::ptr_diff((*this).end, (*this).begin) as usize;
        let new_capacity = bit_ceil::<usize>(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::allocate_dynamic_storage(this, new_capacity);
        if new_storage.is_null() {
            fatal_oom(OOMType::Process, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_2::<T>((*this).begin, (*this).end, new_storage);
        Self::free_storage_2(this);
        (*this).begin = new_storage;
        (*this).end = new_storage.add(in_use);
        (*this).end_of_storage = new_storage.add(new_capacity);
    }

    #[inline]
    pub unsafe fn allocate_dynamic_storage(this: *mut Self, number_of_elements: usize) -> *mut T {
        allocator::<T>::allocate(&raw mut (*this).begin as *mut allocator<T>, number_of_elements)
    }

    /// Mostly there is nothing to do, so the test isn't worth a call.
    #[inline(always)]
    pub unsafe fn free_storage(this: *mut Self) {
        if Self::is_big(this) {
            Self::free_storage_slow(this);
        }
    }

    #[inline(always)]
    pub unsafe fn free_storage_2(this: *mut Self)
    where
        T: Destroy<(), (), (), 0, 0, 0>,
    {
        if Self::is_big(this) || !Self::empty(this) {
            Self::free_storage_slow_2(this);
        }
    }

    #[inline(never)]
    pub unsafe fn free_storage_slow(this: *mut Self) {
        if Self::is_big(this) {
            allocator::<T>::deallocate(
                &raw mut (*this).begin as *mut allocator<T>,
                (*this).begin,
                rt::ptr_diff((*this).end_of_storage, (*this).begin) as usize,
            );
        }
    }

    #[inline(never)]
    pub unsafe fn free_storage_slow_2(this: *mut Self)
    where
        T: Destroy<(), (), (), 0, 0, 0>,
    {
        destroy::<T>((*this).begin, (*this).end);
        if Self::is_big(this) {
            allocator::<T>::deallocate(
                &raw mut (*this).begin as *mut allocator<T>,
                (*this).begin,
                rt::ptr_diff((*this).end_of_storage, (*this).begin) as usize,
            );
        }
    }

    /// Clear and go back to inline storage. Dynamic storage is *not* freed. For
    /// internal use only.
    #[inline]
    pub unsafe fn reset_to_inline_storage<const N: usize>(this: *mut Self) {
        (*this).begin = Self::inline_storage_begin_mut(this);
        (*this).end = (*this).begin;
        (*this).end_of_storage = (*this).begin.add(N);
    }

    #[inline]
    pub unsafe fn reset_to_inline_storage_2<const N: usize>(this: *mut Self)
    where
        T: Destroy<(), (), (), 0, 0, 0>,
    {
        if !Self::is_big(this) {
            destroy::<T>((*this).begin, (*this).end);
        }
        (*this).begin = Self::inline_storage_begin_mut(this);
        (*this).end = (*this).begin;
        (*this).end_of_storage = (*this).begin.add(N);
    }

    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool { (*this).begin as *const T != Self::inline_storage_begin(this) }

    #[inline]
    pub unsafe fn inline_storage_begin_mut(this: *mut Self) -> *mut T { &raw mut (*this).inline_storage as *mut T }

    #[inline]
    pub unsafe fn inline_storage_begin(this: *const Self) -> *const T { &raw const (*this).inline_storage as *const T }
}

#[cfg(feature = "v8")]
impl<T: Copy, const SIZE: usize> SmallVectorZoneAllocator<T, SIZE> {
    #[inline]
    pub unsafe fn construct<const N: usize>(this: *mut Self, allocator: ZoneAllocator<T>) {
        (*this).allocator = allocator;
        (*this).begin = Self::inline_storage_begin_mut(this);
        (*this).end = (*this).begin;
        (*this).end_of_storage = (*this).begin.add(N);
    }

    #[inline(always)]
    pub unsafe fn construct_with_size<const N: usize>(this: *mut Self, size: usize, allocator: ZoneAllocator<T>)
    where
        Self: Resize_2,
    {
        (*this).allocator = allocator;
        (*this).begin = Self::inline_storage_begin_mut(this);
        (*this).end = (*this).begin;
        (*this).end_of_storage = (*this).begin.add(N);
        <Self as Resize_2>::resize(this, size);
    }

    #[inline]
    pub unsafe fn construct_move<const N: usize>(this: *mut Self, other: *mut Self)
    where
        Self: AssignMove,
    {
        (*this).allocator = (*other).allocator;
        (*this).begin = Self::inline_storage_begin_mut(this);
        (*this).end = (*this).begin;
        (*this).end_of_storage = (*this).begin.add(N);
        <Self as AssignMove>::assign_move(this, other);
    }

    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut T { (*this).begin }

    #[inline]
    pub unsafe fn begin_mut(this: *mut Self) -> *mut T { (*this).begin }

    #[inline]
    pub unsafe fn begin(this: *const Self) -> *const T { (*this).begin }

    #[inline]
    pub unsafe fn end_mut(this: *mut Self) -> *mut T { (*this).end }

    #[inline]
    pub unsafe fn end(this: *const Self) -> *const T { (*this).end }

    #[inline]
    pub unsafe fn rbegin(this: *mut Self) -> reverse_iterator<*mut T> { make_reverse_iterator::<*mut T>((*this).end) }

    #[inline]
    pub unsafe fn rend(this: *mut Self) -> reverse_iterator<*mut T> { make_reverse_iterator::<*mut T>((*this).begin) }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end, (*this).begin) as usize }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).end == (*this).begin }

    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { rt::ptr_diff((*this).end_of_storage, (*this).begin) as usize }

    #[inline]
    pub unsafe fn back_mut(this: *mut Self) -> *mut T { (*this).end.offset(-1) }

    #[inline]
    pub unsafe fn back(this: *const Self) -> *const T { (*this).end.offset(-1) }

    #[inline]
    pub unsafe fn index_mut(this: *mut Self, index: usize) -> *mut T { (*this).begin.add(index) }

    #[inline]
    pub unsafe fn emplace_back(this: *mut Self, args: *mut T) {
        if (*this).end == (*this).end_of_storage {
            Self::grow_and_emplace_back(this, args);
            return;
        }
        Self::emplace_back_unchecked(this, args);
    }

    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: T) {
        if (*this).end == (*this).end_of_storage {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked(this, &raw mut x);
    }

    #[inline]
    pub unsafe fn pop_back(this: *mut Self, count: usize) {
        (*this).end = (*this).end.offset((count as isize).wrapping_neg());
    }

    #[inline]
    pub unsafe fn insert_pos<It: Copy>(this: *mut Self, mut pos: *mut T, begin: It, end: It) -> *mut T
    where
        It: iterator::Distance + UnwrapRange<It> + CopyTrivialImpl<T>,
        Self: Resize_2,
        __unwrap_iter_impl<It>: Rewrap<It, It>,
    {
        let offset = rt::ptr_diff(pos, (*this).begin) as usize;
        let count = distance::<It>(begin, end) as usize;
        let old_size = Self::size(this);
        <Self as Resize_2>::resize(this, old_size.wrapping_add(count));
        pos = (*this).begin.add(offset);
        let old_end = (*this).begin.add(old_size);
        move_backward::<*mut T>(pos, old_end, (*this).end);
        copy::<It, *mut T, It>(begin, end, pos);
        pos
    }

    /// Resizes the SmallVector to the provided `new_size`. If `new_size` is larger
    /// than the current size, the new elements will not be default-initialized,
    /// (meaning the objects will only be allocated, not constructed.)
    /// This is only valid if `T` is an implicit lifetime type.
    #[inline]
    pub unsafe fn resize_no_init(this: *mut Self, new_size: usize) {
        if new_size > Self::capacity(this) {
            Self::grow_with_min_capacity(this, new_size);
        }
        (*this).end = (*this).begin.add(new_size);
    }

    #[inline]
    pub unsafe fn resize(this: *mut Self, new_size: usize)
    where
        T: v8_maybe::New,
    {
        if new_size > Self::capacity(this) {
            Self::grow_with_min_capacity(this, new_size);
        }
        let new_end = (*this).begin.add(new_size);
        if new_end > (*this).end {
            uninitialized_default_construct::<T>((*this).end, new_end);
        }
        (*this).end = new_end;
    }

    #[inline(never)]
    pub unsafe fn grow(this: *mut Self) { Self::grow_with_min_capacity(this, 0); }

    #[inline(always)]
    pub unsafe fn emplace_back_unchecked(this: *mut Self, args: *mut T) {
        let storage = (*this).end as *mut rt::c_void;
        (*this).end = (*this).end.add(1);
        rt::new_at(storage as *mut T, *args);
    }

    #[inline(never)]
    pub unsafe fn grow_and_emplace_back(this: *mut Self, args: *mut T) {
        Self::grow(this);
        Self::emplace_back_unchecked(this, args);
    }

    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: T) {
        Self::grow(this);
        Self::emplace_back_unchecked(this, &raw mut x);
    }

    #[inline(never)]
    pub unsafe fn grow_with_min_capacity(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end, (*this).begin) as usize;
        let new_capacity = bit_ceil::<usize>(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::allocate_dynamic_storage(this, new_capacity);
        if new_storage.is_null() {
            fatal_oom(OOMType::Process, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move::<*mut T, T>((*this).begin, (*this).end, new_storage);
        (*this).begin = new_storage;
        (*this).end = new_storage.add(in_use);
        (*this).end_of_storage = new_storage.add(new_capacity);
    }

    #[inline]
    pub unsafe fn allocate_dynamic_storage(this: *mut Self, number_of_elements: usize) -> *mut T {
        ZoneAllocator::<T>::allocate(&raw mut (*this).allocator, number_of_elements)
    }

    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool { (*this).begin as *const T != Self::inline_storage_begin(this) }

    #[inline]
    pub unsafe fn inline_storage_begin_mut(this: *mut Self) -> *mut T { &raw mut (*this).inline_storage as *mut T }

    #[inline]
    pub unsafe fn inline_storage_begin(this: *const Self) -> *const T { &raw const (*this).inline_storage as *const T }
}

impl<T: Copy, const SIZE: usize> SmallVector<T, SIZE> {
    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn construct_with_size_and_initial_value<const N: usize>(
        this: *mut Self,
        size: usize,
        initial_value: *const T,
        allocator: allocator<T>,
    ) {
        (*this).begin = Self::inline_storage_begin_mut(this);
        (*this).end = (*this).begin;
        (*this).end_of_storage = (*this).begin.add(N);
        Self::resize_with_initial_value(this, size, initial_value);
    }

    #[inline]
    pub unsafe fn construct_copy<const N: usize>(this: *mut Self, other: *const Self) {
        (*this).begin = Self::inline_storage_begin_mut(this);
        (*this).end = (*this).begin;
        (*this).end_of_storage = (*this).begin.add(N);
        Self::assign(this, other);
    }

    #[inline]
    pub unsafe fn construct_move<const N: usize, const M: usize>(this: *mut Self, other: *mut Self) {
        (*this).begin = Self::inline_storage_begin_mut(this);
        (*this).end = (*this).begin;
        (*this).end_of_storage = (*this).begin.add(N);
        Self::assign_move::<M, N>(this, other);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn construct_move_small_vector_move<const N: usize>(this: *mut Self, other: *mut Self) {
        (*this).begin = Self::inline_storage_begin_mut(this);
        (*this).end = (*this).begin;
        (*this).end_of_storage = (*this).begin.add(N);
        Self::assign_move_small_vector_move::<N>(this, other);
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn construct_with_init_initializer_list<const N: usize>(
        this: *mut Self,
        init: initializer_list<T>,
        allocator: allocator<T>,
    ) {
        (*this).begin = Self::inline_storage_begin_mut(this);
        (*this).end = (*this).begin;
        (*this).end_of_storage = (*this).begin.add(N);
        if init.size() > Self::capacity(this) {
            Self::grow_with_min_capacity_usize_2(this, init.size());
        }
        uninitialized_move::<*const T, T>(init.begin(), init.end(), (*this).begin);
        (*this).end = (*this).begin.add(init.size());
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn construct_with_init_span<const N: usize>(
        this: *mut Self,
        init: span<T, *const T>,
        allocator: allocator<T>,
    ) {
        (*this).begin = Self::inline_storage_begin_mut(this);
        (*this).end = (*this).begin;
        (*this).end_of_storage = (*this).begin.add(N);
        if init.size() > Self::capacity(this) {
            Self::grow_with_min_capacity(this, init.size());
        }
        uninitialized_copy::<__wrap_iter<*const T>, T>(init.begin(), init.end(), (*this).begin);
        (*this).end = (*this).begin.add(init.size());
    }

    #[inline]
    pub unsafe fn assign_small_vector(this: *mut Self, other: *const Self) -> *mut Self {
        if this as *const Self == other {
            return this;
        }
        let other_size = Self::size(other);
        if Self::capacity(this) < other_size {
            // Create large-enough heap-allocated storage.
            Self::free_storage(this);
            (*this).begin = Self::allocate_dynamic_storage_2(this, other_size);
            (*this).end_of_storage = (*this).begin.add(other_size);
            uninitialized_copy::<*mut T, T>((*other).begin, (*other).end, (*this).begin);
        } else {
            copy_4::<*mut T, T>((*other).begin, (*other).end, (*this).begin);
        }
        (*this).end = (*this).begin.add(other_size);
        this
    }

    #[inline]
    pub unsafe fn assign_move<const N: usize, const M: usize>(this: *mut Self, other: *mut Self) -> *mut Self {
        if this == other {
            return this;
        }
        if Self::is_big(other) {
            Self::free_storage(this);
            (*this).begin = (*other).begin;
            (*this).end = (*other).end;
            (*this).end_of_storage = (*other).end_of_storage;
        } else {
            let other_size = Self::size(other);
            // Ranges cannot overlap and we can just emit a trivial memcpy. There is
            // always room for as much as fits inline, and a few words are copied
            // faster than counted.
            rt::memcpy_inline(
                (*this).begin as *mut rt::c_void,
                (*other).begin as *const rt::c_void,
                rt::len(&raw mut (*this).inline_storage as *mut [i8; N]),
            );
            (*this).end = (*this).begin.add(other_size);
        }
        Self::reset_to_inline_storage::<M>(other);
        this
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn assign_move_small_vector_move<const N: usize>(this: *mut Self, other: *mut Self) -> *mut Self {
        if this == other {
            return this;
        }
        if Self::is_big(other) {
            Self::free_storage(this);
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
                other_size.wrapping_mul(size_of::<T>()),
            );
            (*this).end = (*this).begin.add(other_size);
        }
        Self::reset_to_inline_storage::<N>(other);
        this
    }

    #[inline]
    pub unsafe fn data_mut(this: *mut Self) -> *mut T { (*this).begin }

    #[inline]
    pub unsafe fn data(this: *const Self) -> *const T { (*this).begin }

    #[inline]
    pub unsafe fn begin(this: *const Self) -> *const T { (*this).begin }

    #[inline]
    pub unsafe fn end(this: *const Self) -> *const T { (*this).end }

    #[inline]
    pub unsafe fn at(this: *const Self, index: usize) -> *const T { (*this).begin.add(index) }

    #[inline]
    pub unsafe fn index(this: *const Self, index: usize) -> *const T { Self::at(this, index) }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn emplace_back_3<Args0: Copy, U: Copy, Args1: Copy>(this: *mut Self, args: Args0, args_2: *mut U)
    where
        Self: EmplaceBackUnchecked<Args0, U, Args1>,
    {
        if (*this).end == (*this).end_of_storage {
            Self::grow_and_emplace_back_3::<Args0, U, Args1>(this, args, args_2);
            return;
        }
        <Self as EmplaceBackUnchecked<Args0, U, Args1>>::emplace_back_unchecked(this, args, args_2);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn emplace_back_2<U: Copy, Args1: Copy, V: Copy, Args0: Copy, Args2: Copy>(
        this: *mut Self,
        args: *mut U,
        args_2: *mut Args1,
        args_3: *mut V,
    ) where
        Self: EmplaceBackUncheckedI32<U, Args1, V, Args0, Args2>,
    {
        if (*this).end == (*this).end_of_storage {
            Self::grow_and_emplace_back_2::<U, Args1, V, Args0, Args2>(this, args, args_2, args_3);
            return;
        }
        <Self as EmplaceBackUncheckedI32<U, Args1, V, Args0, Args2>>::emplace_back_unchecked(
            this, args, args_2, args_3,
        );
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn push_back_2(this: *mut Self, mut x: T) {
        if (*this).end == (*this).end_of_storage {
            Self::grow_and_push_back_2(this, x);
            return;
        }
        Self::emplace_back_unchecked(this, &raw mut x);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn resize_3(this: *mut Self, new_size: usize) {
        if new_size > Self::capacity(this) {
            Self::grow_with_min_capacity_usize_2(this, new_size);
        }
        let new_end = (*this).begin.add(new_size);
        (*this).end = new_end;
    }

    #[cfg(feature = "v8")]
    #[inline(never)]
    pub unsafe fn grow_3(this: *mut Self) { Self::grow_with_min_capacity_usize_2(this, 0); }

    #[cfg(feature = "v8")]
    #[inline(never)]
    pub unsafe fn grow_and_emplace_back_3<Args0: Copy, U: Copy, Args1: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: *mut U,
    ) where
        Self: EmplaceBackUnchecked<Args0, U, Args1>,
    {
        Self::grow(this);
        <Self as EmplaceBackUnchecked<Args0, U, Args1>>::emplace_back_unchecked(this, args, args_2);
    }

    #[cfg(feature = "v8")]
    #[inline(never)]
    pub unsafe fn grow_and_emplace_back<U: Copy>(this: *mut Self, args: *mut U)
    where
        T: New<U>,
    {
        Self::grow(this);
        Self::emplace_back_unchecked_3::<U>(this, args);
    }

    #[cfg(feature = "v8")]
    #[inline(never)]
    pub unsafe fn grow_and_emplace_back_2<U: Copy, Args1: Copy, V: Copy, Args0: Copy, Args2: Copy>(
        this: *mut Self,
        args: *mut U,
        args_2: *mut Args1,
        args_3: *mut V,
    ) where
        Self: EmplaceBackUncheckedI32<U, Args1, V, Args0, Args2>,
    {
        Self::grow(this);
        <Self as EmplaceBackUncheckedI32<U, Args1, V, Args0, Args2>>::emplace_back_unchecked(
            this, args, args_2, args_3,
        );
    }

    #[cfg(feature = "v8")]
    #[inline(never)]
    pub unsafe fn grow_and_push_back_2(this: *mut Self, mut x: T) {
        Self::grow_3(this);
        Self::emplace_back_unchecked(this, &raw mut x);
    }

    #[cfg(feature = "v8")]
    #[inline(never)]
    pub unsafe fn grow_with_min_capacity_usize_2(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end, (*this).begin) as usize;
        let new_capacity = bit_ceil::<usize>(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::allocate_dynamic_storage_2(this, new_capacity);
        if new_storage.is_null() {
            fatal_oom(OOMType::Process, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move::<*mut T, T>((*this).begin, (*this).end, new_storage);
        Self::free_storage(this);
        (*this).begin = new_storage;
        (*this).end = new_storage.add(in_use);
        (*this).end_of_storage = new_storage.add(new_capacity);
    }

    #[inline]
    pub unsafe fn allocate_dynamic_storage_2(this: *mut Self, number_of_elements: usize) -> *mut T {
        allocator::<T>::allocate_2(&raw mut (*this).begin as *mut allocator<T>, number_of_elements)
    }
}

#[cfg(feature = "unittests")]
impl<const SIZE: usize, T: Copy> SmallVector<NonTrivial, SIZE, T> {
    #[inline]
    pub unsafe fn assign_i32(this: *mut Self, other: *const Self) -> *mut Self {
        if this as *const Self == other {
            return this;
        }
        let other_size = Self::size(other);
        if Self::capacity(this) < other_size {
            // Create large-enough heap-allocated storage.
            Self::free_storage_2(this);
            (*this).begin = Self::allocate_dynamic_storage(this, other_size);
            (*this).end_of_storage = (*this).begin.add(other_size);
            memory::uninitialized_copy((*other).begin, (*other).end, (*this).begin);
        } else {
            let to_copy = (other_size as isize).min(rt::ptr_diff((*this).end, (*this).begin));
            copy_i32::<*mut NonTrivial>((*other).begin, (*other).begin.offset(to_copy), (*this).begin);
            if (*other).begin.offset(to_copy) < (*other).end {
                memory::uninitialized_copy((*other).begin.offset(to_copy), (*other).end, (*this).begin.offset(to_copy));
            } else {
                destroy_n::<NonTrivial>((*this).begin.offset(to_copy), Self::size(this).wrapping_sub(to_copy as usize));
            }
        }
        (*this).end = (*this).begin.add(other_size);
        this
    }

    #[inline]
    pub unsafe fn assign_move_i32<const N: usize>(this: *mut Self, other: *mut Self) -> *mut Self {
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
            move__2::<NonTrivial>((*other).begin, (*other).begin.offset(to_move), (*this).begin);
            if (*other).begin.offset(to_move) < (*other).end {
                uninitialized_move_2::<NonTrivial>(
                    (*other).begin.offset(to_move),
                    (*other).end,
                    (*this).begin.offset(to_move),
                );
            } else {
                destroy_n::<NonTrivial>((*this).begin.offset(to_move), Self::size(this).wrapping_sub(to_move as usize));
            }
            (*this).end = (*this).begin.add(other_size);
        }
        Self::reset_to_inline_storage_2::<N>(other);
        this
    }

    #[inline]
    pub unsafe fn push_back_i32(this: *mut Self, x: *mut NonTrivial) {
        if (*this).end == (*this).end_of_storage {
            Self::grow_and_push_back_i32(this, &mut rt::scoped(NonTrivial::new_move(x)).0);
            return;
        }
        Self::emplace_back_unchecked_move(this, x);
    }

    #[inline]
    pub unsafe fn pop_back_2(this: *mut Self, count: usize) {
        (*this).end = (*this).end.offset((count as isize).wrapping_neg());
        destroy_n::<NonTrivial>((*this).end, count);
    }

    #[inline]
    pub unsafe fn insert_i32(this: *mut Self, pos: *mut NonTrivial, value: *const NonTrivial) -> *mut NonTrivial {
        Self::insert_usize_i32(this, pos, 1, value)
    }

    #[inline]
    pub unsafe fn insert_usize_i32(
        this: *mut Self,
        mut pos: *mut NonTrivial,
        count: usize,
        value: *const NonTrivial,
    ) -> *mut NonTrivial {
        let offset = rt::ptr_diff(pos, (*this).begin) as usize;
        let old_size = Self::size(this);
        Self::resize_4(this, old_size.wrapping_add(count));
        pos = (*this).begin.add(offset);
        let old_end = (*this).begin.add(old_size);
        move_backward_2::<NonTrivial>(pos, old_end, (*this).end);
        fill_n_ptr::<NonTrivial>(pos, count, value);
        pos
    }

    #[inline]
    pub unsafe fn insert_with_end_i32(
        this: *mut Self,
        mut pos: *mut NonTrivial,
        begin: *const NonTrivial,
        end: *const NonTrivial,
    ) -> *mut NonTrivial {
        let offset = rt::ptr_diff(pos, (*this).begin) as usize;
        let count = distance::<*const NonTrivial>(begin, end) as usize;
        let old_size = Self::size(this);
        Self::resize_4(this, old_size.wrapping_add(count));
        pos = (*this).begin.add(offset);
        let old_end = (*this).begin.add(old_size);
        move_backward_2::<NonTrivial>(pos, old_end, (*this).end);
        algorithm::copy_i32(begin, end, pos);
        pos
    }

    #[inline]
    pub unsafe fn insert_with_end_i32_wrap_iter(
        this: *mut Self,
        mut pos: *mut NonTrivial,
        begin: __wrap_iter<*mut NonTrivial>,
        end: __wrap_iter<*mut NonTrivial>,
    ) -> *mut NonTrivial {
        let offset = rt::ptr_diff(pos, (*this).begin) as usize;
        let count = distance_2::<__wrap_iter<*mut NonTrivial>, *mut NonTrivial>(begin, end) as usize;
        let old_size = Self::size(this);
        Self::resize_4(this, old_size.wrapping_add(count));
        pos = (*this).begin.add(offset);
        let old_end = (*this).begin.add(old_size);
        move_backward_2::<NonTrivial>(pos, old_end, (*this).end);
        copy_i32::<__wrap_iter<*mut NonTrivial>>(begin, end, pos);
        pos
    }

    #[inline]
    pub unsafe fn insert_as(
        this: *mut Self,
        pos: *mut NonTrivial,
        values: initializer_list<NonTrivial>,
    ) -> *mut NonTrivial {
        Self::insert_with_end_i32(
            this,
            pos,
            begin_initializer_list::<NonTrivial>(values),
            end_initializer_list::<NonTrivial>(values),
        )
    }

    #[inline]
    pub unsafe fn erase_erase_start(
        this: *mut Self,
        erase_start: *mut NonTrivial,
        erase_end: *mut NonTrivial,
    ) -> *mut NonTrivial {
        let new_end = move__2::<NonTrivial>(erase_end, (*this).end, erase_start);
        destroy::<NonTrivial>(new_end, (*this).end);
        (*this).end = new_end;
        erase_start
    }

    #[inline]
    pub unsafe fn resize_4(this: *mut Self, new_size: usize) {
        if new_size > Self::capacity(this) {
            Self::grow_with_min_capacity_usize(this, new_size);
        }
        let new_end = (*this).begin.add(new_size);
        if new_end > (*this).end {
            uninitialized_default_construct::<NonTrivial>((*this).end, new_end);
        } else {
            destroy::<NonTrivial>(new_end, (*this).end);
        }
        (*this).end = new_end;
    }

    #[inline]
    pub unsafe fn resize_with_initial_value_i32(this: *mut Self, new_size: usize, initial_value: *const NonTrivial) {
        if new_size > Self::capacity(this) {
            Self::grow_with_min_capacity_usize(this, new_size);
        }
        let new_end = (*this).begin.add(new_size);
        if new_end > (*this).end {
            memory::uninitialized_fill((*this).end, new_end, initial_value);
        } else {
            destroy::<NonTrivial>(new_end, (*this).end);
        }
        (*this).end = new_end;
    }

    #[inline]
    pub unsafe fn reserve_usize(this: *mut Self, new_capacity: usize) {
        if new_capacity > Self::capacity(this) {
            Self::grow_with_min_capacity_usize(this, new_capacity);
        }
    }

    #[inline(never)]
    pub unsafe fn grow_and_emplace_back_i32(this: *mut Self, args: *mut i32) {
        Self::grow_2(this);
        Self::emplace_back_unchecked_3::<i32>(this, args);
    }

    #[inline(never)]
    pub unsafe fn grow_and_push_back_i32(this: *mut Self, x: *mut NonTrivial) {
        Self::grow_2(this);
        Self::emplace_back_unchecked_move(this, x);
    }
}

#[cfg(feature = "v8")]
impl SmallVector<Handle<Object>, 128> {
    #[inline]
    pub unsafe fn emplace_back_handle<T: Copy>(this: *mut Self, args: *mut Handle<T>) {
        if (*this).end == (*this).end_of_storage {
            Self::grow_and_emplace_back_handle::<T>(this, args);
            return;
        }
        Self::emplace_back_unchecked_handle::<T>(this, args);
    }

    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_handle<T: Copy>(this: *mut Self, args: *mut Handle<T>) {
        let storage = (*this).end as *mut rt::c_void;
        (*this).end = (*this).end.add(1);
        rt::new_at(storage as *mut Handle<Object>, Handle::<Object>::from_handle::<T>(*args));
    }

    #[inline(never)]
    pub unsafe fn grow_and_emplace_back_handle<T: Copy>(this: *mut Self, args: *mut Handle<T>) {
        Self::grow(this);
        Self::emplace_back_unchecked_handle::<T>(this, args);
    }
}

#[cfg(feature = "v8")]
impl SmallVectorZoneAllocator<OpIndex, 4> {
    #[inline]
    pub unsafe fn emplace_back_2<T: Copy>(this: *mut Self, args: *mut V<T>) {
        if (*this).end == (*this).end_of_storage {
            Self::grow_and_emplace_back_2::<T>(this, args);
            return;
        }
        Self::emplace_back_unchecked_2::<T>(this, args);
    }

    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_2<T: Copy>(this: *mut Self, args: *mut V<T>) {
        let storage = (*this).end as *mut rt::c_void;
        (*this).end = (*this).end.add(1);
        rt::new_at(storage as *mut OpIndex, (*args).base);
    }

    #[inline(never)]
    pub unsafe fn grow_and_emplace_back_2<T: Copy>(this: *mut Self, args: *mut V<T>) {
        Self::grow(this);
        Self::emplace_back_unchecked_2::<T>(this, args);
    }
}

#[cfg(feature = "v8")]
impl SmallVectorZoneAllocator<*mut Tree, 8> {
    #[inline]
    pub unsafe fn emplace_back_2<T: Copy>(this: *mut Self, args: *mut *mut T) {
        if (*this).end == (*this).end_of_storage {
            Self::grow_and_emplace_back_2::<T>(this, args);
            return;
        }
        Self::emplace_back_unchecked_2::<T>(this, args);
    }

    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_2<T: Copy>(this: *mut Self, args: *mut *mut T) {
        let storage = (*this).end as *mut rt::c_void;
        (*this).end = (*this).end.add(1);
        rt::new_at(storage as *mut *mut Tree, *args as *mut Tree);
    }

    #[inline(never)]
    pub unsafe fn grow_and_emplace_back_2<T: Copy>(this: *mut Self, args: *mut *mut T) {
        Self::grow(this);
        Self::emplace_back_unchecked_2::<T>(this, args);
    }
}

#[cfg(feature = "v8")]
impl SmallVectorZoneAllocator<LiftoffVarState, 16> {
    #[inline]
    pub unsafe fn emplace_back_ref<T: Copy>(this: *mut Self, args: *mut ValueKind, args_2: *mut T, args_3: *mut i32)
    where
        LiftoffVarState: NewWithKind<T>,
    {
        if (*this).end == (*this).end_of_storage {
            Self::grow_and_emplace_back_ref::<T>(this, args, args_2, args_3);
            return;
        }
        Self::emplace_back_unchecked_ref::<T>(this, args, args_2, args_3);
    }

    #[inline]
    pub unsafe fn emplace_back_i32(this: *mut Self, args: *mut ValueKind, args_2: *mut i32) {
        if (*this).end == (*this).end_of_storage {
            Self::grow_and_emplace_back_i32(this, args, args_2);
            return;
        }
        Self::emplace_back_unchecked_i32(this, args, args_2);
    }

    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_ref<T: Copy>(
        this: *mut Self,
        args: *mut ValueKind,
        args_2: *mut T,
        args_3: *mut i32,
    ) where
        LiftoffVarState: NewWithKind<T>,
    {
        let storage = (*this).end as *mut rt::c_void;
        (*this).end = (*this).end.add(1);
        rt::new_at(storage as *mut LiftoffVarState, <LiftoffVarState as NewWithKind<T>>::new(*args, *args_2, *args_3));
    }

    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_i32(this: *mut Self, args: *mut ValueKind, args_2: *mut i32) {
        let storage = (*this).end as *mut rt::c_void;
        (*this).end = (*this).end.add(1);
        rt::new_at(storage as *mut LiftoffVarState, LiftoffVarState::new(*args, *args_2));
    }

    #[inline(never)]
    pub unsafe fn grow_and_emplace_back_ref<T: Copy>(
        this: *mut Self,
        args: *mut ValueKind,
        args_2: *mut T,
        args_3: *mut i32,
    ) where
        LiftoffVarState: NewWithKind<T>,
    {
        Self::grow(this);
        Self::emplace_back_unchecked_ref::<T>(this, args, args_2, args_3);
    }

    #[inline(never)]
    pub unsafe fn grow_and_emplace_back_i32(this: *mut Self, args: *mut ValueKind, args_2: *mut i32) {
        Self::grow(this);
        Self::emplace_back_unchecked_i32(this, args, args_2);
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<const SIZE: usize> SmallVector<u8, SIZE> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn insert_with_end_u8<It: Copy>(this: *mut Self, mut pos: *mut u8, begin: It, end: It) -> *mut u8
    where
        It: Distance + UnwrapRange<*const u8>,
        __unwrap_iter_impl<It>: Rewrap<It, *const u8>,
    {
        let offset = rt::ptr_diff(pos, (*this).begin) as usize;
        let count = <It as Distance>::distance(begin, end) as usize;
        let old_size = Self::size(this);
        Self::resize_3(this, old_size.wrapping_add(count));
        pos = (*this).begin.add(offset);
        let old_end = (*this).begin.add(old_size);
        move_backward_3::<u8>(pos, old_end, (*this).end);
        copy_3::<It, u8>(begin, end, pos);
        pos
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn insert_initializer_list(this: *mut Self, pos: *mut u8, values: initializer_list<u8>) -> *mut u8 {
        Self::insert_with_end_u8::<*const u8>(this, pos, values.begin(), values.end())
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn insert_as<T: Copy, Container: Copy>(this: *mut Self, pos: *mut u8, values: T) -> *mut u8
    where
        T: Begin<__wrap_iter<*const u8>, Container> + End<__wrap_iter<*const u8>, Container>,
    {
        Self::insert_with_end_u8::<__wrap_iter<*const u8>>(
            this,
            pos,
            <T as Begin<__wrap_iter<*const u8>, Container>>::begin(values),
            <T as End<__wrap_iter<*const u8>, Container>>::end(values),
        )
    }
}

impl<const SIZE: usize, T: Copy> SmallVector<i32, SIZE, T> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn insert_as(this: *mut Self, pos: *mut i32, values: initializer_list<i32>) -> *mut i32 {
        Self::insert_with_end::<*const i32, *const i32>(
            this,
            pos,
            begin_initializer_list::<i32>(values),
            end_initializer_list::<i32>(values),
        )
    }

    #[inline]
    pub unsafe fn erase_erase_start(this: *mut Self, erase_start: *mut i32, erase_end: *mut i32) -> *mut i32 {
        let new_end = move_::<*mut i32, *mut i32>(erase_end, (*this).end, erase_start);
        (*this).end = new_end;
        erase_start
    }

    #[inline]
    pub unsafe fn erase(this: *mut Self, pos: *mut i32) -> *mut i32 { Self::erase_erase_start(this, pos, pos.add(1)) }
}

#[cfg(feature = "v8")]
impl<const SIZE: usize> SmallVectorZoneAllocator<*mut ScheduleGraphNode, SIZE> {
    #[inline]
    pub unsafe fn erase_with_erase_end(
        this: *mut Self,
        erase_start: *mut *mut ScheduleGraphNode,
        erase_end: *mut *mut ScheduleGraphNode,
    ) -> *mut *mut ScheduleGraphNode {
        let new_end =
            move_::<*mut *mut ScheduleGraphNode, *mut *mut ScheduleGraphNode>(erase_end, (*this).end, erase_start);
        (*this).end = new_end;
        erase_start
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> SmallVectorZoneAllocator<*mut T, 8> {
    #[inline]
    pub unsafe fn clear(this: *mut Self) { (*this).end = (*this).begin; }
}

#[cfg(feature = "v8")]
impl SmallVector<SwitchOpCase, 16> {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_block(
        this: *mut Self,
        args: *mut i32,
        args_2: *mut *mut Block,
        args_3: *mut BranchHint,
    ) {
        let storage = (*this).end as *mut rt::c_void;
        (*this).end = (*this).end.add(1);
        rt::new_at(storage as *mut SwitchOpCase, SwitchOpCase::new(*args, *args_2, *args_3));
    }
}

#[cfg(feature = "v8")]
impl CallTargetVector {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_2(this: *mut Self, args: *mut u32, args_2: *mut u32) {
        let storage = (*this).end as *mut rt::c_void;
        (*this).end = (*this).end.add(1);
        rt::new_at(storage as *mut CallTarget, {
            let mut v = rt::room!(CallTarget);
            v.function_index = *args;
            v.call_frequency_percent = *args_2;
            v
        });
    }
}

impl<T: Copy, const SIZE: usize, U: Copy, const N: usize> Construct_2<N> for SmallVector<T, SIZE, U> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { SmallVector::<T, SIZE, U>::construct::<N>(this) }
}

pub trait Resize: Sized {
    unsafe fn resize(this: *mut Self, new_size: usize);
}

pub trait Resize_2: Sized {
    unsafe fn resize(this: *mut Self, new_size: usize);
}

impl<T: Copy, const SIZE: usize, const N: usize>
    ConstructMove<*const SmallVector<T, SIZE>, N, (), (), (), (), (), (), (), (), (), ()> for SmallVector<T, SIZE>
{
    #[inline(always)]
    unsafe fn construct_move(this: *mut Self, other: *const Self) {
        <SmallVector<T, SIZE>>::construct_copy::<N>(this, other)
    }
}

pub trait AssignMove: Sized {
    unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self;
}

#[cfg(feature = "v8")]
impl<T: Copy, const N: usize> ConstructMove<*mut SmallVector<T, 4>, N, (), (), (), (), (), (), (), (), (), ()>
    for SmallVector<T, 4>
{
    #[inline(always)]
    unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        <SmallVector<T, 4>>::construct_move::<{ INLINE_SIZE_4 }, N>(this, other)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, const N: usize> ConstructMove<*mut SmallVector<T, 1>, N, (), (), (), (), (), (), (), (), (), ()>
    for SmallVector<T, 1>
{
    #[inline(always)]
    unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        <SmallVector<T, 1>>::construct_move::<{ INLINE_SIZE_1 }, N>(this, other)
    }
}

#[cfg(feature = "v8")]
rt::forward!(SmallVector<u8, 8> as ConstructMove<*mut SmallVector<u8, 8>, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, other: *mut Self) = <SmallVector<u8, 8>>::construct_move::<{ INLINE_SIZE_8 }, 8>);
#[cfg(feature = "v8")]
rt::forward!(SmallVector<UseCounterFeature, 8> as ConstructMove<*mut SmallVector<UseCounterFeature, 8>, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, other: *mut Self) = <SmallVector<UseCounterFeature, 8>>::construct_move::<{ INLINE_SIZE_8 }, 32>);
#[cfg(feature = "v8")]
rt::forward!(SmallVector<OpIndex, 6> as ConstructMove<*mut SmallVector<OpIndex, 6>, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, other: *mut Self) = <SmallVector<OpIndex, 6>>::construct_move::<{ <SmallVector<OpIndex, 6>>::INLINE_SIZE }, 24>);
#[cfg(feature = "unittests")]
rt::forward!(SmallVector<i32, 10> as ConstructMove<*mut SmallVector<i32, 10>, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, other: *mut Self) = <SmallVector<i32, 10>>::construct_move_small_vector_move::<{ INLINE_SIZE_10 }>);
#[cfg(feature = "v8")]
rt::forward!(SmallVector<i32, 32> as ConstructMove<*mut SmallVector<i32, 32>, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, other: *mut Self) = <SmallVector<i32, 32>>::construct_move_small_vector_move::<{ INLINE_SIZE_32 }>);

#[cfg(feature = "v8")]
impl<T: Copy> ConstructMove<*mut SmallVector<T, 16>, 0, (), (), (), (), (), (), (), (), (), ()> for SmallVector<T, 16> {
    #[inline(always)]
    unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        <SmallVector<T, 16>>::construct_move_small_vector_move::<{ INLINE_SIZE_16 }>(this, other)
    }
}

#[cfg(feature = "v8")]
rt::forward!(SmallVector<TranslatedValue, 8> as ConstructMove<*mut SmallVector<TranslatedValue, 8>, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, other: *mut Self) = <SmallVector<TranslatedValue, 8>>::construct_move_small_vector_move::<{ INLINE_SIZE_8 }>);
#[cfg(feature = "v8")]
rt::forward!(SmallVector<*mut ValueNode, 8> as ConstructMove<*mut SmallVector<*mut ValueNode, 8>, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, other: *mut Self) = <SmallVector<*mut ValueNode, 8>>::construct_move_small_vector_move::<{ INLINE_SIZE_8 }>);
#[cfg(feature = "unittests")]
rt::forward!(SmallVector<NonTrivial, 0, i8> as Construct: construct(this: *mut Self, init: span<NonTrivial, *const NonTrivial>, allocator: allocator<NonTrivial>) = SmallVector::<NonTrivial, 0, i8>::construct_with_init_span);
#[cfg(feature = "unittests")]
rt::forward!(SmallVector<NonTrivial, 10> as Construct: construct(this: *mut Self, init: span<NonTrivial, *const NonTrivial>, allocator: allocator<NonTrivial>) = <SmallVector<NonTrivial, 10>>::construct_with_init_span_i32);

impl<T: Copy, const SIZE: usize, U: Copy> Destroy<(), (), (), 0, 0, 0> for SmallVector<T, SIZE, U> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { SmallVector::<T, SIZE, U>::destroy(this) }
}

#[cfg(feature = "unittests")]
rt::forward!(SmallVector<i32, 0, i8> as small_vector_unittest::AssignMove<0>: assign_move(this: *mut Self, other: *mut Self) -> *mut Self = SmallVector::<i32, 0, i8>::assign_move);

#[cfg(feature = "v8")]
impl<T: Copy, const SIZE: usize, const N: usize> small_vector_unittest::AssignMove<N> for SmallVector<T, SIZE> {
    #[inline(always)]
    unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        <SmallVector<T, SIZE>>::assign_move_small_vector_move::<N>(this, other)
    }
}

#[cfg(feature = "v8")]
rt::forward!(SmallVectorZoneAllocator<TupleValueNode, 8> as AssignMove: assign_move(this: *mut Self, other: *mut Self) -> *mut Self = SmallVectorZoneAllocator::<TupleValueNode, 8>::assign_move);
#[cfg(feature = "v8")]
rt::forward!(SmallVectorZoneAllocator<LiftoffVarState, 16> as AssignMove: assign_move(this: *mut Self, other: *mut Self) -> *mut Self = SmallVectorZoneAllocator::<LiftoffVarState, 16>::assign_move);

impl<T: Copy, const SIZE: usize> Data<*mut SmallVector<T, SIZE>, *mut T> for SmallVector<T, SIZE> {
    #[inline(always)]
    unsafe fn data(this: *mut Self) -> *mut T { <SmallVector<T, SIZE>>::data_mut(this) }
}

impl<T: Copy, const SIZE: usize> Data<*const SmallVector<T, SIZE>, *const T> for SmallVector<T, SIZE> {
    #[inline(always)]
    unsafe fn data(this: *const Self) -> *const T { <SmallVector<T, SIZE>>::data(this) }
}

impl<T: Copy, const SIZE: usize, U: Copy> maglev_known_node_aspects::Begin<*mut SmallVector<T, SIZE, U>, *mut T>
    for SmallVector<T, SIZE, U>
{
    #[inline(always)]
    unsafe fn begin(this: *mut Self) -> *mut T { SmallVector::<T, SIZE, U>::begin_mut(this) }
}

impl<T: Copy, const SIZE: usize> maglev_known_node_aspects::Begin<*const SmallVector<T, SIZE>, *const T>
    for SmallVector<T, SIZE>
{
    #[inline(always)]
    unsafe fn begin(this: *const Self) -> *const T { <SmallVector<T, SIZE>>::begin(this) }
}

impl<T: Copy, const SIZE: usize, U: Copy> maglev_known_node_aspects::End<*mut SmallVector<T, SIZE, U>, *mut T>
    for SmallVector<T, SIZE, U>
{
    #[inline(always)]
    unsafe fn end(this: *mut Self) -> *mut T { SmallVector::<T, SIZE, U>::end_mut(this) }
}

impl<T: Copy, const SIZE: usize> maglev_known_node_aspects::End<*const SmallVector<T, SIZE>, *const T>
    for SmallVector<T, SIZE>
{
    #[inline(always)]
    unsafe fn end(this: *const Self) -> *const T { <SmallVector<T, SIZE>>::end(this) }
}

impl<T: Copy, const SIZE: usize, U: Copy> Rbegin_2<*mut T> for SmallVector<T, SIZE, U> {
    #[inline(always)]
    unsafe fn rbegin(this: *mut Self) -> reverse_iterator<*mut T> { SmallVector::<T, SIZE, U>::rbegin_mut(this) }
}

#[cfg(feature = "v8")]
rt::forward!(SmallVector<ExceptionHandlerTrampolineBuilderMove, 16> as Rbegin<*mut ExceptionHandlerTrampolineBuilderMove>: rbegin(this: *const Self) -> reverse_iterator<*mut ExceptionHandlerTrampolineBuilderMove> = <SmallVector<ExceptionHandlerTrampolineBuilderMove, 16>>::rbegin);

impl<T: Copy, const SIZE: usize, U: Copy> Rend_2<*mut T> for SmallVector<T, SIZE, U> {
    #[inline(always)]
    unsafe fn rend(this: *mut Self) -> reverse_iterator<*mut T> { SmallVector::<T, SIZE, U>::rend_mut(this) }
}

#[cfg(feature = "v8")]
rt::forward!(SmallVector<ExceptionHandlerTrampolineBuilderMove, 16> as Rend<*mut ExceptionHandlerTrampolineBuilderMove>: rend(this: *const Self) -> reverse_iterator<*mut ExceptionHandlerTrampolineBuilderMove> = <SmallVector<ExceptionHandlerTrampolineBuilderMove, 16>>::rend);

impl<T: Copy, const SIZE: usize, U: Copy> Size for SmallVector<T, SIZE, U> {
    #[inline(always)]
    unsafe fn size(this: *const Self) -> usize { SmallVector::<T, SIZE, U>::size(this) }
}

impl<T: Copy, const SIZE: usize, U: Copy> Back<T, 0> for SmallVector<T, SIZE, U> {
    #[inline(always)]
    unsafe fn back(this: *mut Self) -> *mut T { SmallVector::<T, SIZE, U>::back_mut(this) }
}

impl<T: Copy, const SIZE: usize, U: Copy> Index<T> for SmallVector<T, SIZE, U> {
    #[inline(always)]
    unsafe fn index(this: *mut Self, index: usize) -> *mut T { SmallVector::<T, SIZE, U>::index_mut(this, index) }
}

pub trait EmplaceBackUnchecked<Args0, T, Args1>: Sized {
    unsafe fn emplace_back_unchecked(this: *mut Self, args: Args0, args_2: *mut T);
}

pub trait EmplaceBackUncheckedI32<T, Args1, U, Args0, Args2>: Sized {
    unsafe fn emplace_back_unchecked(this: *mut Self, args: *mut T, args_2: *mut Args1, args_3: *mut U);
}

pub trait GrowAndEmplaceBack<T, Args0>: Sized {
    unsafe fn grow_and_emplace_back(this: *mut Self, args: *mut T);
}

#[cfg(feature = "v8")]
impl<T: Copy, const SIZE: usize, U: Copy> PushBack<T, 0> for SmallVector<T, SIZE, U> {
    #[inline(always)]
    unsafe fn push_back(this: *mut Self, x: T) { SmallVector::<T, SIZE, U>::push_back(this, x) }
}

pub trait Distance: Sized {
    unsafe fn distance(__first: Self, __last: Self) -> isize;
}

pub trait Begin<T, _Cp>: Sized {
    unsafe fn begin(__c: Self) -> T;
}

pub trait End<T, _Cp>: Sized {
    unsafe fn end(__c: Self) -> T;
}

#[cfg(feature = "v8")]
impl<T: Copy> Resize for SmallVector<DecodedLocalEntry<T>, 8> {
    #[inline(always)]
    unsafe fn resize(this: *mut Self, new_size: usize) {
        <SmallVector<DecodedLocalEntry<T>, 8>>::resize_2(this, new_size)
    }
}

#[cfg(feature = "unittests")]
impl<const N: usize, T: Copy> Resize for SmallVector<ImplicitLifetimeNonTrivialConstructor, N, T> {
    #[inline(always)]
    unsafe fn resize(this: *mut Self, new_size: usize) {
        SmallVector::<ImplicitLifetimeNonTrivialConstructor, N, T>::resize_2(this, new_size)
    }
}

#[cfg(feature = "v8")]
rt::forward!(SmallVector<ConstVector<u8>, 16> as Resize: resize(this: *mut Self, new_size: usize) = <SmallVector<ConstVector<u8>, 16>>::resize_2);
#[cfg(feature = "v8")]
rt::forward!(SmallVector<FuncNameInferrerName, 8> as Resize: resize(this: *mut Self, new_size: usize) = <SmallVector<FuncNameInferrerName, 8>>::resize_2);

#[cfg(feature = "v8")]
impl<const N: usize> Resize for SmallVector<Handle<Object>, N> {
    #[inline(always)]
    unsafe fn resize(this: *mut Self, new_size: usize) { <SmallVector<Handle<Object>, N>>::resize_2(this, new_size) }
}

#[cfg(feature = "v8")]
rt::forward!(SmallVector<JsonProperty, 32> as Resize: resize(this: *mut Self, new_size: usize) = <SmallVector<JsonProperty, 32>>::resize_2);

#[cfg(feature = "v8")]
impl<const N: usize> Resize for SmallVector<OpIndex, N> {
    #[inline(always)]
    unsafe fn resize(this: *mut Self, new_size: usize) { <SmallVector<OpIndex, N>>::resize_2(this, new_size) }
}

#[cfg(feature = "v8")]
impl<const N: usize> Resize for SmallVector<ValueType, N> {
    #[inline(always)]
    unsafe fn resize(this: *mut Self, new_size: usize) { <SmallVector<ValueType, N>>::resize_2(this, new_size) }
}

#[cfg(feature = "v8")]
rt::forward!(SmallVectorZoneAllocator<bool, 32> as Resize_2: resize(this: *mut Self, new_size: usize) = SmallVectorZoneAllocator::<bool, 32>::resize_bool);
#[cfg(feature = "v8")]
rt::forward!(SmallVector<i8, 128> as Resize: resize(this: *mut Self, new_size: usize) = <SmallVector<i8, 128>>::resize_3);

#[cfg(feature = "v8")]
impl<const N: usize> Resize for SmallVector<u8, N> {
    #[inline(always)]
    unsafe fn resize(this: *mut Self, new_size: usize) { <SmallVector<u8, N>>::resize_3(this, new_size) }
}

#[cfg(feature = "v8")]
rt::forward!(SmallVector<*const BasicBlock, 16> as Resize: resize(this: *mut Self, new_size: usize) = <SmallVector<*const BasicBlock, 16>>::resize);

#[cfg(feature = "v8")]
impl<const N: usize> Resize for SmallVector<f64, N> {
    #[inline(always)]
    unsafe fn resize(this: *mut Self, new_size: usize) { <SmallVector<f64, N>>::resize(this, new_size) }
}

#[cfg(feature = "v8")]
rt::forward!(SmallVector<f32, 16> as Resize: resize(this: *mut Self, new_size: usize) = <SmallVector<f32, 16>>::resize);

#[cfg(feature = "v8")]
impl<const N: usize, T: Copy> Resize for SmallVector<i32, N, T> {
    #[inline(always)]
    unsafe fn resize(this: *mut Self, new_size: usize) { SmallVector::<i32, N, T>::resize(this, new_size) }
}

#[cfg(feature = "v8")]
rt::forward!(SmallVector<u32, 16> as Resize: resize(this: *mut Self, new_size: usize) = <SmallVector<u32, 16>>::resize);

#[cfg(feature = "v8")]
impl<const N: usize> Resize for SmallVector<usize, N> {
    #[inline(always)]
    unsafe fn resize(this: *mut Self, new_size: usize) { <SmallVector<usize, N>>::resize(this, new_size) }
}

#[cfg(feature = "v8")]
rt::forward!(SmallVector<UseCounterFeature, 8> as Resize: resize(this: *mut Self, new_size: usize) = <SmallVector<UseCounterFeature, 8>>::resize);

#[cfg(feature = "v8")]
impl<T: Copy, const N: usize> Resize for SmallVector<*mut T, N> {
    #[inline(always)]
    unsafe fn resize(this: *mut Self, new_size: usize) { <SmallVector<*mut T, N>>::resize(this, new_size) }
}

#[cfg(feature = "unittests")]
impl<const SIZE: usize, T: Copy> Resize for SmallVector<NonTrivial, SIZE, T> {
    #[inline(always)]
    unsafe fn resize(this: *mut Self, new_size: usize) { SmallVector::<NonTrivial, SIZE, T>::resize_4(this, new_size) }
}

#[cfg(feature = "v8")]
rt::forward!(SmallVectorZoneAllocator<*mut ScheduleGraphNode, 8> as Resize_2: resize(this: *mut Self, new_size: usize) = SmallVectorZoneAllocator::<*mut ScheduleGraphNode, 8>::resize_schedule_graph_node);
#[cfg(feature = "v8")]
rt::forward!(SmallVectorZoneAllocator<OpIndex, 16> as Resize_2: resize(this: *mut Self, new_size: usize) = Self::resize);
#[cfg(feature = "v8")]
rt::forward!(SmallVectorZoneAllocator<Interval, 1> as Resize_2: resize(this: *mut Self, new_size: usize) = Self::resize);

pub trait New<T>: Sized {
    unsafe fn new(other: T) -> Self;
}

#[cfg(feature = "v8")]
pub trait NewWithKind<T>: Sized {
    unsafe fn new(kind: ValueKind, r: T, offset: i32) -> LiftoffVarState;
}

#[cfg(feature = "v8")]
rt::forward!(SmallVector<AddressRegion, 1> as EmplaceBackUnchecked<*mut usize, usize, usize>: emplace_back_unchecked(this: *mut Self, args: *mut usize, args_2: *mut usize) = <SmallVector<AddressRegion, 1>>::emplace_back_unchecked_usize);
#[cfg(feature = "v8")]
rt::forward!(SmallVector<JsonProperty, 32> as EmplaceBackUnchecked<*const JsonString, Handle<Object>, *mut Handle<Object>>: emplace_back_unchecked(this: *mut Self, args: *const JsonString, args_2: *mut Handle<Object>) = <SmallVector<JsonProperty, 32>>::emplace_back_unchecked_object_handle);

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> EmplaceBackUncheckedI32<i32, *mut Block, BranchHint, T, U> for SmallVector<SwitchOpCase, 16> {
    #[inline(always)]
    unsafe fn emplace_back_unchecked(
        this: *mut Self,
        args: *mut i32,
        args_2: *mut *mut Block,
        args_3: *mut BranchHint,
    ) {
        <SmallVector<SwitchOpCase, 16>>::emplace_back_unchecked_block(this, args, args_2, args_3)
    }
}

#[cfg(feature = "v8")]
rt::forward!(SmallVector<SwitchOpCase, 16> as EmplaceBackUncheckedI32<u32, *mut Block, BranchHint, *mut u32, *mut BranchHint>: emplace_back_unchecked(this: *mut Self, args: *mut u32, args_2: *mut *mut Block, args_3: *mut BranchHint) = <SmallVector<SwitchOpCase, 16>>::emplace_back_unchecked_block_u32);
#[cfg(feature = "v8")]
rt::forward!(SmallVector<DotCandidate, 2> as EmplaceBackUncheckedI32<OpIndex, V<Simd128>, V<Simd128>, OpIndex, V<Simd128>>: emplace_back_unchecked(this: *mut Self, args: *mut OpIndex, args_2: *mut V<Simd128>, args_3: *mut V<Simd128>) = <SmallVector<DotCandidate, 2>>::emplace_back_unchecked_simd128);
#[cfg(feature = "v8")]
rt::forward!(SmallVector<ExceptionHandlerTrampolineBuilderMove, 16> as EmplaceBackUnchecked<*const ValueLocation, *mut ValueNode, *mut *mut ValueNode>: emplace_back_unchecked(this: *mut Self, args: *const ValueLocation, args_2: *mut *mut ValueNode) = <SmallVector<ExceptionHandlerTrampolineBuilderMove, 16>>::emplace_back_unchecked_value_node);

#[cfg(feature = "v8")]
impl<T: Copy> EmplaceBackUnchecked<*mut u32, u32, T> for CallTargetVector {
    #[inline(always)]
    unsafe fn emplace_back_unchecked(this: *mut Self, args: *mut u32, args_2: *mut u32) {
        CallTargetVector::emplace_back_unchecked_2(this, args, args_2)
    }
}

#[cfg(feature = "unittests")]
impl<const SIZE: usize, T: Copy> GrowAndEmplaceBack<i32, i32> for SmallVector<NonTrivial, SIZE, T> {
    #[inline(always)]
    unsafe fn grow_and_emplace_back(this: *mut Self, args: *mut i32) {
        SmallVector::<NonTrivial, SIZE, T>::grow_and_emplace_back_i32(this, args)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> GrowAndEmplaceBack<DirectHandle<T>, U> for SmallVector<DirectHandleUnchecked<T>, 8> {
    #[inline(always)]
    unsafe fn grow_and_emplace_back(this: *mut Self, args: *mut DirectHandle<T>) {
        <SmallVector<DirectHandleUnchecked<T>, 8>>::grow_and_emplace_back::<DirectHandle<T>>(this, args)
    }
}

#[cfg(feature = "v8")]
rt::forward!(SmallVector<JsonProperty, 32> as GrowAndEmplaceBack<JsonString, JsonString>: grow_and_emplace_back(this: *mut Self, args: *mut JsonString) = <SmallVector<JsonProperty, 32>>::grow_and_emplace_back::<JsonString>);
