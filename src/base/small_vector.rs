// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/small-vector.h

use crate::include::v8_maybe;
use crate::lib::algorithm::{Rewrap, UnwrapRange, __unwrap_iter_impl, copy, fill_n, move_, move_backward};
use crate::lib::bit::bit_ceil;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{Distance, distance, make_reverse_iterator, reverse_iterator};
use crate::lib::memory::{
    DestroyAtScriptData, allocator, destroy, uninitialized_copy, uninitialized_default_construct, uninitialized_fill,
    uninitialized_move,
};
use crate::lib::span::span;
use crate::lib::tuple::tuple_3;
use crate::lib::utility::pair;
use crate::src::base::address_region::AddressRegion;
use crate::src::base::logging::{OOMType, fatal_oom};
use crate::src::common::globals::BranchHint;
use crate::src::maglev::maglev_kna_map::{LeafNode, LeafNode_2, TreeNodeBase};
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::base::small_vector_unittest::NonTrivial;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::{algorithm, memory};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::memory::uninitialized_copy_wrap_iter;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::src::base::small_vector::INLINE_SIZE_0;
#[cfg(feature = "unittests")]
use crate::test_::unittests::maglev::maglev_kna_map_unittest::{MockAvailableExpression, MockNodeInfo};
#[cfg(feature = "v8")]
use crate::include::v8_isolate::UseCounterFeature;
#[cfg(feature = "v8")]
use crate::src::base::memcopy::mem_copy;
#[cfg(feature = "v8")]
use crate::src::base::vector::Vector;
#[cfg(feature = "v8")]
use crate::src::compiler::backend::instruction_scheduler::ScheduleGraphNode;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::copying_phase::Construct_2;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::graph::Block;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::index::{OpIndex, Simd128, V};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::operations::SwitchOpCase;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::wasm_shuffle_reducer::DotCandidate;
#[cfg(feature = "v8")]
use crate::src::copies::base::small_vector::{
    INLINE_SIZE_1, INLINE_SIZE_128, INLINE_SIZE_16, INLINE_SIZE_2, INLINE_SIZE_3, INLINE_SIZE_32, INLINE_SIZE_4,
    INLINE_SIZE_5, INLINE_SIZE_64, INLINE_SIZE_8,
};
#[cfg(feature = "v8")]
use crate::src::handles::handles::{DirectHandle, DirectHandleUnchecked, Handle};
#[cfg(feature = "v8")]
use crate::src::heap::mark_compact::ParallelItem;
#[cfg(feature = "v8")]
use crate::src::json::json_parser::{JsonProperty, JsonString};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_code_generator::ExceptionHandlerTrampolineBuilderMove;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_ir::ValueNode;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_pre_regalloc_codegen_processors::UsedNode;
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
use crate::src::objects::union::{JSAny, Union, Union3};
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
use crate::lib::algorithm::{copy_ptr, move_backward_ptr, move_ptr};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::iterator::{begin_initializer_list, end_initializer_list};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::memory::destroy_n;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::container_utils::{Begin, End};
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
    pub begin: Ptr<T>,
    pub end: Ptr<T>,
    pub end_of_storage: Ptr<T>,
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
    pub begin: Ptr<T>,
    pub end: Ptr<T>,
    pub end_of_storage: Ptr<T>,
    pub inline_storage: [rt::Room<T>; SIZE],
}

#[cfg(feature = "v8")]
pub type ParallelItemList = SmallVector<Ptr<ParallelItem>, 4>;

#[cfg(feature = "v8")]
pub type SmallVectorObject4 = SmallVector<DirectHandleUnchecked<Object, Handle<Object>>, 4>;

#[cfg(feature = "v8")]
pub type SmallVectorObject8 = SmallVector<DirectHandleUnchecked<Object, Handle<Object>>, 8>;

#[cfg(feature = "v8")]
pub type SmallVectorJSAny = SmallVector<DirectHandleUnchecked<JSAny, Handle<JSAny>>, 8>;

#[cfg(feature = "v8")]
pub type SmallVectorFixedArray = SmallVector<V<Union<FixedArray, FixedDoubleArray>>, 2>;

#[cfg(feature = "v8")]
pub type SmallVectorHeapNumber = SmallVector<V<Union<HeapNumber, Undefined>>, 2>;

#[cfg(feature = "v8")]
pub type SmallVectorSmi = SmallVector<V<Union3<Smi, HeapNumber, Undefined>>, 2>;

pub type SmallVectorLeafNode = SmallVector<Ptr<LeafNode_2<i32, i32, 4>>, 64>;

pub type SmallVectorTreeNodeBase = SmallVector<Ptr<TreeNodeBase<i32, i32, 4>>, 64>;

#[cfg(feature = "unittests")]
pub type SmallVectorLeafNode_2 = SmallVector<Ptr<LeafNode_2<i32, MockNodeInfo, 4>>, 64>;

#[cfg(feature = "unittests")]
pub type SmallVectorTreeNodeBase_2 = SmallVector<Ptr<TreeNodeBase<i32, MockNodeInfo, 4>>, 64>;

#[cfg(feature = "v8")]
pub type SmallVectorLeafNode_3 = SmallVector<Ptr<LeafNode<pair<Ptr<ValueNode>, Ptr<ValueNode>>, Ptr<ValueNode>>>, 64>;

#[cfg(feature = "v8")]
pub type SmallVectorTreeNodeBase_3 =
    SmallVector<Ptr<TreeNodeBase<pair<Ptr<ValueNode>, Ptr<ValueNode>>, Ptr<ValueNode>>>, 64>;

#[cfg(feature = "v8")]
pub type SmallVectorLeafNode_4 = SmallVector<Ptr<LeafNode<tuple_3<Ptr<ValueNode>>, Ptr<ValueNode>>>, 64>;

#[cfg(feature = "v8")]
pub type SmallVectorTreeNodeBase_4 = SmallVector<Ptr<TreeNodeBase<tuple_3<Ptr<ValueNode>>, Ptr<ValueNode>>>, 64>;

#[cfg(feature = "unittests")]
pub type SmallVectorLeafNode_5 = SmallVector<Ptr<LeafNode_2<u32, MockAvailableExpression, 4>>, 64>;

#[cfg(feature = "unittests")]
pub type SmallVectorTreeNodeBase_5 = SmallVector<Ptr<TreeNodeBase<u32, MockAvailableExpression, 4>>, 64>;

#[cfg(feature = "v8")]
pub type CallTargetVector = SmallVector<CallTarget, 4>;

impl<T: Copy> SmallVector<T, 4> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn construct(&self) {
        self.m().begin = self.inline_storage_begin_mut();
        self.m().end = self.begin;
        self.m().end_of_storage = self.begin.add(INLINE_SIZE_4);
    }
}

impl<T: Copy> SmallVector<T, 2> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn construct(&self) {
        self.m().begin = self.inline_storage_begin_mut();
        self.m().end = self.begin;
        self.m().end_of_storage = self.begin.add(INLINE_SIZE_2);
    }
}

impl<T: Copy> SmallVector<T, 8> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn construct(&self) {
        self.m().begin = self.inline_storage_begin_mut();
        self.m().end = self.begin;
        self.m().end_of_storage = self.begin.add(INLINE_SIZE_8);
    }
}

impl<T: Copy> SmallVector<T, 128> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn construct(&self) {
        self.m().begin = self.inline_storage_begin_mut();
        self.m().end = self.begin;
        self.m().end_of_storage = self.begin.add(INLINE_SIZE_128);
    }
}

impl<T: Copy> SmallVector<T, 16> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn construct(&self) {
        self.m().begin = self.inline_storage_begin_mut();
        self.m().end = self.begin;
        self.m().end_of_storage = self.begin.add(INLINE_SIZE_16);
    }
}

impl<T: Copy> SmallVector<T, 32> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn construct(&self) {
        self.m().begin = self.inline_storage_begin_mut();
        self.m().end = self.begin;
        self.m().end_of_storage = self.begin.add(INLINE_SIZE_32);
    }
}

impl<T: Copy> SmallVector<T, 64> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn construct(&self) {
        self.m().begin = self.inline_storage_begin_mut();
        self.m().end = self.begin;
        self.m().end_of_storage = self.begin.add(INLINE_SIZE_64);
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy> SmallVector<T, 0, i8> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn construct(&self) {
        self.m().begin = self.inline_storage_begin_mut();
        self.m().end = self.begin;
        self.m().end_of_storage = self.begin.add(INLINE_SIZE_0);
    }
}

impl<T: Copy> SmallVector<T, 1> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn construct(&self) {
        self.m().begin = self.inline_storage_begin_mut();
        self.m().end = self.begin;
        self.m().end_of_storage = self.begin.add(INLINE_SIZE_1);
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy> SmallVector<T, 10> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn construct(&self) {
        self.m().begin = self.inline_storage_begin_mut();
        self.m().end = self.begin;
        self.m().end_of_storage = self.begin.add(INLINE_SIZE_10);
    }
}

impl<T: Copy> SmallVector<T, 3> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn construct(&self) {
        self.m().begin = self.inline_storage_begin_mut();
        self.m().end = self.begin;
        self.m().end_of_storage = self.begin.add(INLINE_SIZE_3);
    }
}

impl<T: Copy> SmallVector<T, 5> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn construct(&self) {
        self.m().begin = self.inline_storage_begin_mut();
        self.m().end = self.begin;
        self.m().end_of_storage = self.begin.add(INLINE_SIZE_5);
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, const SIZE: usize> SmallVectorZoneAllocator<T, SIZE> {
    #[inline]
    pub unsafe fn construct<const N: usize>(&self, allocator: ZoneAllocator<T>) {
        self.m().allocator = allocator;
        self.m().begin = self.inline_storage_begin_mut();
        self.m().end = self.begin;
        self.m().end_of_storage = self.begin.add(N);
    }

    /// Constructs a SmallVector with `size` elements. These elements will be
    /// default-initialized(!), differently to e.g. `std::vector`. If
    /// value-initialization is desired, use the constructor overload with an
    /// explicit `initial_value` instead.
    #[inline(always)]
    pub unsafe fn construct_with_size<const N: usize>(&self, size: usize, allocator: ZoneAllocator<T>)
    where
        Self: Resize_2,
    {
        self.m().allocator = allocator;
        self.m().begin = self.inline_storage_begin_mut();
        self.m().end = self.begin;
        self.m().end_of_storage = self.begin.add(N);
        <Self as Resize_2>::resize(self, size);
    }

    #[inline]
    pub unsafe fn construct_move<const N: usize>(&self, other: Ptr<Self>)
    where
        Self: AssignMove,
    {
        self.m().allocator = other.allocator;
        self.m().begin = self.inline_storage_begin_mut();
        self.m().end = self.begin;
        self.m().end_of_storage = self.begin.add(N);
        <Self as AssignMove>::assign_move(self, other);
    }

    #[inline]
    pub unsafe fn data(&self) -> Ptr<T> { self.begin }

    #[inline]
    pub unsafe fn begin_mut(&self) -> Ptr<T> { self.begin }

    #[inline]
    pub unsafe fn begin(&self) -> Ptr<T> { self.begin }

    #[inline]
    pub unsafe fn end_mut(&self) -> Ptr<T> { self.end }

    #[inline]
    pub unsafe fn end(&self) -> Ptr<T> { self.end }

    #[inline]
    pub unsafe fn rbegin(&self) -> reverse_iterator<Ptr<T>> { make_reverse_iterator(self.end) }

    #[inline]
    pub unsafe fn rend(&self) -> reverse_iterator<Ptr<T>> { make_reverse_iterator(self.begin) }

    #[inline]
    pub unsafe fn size(&self) -> usize { rt::ptr_diff(self.end, self.begin) as usize }

    #[inline]
    pub unsafe fn empty(&self) -> bool { self.end == self.begin }

    #[inline]
    pub unsafe fn capacity(&self) -> usize { rt::ptr_diff(self.end_of_storage, self.begin) as usize }

    #[inline]
    // DCHECK_NE(0, size());
    pub unsafe fn back_mut(&self) -> Ptr<T> { self.end.offset(-1) }

    #[inline]
    // DCHECK_NE(0, size());
    pub unsafe fn back(&self) -> Ptr<T> { self.end.offset(-1) }

    #[inline]
    // DCHECK_GT(size(), index);
    pub unsafe fn index_mut(&self, index: usize) -> Ptr<T> { self.begin.add(index) }

    #[inline]
    pub unsafe fn emplace_back(&self, args: Ptr<T>) {
        if self.end == self.end_of_storage {
            self.grow_and_emplace_back(args);
            return;
        }
        self.emplace_back_unchecked(args);
    }

    #[inline]
    pub unsafe fn push_back(&self, mut x: T) {
        if self.end == self.end_of_storage {
            self.grow_and_push_back(x);
            return;
        }
        self.emplace_back_unchecked(x.p());
    }

    #[inline]
    pub unsafe fn pop_back(&self, count: usize) {
        // DCHECK_GE(size(), count);
        self.m().end = self.end.offset((count as isize).wrapping_neg());
    }

    #[inline]
    pub unsafe fn insert_pos(&self, mut pos: Ptr<T>, begin: Ptr<T>, end: Ptr<T>) -> Ptr<T>
    where
        Self: Resize_2,
    {
        // DCHECK_LE(pos, end);
        let offset = rt::ptr_diff(pos, self.begin) as usize;
        let count = distance(begin, end) as usize;
        let old_size = self.size();
        <Self as Resize_2>::resize(self, old_size.wrapping_add(count));
        pos = self.begin.add(offset);
        let old_end = self.begin.add(old_size);
        // DCHECK_LE(old_end, end);
        move_backward(pos, old_end, self.end);
        copy::<_, _, T>(begin, end, pos);
        pos
    }

    /// Resizes the SmallVector to the provided `new_size`. If `new_size` is larger
    /// than the current size, the new elements will not be default-initialized,
    /// (meaning the objects will only be allocated, not constructed.)
    /// This is only valid if `T` is an implicit lifetime type.
    #[inline]
    pub unsafe fn resize_no_init(&self, new_size: usize) {
        if new_size > self.capacity() {
            self.grow_with_min_capacity(new_size);
        }
        self.m().end = self.begin.add(new_size);
    }

    /// Resizes the SmallVector to the provided `new_size`. If `new_size` is larger
    /// than the current size, the new elements will be default-initialized.
    #[inline]
    pub unsafe fn resize(&self, new_size: usize) {
        if new_size > self.capacity() {
            self.grow_with_min_capacity(new_size);
        }
        let new_end = self.begin.add(new_size);
        self.m().end = new_end;
    }

    #[inline]
    pub unsafe fn resize_2(&self, new_size: usize)
    where
        T: v8_maybe::New,
    {
        if new_size > self.capacity() {
            self.grow_with_min_capacity(new_size);
        }
        let new_end = self.begin.add(new_size);
        if new_end > self.end {
            uninitialized_default_construct(self.end, new_end);
        }
        self.m().end = new_end;
    }

    /// Grows the backing store by a factor of two. Returns the new end of the used
    /// storage (this reduces binary size).
    #[inline(never)]
    pub unsafe fn grow(&self) { self.grow_with_min_capacity(0); }

    #[inline(always)]
    pub unsafe fn emplace_back_unchecked(&self, args: Ptr<T>) {
        let storage = self.end.cast::<rt::c_void>();
        self.m().end = self.end.add(1);
        rt::new_at(storage.cast::<T>(), *args);
    }

    #[inline(never)]
    pub unsafe fn grow_and_emplace_back(&self, args: Ptr<T>) {
        self.grow();
        self.emplace_back_unchecked(args);
    }

    #[inline(never)]
    pub unsafe fn grow_and_push_back(&self, mut x: T) {
        self.grow();
        self.emplace_back_unchecked(x.p());
    }

    /// Grows the backing store by a factor of two, and at least to {min_capacity}.
    #[inline(never)]
    pub unsafe fn grow_with_min_capacity(&self, min_capacity: usize) {
        let in_use = rt::ptr_diff(self.end, self.begin) as usize;
        let new_capacity = bit_ceil(min_capacity.max(2usize.wrapping_mul(self.capacity())));
        let new_storage = self.allocate_dynamic_storage(new_capacity);
        if new_storage.is_null() {
            fatal_oom(OOMType::Process, c"base::SmallVector::Grow".p());
        }
        uninitialized_move(self.begin, self.end, new_storage);
        self.m().begin = new_storage;
        self.m().end = new_storage.add(in_use);
        self.m().end_of_storage = new_storage.add(new_capacity);
    }

    #[inline]
    pub unsafe fn allocate_dynamic_storage(&self, number_of_elements: usize) -> Ptr<T> {
        self.allocator.allocate(number_of_elements)
    }

    #[inline]
    pub unsafe fn is_big(&self) -> bool { self.begin != self.inline_storage_begin() }

    #[inline]
    pub unsafe fn inline_storage_begin_mut(&self) -> Ptr<T> { self.inline_storage.p().cast() }

    #[inline]
    pub unsafe fn inline_storage_begin(&self) -> Ptr<T> { self.inline_storage.p().cast() }
}

impl<T: Copy, const SIZE: usize, U: Copy> SmallVector<T, SIZE, U> {
    #[inline(always)]
    pub unsafe fn construct_with_size<const N: usize>(&self, size: usize, allocator: allocator<T>)
    where
        Self: Resize,
    {
        self.m().begin = self.inline_storage_begin_mut();
        self.m().end = self.begin;
        self.m().end_of_storage = self.begin.add(N);
        <Self as Resize>::resize(self, size);
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn construct_with_init<const N: usize>(&self, init: initializer_list<T>, allocator: allocator<T>) {
        self.m().begin = self.inline_storage_begin_mut();
        self.m().end = self.begin;
        self.m().end_of_storage = self.begin.add(N);
        if init.size() > self.capacity() {
            self.grow_with_min_capacity(init.size());
        }
        // DCHECK_GE(capacity(), init.size());  // Sanity check.
        uninitialized_move(init.begin(), init.end(), self.begin);
        self.m().end = self.begin.add(init.size());
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.free_storage_2(); }

    #[inline]
    pub unsafe fn destroy_2(&self)
    where
        Ptr<T>: DestroyAtScriptData,
    {
        self.free_storage();
    }

    #[inline]
    pub unsafe fn assign(&self, other: Ptr<Self>) -> Ptr<Self> {
        if self.p() == other {
            return self.p();
        }
        let other_size = other.size();
        if self.capacity() < other_size {
            // Create large-enough heap-allocated storage.
            self.free_storage_2();
            self.m().begin = self.allocate_dynamic_storage(other_size);
            self.m().end_of_storage = self.begin.add(other_size);
            uninitialized_copy(other.begin, other.end, self.begin);
        } else {
            copy::<_, _, T>(other.begin, other.end, self.begin);
        }
        self.m().end = self.begin.add(other_size);
        self.p()
    }

    #[inline]
    pub unsafe fn begin_mut(&self) -> Ptr<T> { self.begin }

    #[inline]
    pub unsafe fn end_mut(&self) -> Ptr<T> { self.end }

    #[inline]
    pub unsafe fn rbegin_mut(&self) -> reverse_iterator<Ptr<T>> { make_reverse_iterator(self.end) }

    #[inline]
    pub unsafe fn rend_mut(&self) -> reverse_iterator<Ptr<T>> { make_reverse_iterator(self.begin) }

    #[inline]
    pub unsafe fn size(&self) -> usize { rt::ptr_diff(self.end, self.begin) as usize }

    #[inline]
    pub unsafe fn empty(&self) -> bool { self.end == self.begin }

    #[inline]
    pub unsafe fn capacity(&self) -> usize { rt::ptr_diff(self.end_of_storage, self.begin) as usize }

    #[inline]
    // DCHECK_NE(0, size());
    pub unsafe fn front(&self) -> Ptr<T> { self.begin.add(0) }

    #[inline]
    // DCHECK_NE(0, size());
    pub unsafe fn back_mut(&self) -> Ptr<T> { self.end.offset(-1) }

    #[inline]
    // DCHECK_GT(size(), index);
    pub unsafe fn at_mut(&self, index: usize) -> Ptr<T> { self.begin.add(index) }

    #[inline]
    // DCHECK_GT(size(), index);
    pub unsafe fn index_mut(&self, index: usize) -> Ptr<T> { self.begin.add(index) }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn emplace_back(&self, args: Ptr<T>) {
        if self.end == self.end_of_storage {
            self.grow_and_emplace_back_4(args);
            return;
        }
        self.emplace_back_unchecked(args);
    }

    #[inline]
    pub unsafe fn emplace_back_4<Args0: Copy, V: Copy>(&self, args: Ptr<V>)
    where
        Self: GrowAndEmplaceBack<V, Args0>,
        T: NewWithOther<V>,
    {
        if self.end == self.end_of_storage {
            <Self as GrowAndEmplaceBack<V, Args0>>::grow_and_emplace_back(self, args);
            return;
        }
        self.emplace_back_unchecked_3::<V>(args);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn push_back(&self, mut x: T) {
        if self.end == self.end_of_storage {
            self.grow_and_push_back(x);
            return;
        }
        self.emplace_back_unchecked(x.p());
    }

    #[inline]
    pub unsafe fn pop_back(&self, count: usize) {
        // DCHECK_GE(size(), count);
        self.m().end = self.end.offset((count as isize).wrapping_neg());
    }

    #[inline]
    pub unsafe fn insert(&self, pos: Ptr<T>, value: Ptr<T>) -> Ptr<T>
    where
        Self: Resize,
    {
        self.insert_usize(pos, 1, value)
    }

    #[inline]
    pub unsafe fn insert_usize(&self, mut pos: Ptr<T>, count: usize, value: Ptr<T>) -> Ptr<T>
    where
        Self: Resize,
    {
        // DCHECK_LE(pos, end);
        let offset = rt::ptr_diff(pos, self.begin) as usize;
        let old_size = self.size();
        <Self as Resize>::resize(self, old_size.wrapping_add(count));
        pos = self.begin.add(offset);
        let old_end = self.begin.add(old_size);
        // DCHECK_LE(old_end, end);
        move_backward(pos, old_end, self.end);
        fill_n(pos, count, value);
        pos
    }

    #[inline]
    pub unsafe fn insert_with_end<It: Copy>(&self, mut pos: Ptr<T>, begin: It, end: It) -> Ptr<T>
    where
        It: Distance + UnwrapRange<Ptr<T>>,
        Self: Resize,
        __unwrap_iter_impl<It>: Rewrap<It, Ptr<T>>,
    {
        // DCHECK_LE(pos, end);
        let offset = rt::ptr_diff(pos, self.begin) as usize;
        let count = distance(begin, end) as usize;
        let old_size = self.size();
        <Self as Resize>::resize(self, old_size.wrapping_add(count));
        pos = self.begin.add(offset);
        let old_end = self.begin.add(old_size);
        // DCHECK_LE(old_end, end);
        move_backward(pos, old_end, self.end);
        copy::<_, _, T>(begin, end, pos);
        pos
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn insert_as<Container: Copy, V: Copy, W: Copy>(&self, pos: Ptr<T>, values: V) -> Ptr<T>
    where
        W: Distance + UnwrapRange<Ptr<T>>,
        Self: Resize,
        __unwrap_iter_impl<W>: Rewrap<W, Ptr<T>>,
        V: Begin<W, Container> + End<W, Container>,
    {
        self.insert_with_end::<W>(pos, <V as Begin<W, Container>>::begin(values), <V as End<W, Container>>::end(values))
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn resize_2(&self, new_size: usize)
    where
        T: v8_maybe::New,
    {
        if new_size > self.capacity() {
            self.grow_with_min_capacity(new_size);
        }
        let new_end = self.begin.add(new_size);
        if new_end > self.end {
            uninitialized_default_construct(self.end, new_end);
        }
        self.m().end = new_end;
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn resize(&self, new_size: usize) {
        if new_size > self.capacity() {
            self.grow_with_min_capacity(new_size);
        }
        let new_end = self.begin.add(new_size);
        self.m().end = new_end;
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn resize_with_initial_value(&self, new_size: usize, initial_value: Ptr<T>) {
        if new_size > self.capacity() {
            self.grow_with_min_capacity(new_size);
        }
        let new_end = self.begin.add(new_size);
        if new_end > self.end {
            uninitialized_fill(self.end, new_end, initial_value);
        }
        self.m().end = new_end;
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn reserve(&self, new_capacity: usize) {
        if new_capacity > self.capacity() {
            self.grow_with_min_capacity(new_capacity);
        }
    }

    /// Clear without reverting back to inline storage.
    #[inline]
    pub unsafe fn clear(&self) { self.m().end = self.begin; }

    #[inline]
    pub unsafe fn clear_2(&self)
    where
        Ptr<T>: DestroyAtScriptData,
    {
        destroy(self.begin, self.end);
        self.m().end = self.begin;
    }

    #[cfg(feature = "v8")]
    #[inline(never)]
    pub unsafe fn grow(&self) { self.grow_with_min_capacity(0); }

    #[inline(always)]
    pub unsafe fn emplace_back_unchecked(&self, args: Ptr<T>) {
        let storage = self.end.cast::<rt::c_void>();
        self.m().end = self.end.add(1);
        rt::new_at(storage.cast::<T>(), *args);
    }

    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_3<V: Copy>(&self, args: Ptr<V>)
    where
        T: NewWithOther<V>,
    {
        let storage = self.end.cast::<rt::c_void>();
        self.m().end = self.end.add(1);
        rt::new_at(storage.cast::<T>(), <T as NewWithOther<V>>::new(*args));
    }

    #[cfg(feature = "v8")]
    #[inline(never)]
    pub unsafe fn grow_and_emplace_back_4(&self, args: Ptr<T>) {
        self.grow();
        self.emplace_back_unchecked(args);
    }

    #[cfg(feature = "v8")]
    #[inline(never)]
    pub unsafe fn grow_and_push_back(&self, mut x: T) {
        self.grow();
        self.emplace_back_unchecked(x.p());
    }

    #[cfg(feature = "v8")]
    #[inline(never)]
    pub unsafe fn grow_with_min_capacity(&self, min_capacity: usize) {
        let in_use = rt::ptr_diff(self.end, self.begin) as usize;
        let new_capacity = bit_ceil(min_capacity.max(2usize.wrapping_mul(self.capacity())));
        let new_storage = self.allocate_dynamic_storage(new_capacity);
        if new_storage.is_null() {
            fatal_oom(OOMType::Process, c"base::SmallVector::Grow".p());
        }
        uninitialized_move(self.begin, self.end, new_storage);
        self.free_storage_2();
        self.m().begin = new_storage;
        self.m().end = new_storage.add(in_use);
        self.m().end_of_storage = new_storage.add(new_capacity);
    }

    #[inline]
    pub unsafe fn allocate_dynamic_storage(&self, number_of_elements: usize) -> Ptr<T> {
        self.begin.p().cast::<allocator<T>>().allocate(number_of_elements)
    }

    /// Mostly there is nothing to do, so the test isn't worth a call.
    #[inline(always)]
    pub unsafe fn free_storage_2(&self) {
        if self.is_big() {
            self.free_storage_slow();
        }
    }

    #[inline(always)]
    pub unsafe fn free_storage(&self)
    where
        Ptr<T>: DestroyAtScriptData,
    {
        if self.is_big() || !self.empty() {
            self.free_storage_slow_2();
        }
    }

    #[inline(never)]
    pub unsafe fn free_storage_slow(&self) {
        if self.is_big() {
            self.begin
                .p()
                .cast::<allocator<T>>()
                .deallocate(self.begin, rt::ptr_diff(self.end_of_storage, self.begin) as usize);
        }
    }

    #[inline(never)]
    pub unsafe fn free_storage_slow_2(&self)
    where
        Ptr<T>: DestroyAtScriptData,
    {
        destroy(self.begin, self.end);
        if self.is_big() {
            self.begin
                .p()
                .cast::<allocator<T>>()
                .deallocate(self.begin, rt::ptr_diff(self.end_of_storage, self.begin) as usize);
        }
    }

    /// Clear and go back to inline storage. Dynamic storage is *not* freed. For
    /// internal use only.
    #[inline]
    pub unsafe fn reset_to_inline_storage<const N: usize>(&self) {
        self.m().begin = self.inline_storage_begin_mut();
        self.m().end = self.begin;
        self.m().end_of_storage = self.begin.add(N);
    }

    #[inline]
    pub unsafe fn reset_to_inline_storage_2<const N: usize>(&self)
    where
        Ptr<T>: DestroyAtScriptData,
    {
        if !self.is_big() {
            destroy(self.begin, self.end);
        }
        self.m().begin = self.inline_storage_begin_mut();
        self.m().end = self.begin;
        self.m().end_of_storage = self.begin.add(N);
    }

    #[inline]
    pub unsafe fn is_big(&self) -> bool { self.begin != self.inline_storage_begin() }

    #[inline]
    pub unsafe fn inline_storage_begin_mut(&self) -> Ptr<T> { self.inline_storage.p().cast() }

    #[inline]
    pub unsafe fn inline_storage_begin(&self) -> Ptr<T> { self.inline_storage.p().cast() }
}

impl<T: Copy, const SIZE: usize> SmallVector<T, SIZE> {
    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn construct_with_size_and_initial_value<const N: usize>(
        &self,
        size: usize,
        initial_value: Ptr<T>,
        allocator: allocator<T>,
    ) {
        self.m().begin = self.inline_storage_begin_mut();
        self.m().end = self.begin;
        self.m().end_of_storage = self.begin.add(N);
        self.resize_with_initial_value(size, initial_value);
    }

    #[inline]
    pub unsafe fn construct_copy<const N: usize>(&self, other: Ptr<Self>) {
        self.m().begin = self.inline_storage_begin_mut();
        self.m().end = self.begin;
        self.m().end_of_storage = self.begin.add(N);
        self.assign(other);
    }

    #[inline]
    pub unsafe fn construct_move<const N: usize, const M: usize>(&self, other: Ptr<Self>) {
        self.m().begin = self.inline_storage_begin_mut();
        self.m().end = self.begin;
        self.m().end_of_storage = self.begin.add(N);
        self.assign_move::<M, N>(other);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn construct_move_small_vector_move<const N: usize>(&self, other: Ptr<Self>) {
        self.m().begin = self.inline_storage_begin_mut();
        self.m().end = self.begin;
        self.m().end_of_storage = self.begin.add(N);
        self.assign_move_small_vector_move::<N>(other);
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn construct_with_init_span_span<const N: usize>(&self, init: span<T>, allocator: allocator<T>) {
        self.m().begin = self.inline_storage_begin_mut();
        self.m().end = self.begin;
        self.m().end_of_storage = self.begin.add(N);
        if init.size() > self.capacity() {
            self.grow_with_min_capacity(init.size());
        }
        // DCHECK_GE(capacity(), init.size());  // Sanity check.
        uninitialized_copy(init.begin(), init.end(), self.begin);
        self.m().end = self.begin.add(init.size());
    }

    #[inline]
    pub unsafe fn assign_move<const N: usize, const M: usize>(&self, other: Ptr<Self>) -> Ptr<Self> {
        if self.p() == other {
            return self.p();
        }
        if other.is_big() {
            self.free_storage_2();
            self.m().begin = other.begin;
            self.m().end = other.end;
            self.m().end_of_storage = other.end_of_storage;
        } else {
            // DCHECK_GE(capacity(), other.size());  // Sanity check.
            let other_size = other.size();
            // Ranges cannot overlap and we can just emit a trivial memcpy. There is
            // always room for as much as fits inline, and a few words are copied
            // faster than counted.
            rt::memcpy_inline(
                self.begin.cast::<rt::c_void>(),
                other.begin.cast::<rt::c_void>(),
                rt::len(self.inline_storage.p().cast::<[i8; N]>()),
            );
            self.m().end = self.begin.add(other_size);
        }
        other.reset_to_inline_storage::<M>();
        self.p()
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn assign_move_small_vector_move<const N: usize>(&self, other: Ptr<Self>) -> Ptr<Self> {
        if self.p() == other {
            return self.p();
        }
        if other.is_big() {
            self.free_storage_2();
            self.m().begin = other.begin;
            self.m().end = other.end;
            self.m().end_of_storage = other.end_of_storage;
        } else {
            // DCHECK_GE(capacity(), other.size());  // Sanity check.
            let other_size = other.size();
            // Ranges cannot overlap and we can just emit a trivial memcpy. There is
            // always room for as much as fits inline, and a few words are copied
            // faster than counted.
            mem_copy(self.begin.cast(), other.begin.cast(), other_size.wrapping_mul(size_of::<T>()));
            self.m().end = self.begin.add(other_size);
        }
        other.reset_to_inline_storage::<N>();
        self.p()
    }

    #[inline]
    pub unsafe fn data_mut(&self) -> Ptr<T> { self.begin }

    #[inline]
    pub unsafe fn data(&self) -> Ptr<T> { self.begin }

    #[inline]
    pub unsafe fn begin(&self) -> Ptr<T> { self.begin }

    #[inline]
    pub unsafe fn end(&self) -> Ptr<T> { self.end }

    #[inline]
    // DCHECK_NE(0, size());
    pub unsafe fn back(&self) -> Ptr<T> { self.end.offset(-1) }

    #[inline]
    // DCHECK_GT(size(), index);
    pub unsafe fn at(&self, index: usize) -> Ptr<T> { self.begin.add(index) }

    #[inline]
    pub unsafe fn index(&self, index: usize) -> Ptr<T> { self.at(index) }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn emplace_back_3<Args1: Copy, U: Copy, V: Copy>(&self, args: Ptr<U>, args_2: Ptr<V>)
    where
        Self: EmplaceBackUnchecked<U, V, Ptr<U>, Args1>,
    {
        if self.end == self.end_of_storage {
            self.grow_and_emplace_back_3::<Args1, U, V>(args, args_2);
            return;
        }
        <Self as EmplaceBackUnchecked<U, V, Ptr<U>, Args1>>::emplace_back_unchecked(self, args, args_2);
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn emplace_back_2<Args0: Copy, Args1: Copy, Args2: Copy, U: Copy, V: Copy>(
        &self,
        args: Ptr<U>,
        args_2: Ptr<Args1>,
        args_3: Ptr<V>,
    ) where
        Self: EmplaceBackUncheckedI32<U, Args1, V, Args0, Args2>,
    {
        if self.end == self.end_of_storage {
            self.grow_and_emplace_back_2::<Args0, Args1, Args2, U, V>(args, args_2, args_3);
            return;
        }
        <Self as EmplaceBackUncheckedI32<U, Args1, V, Args0, Args2>>::emplace_back_unchecked(
            self, args, args_2, args_3,
        );
    }

    #[inline]
    pub unsafe fn insert_initializer_list(&self, pos: Ptr<T>, values: initializer_list<T>) -> Ptr<T>
    where
        Self: Resize,
    {
        self.insert_with_end::<Ptr<T>>(pos, values.begin(), values.end())
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn resize_no_init(&self, new_size: usize) {
        if new_size > self.capacity() {
            self.grow_with_min_capacity(new_size);
        }
        self.m().end = self.begin.add(new_size);
    }

    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_2<U: Copy, V: Copy>(&self, args: Ptr<U>, args_2: Ptr<V>)
    where
        T: NewWithObject<U, V>,
    {
        let storage = self.end.cast::<rt::c_void>();
        self.m().end = self.end.add(1);
        rt::new_at(storage.cast::<T>(), <T as NewWithObject<U, V>>::new(*args, *args_2));
    }

    #[cfg(feature = "v8")]
    #[inline(never)]
    pub unsafe fn grow_and_emplace_back_3<Args1: Copy, U: Copy, V: Copy>(&self, args: Ptr<U>, args_2: Ptr<V>)
    where
        Self: EmplaceBackUnchecked<U, V, Ptr<U>, Args1>,
    {
        self.grow();
        <Self as EmplaceBackUnchecked<U, V, Ptr<U>, Args1>>::emplace_back_unchecked(self, args, args_2);
    }

    #[cfg(feature = "v8")]
    #[inline(never)]
    pub unsafe fn grow_and_emplace_back<U: Copy>(&self, args: Ptr<U>)
    where
        T: NewWithOther<U>,
    {
        self.grow();
        self.emplace_back_unchecked_3::<U>(args);
    }

    #[cfg(feature = "v8")]
    #[inline(never)]
    pub unsafe fn grow_and_emplace_back_2<Args0: Copy, Args1: Copy, Args2: Copy, U: Copy, V: Copy>(
        &self,
        args: Ptr<U>,
        args_2: Ptr<Args1>,
        args_3: Ptr<V>,
    ) where
        Self: EmplaceBackUncheckedI32<U, Args1, V, Args0, Args2>,
    {
        self.grow();
        <Self as EmplaceBackUncheckedI32<U, Args1, V, Args0, Args2>>::emplace_back_unchecked(
            self, args, args_2, args_3,
        );
    }
}

#[cfg(feature = "unittests")]
impl<const SIZE: usize, T: Copy> SmallVector<NonTrivial, SIZE, T> {
    #[inline(always)]
    pub unsafe fn construct_with_init_span<const N: usize>(
        &self,
        init: span<NonTrivial>,
        allocator: allocator<NonTrivial>,
    ) {
        self.m().begin = self.inline_storage_begin_mut();
        self.m().end = self.begin;
        self.m().end_of_storage = self.begin.add(N);
        if init.size() > self.capacity() {
            self.grow_with_min_capacity_usize(init.size());
        }
        // DCHECK_GE(capacity(), init.size());  // Sanity check.
        uninitialized_copy_wrap_iter(init.begin(), init.end(), self.begin);
        self.m().end = self.begin.add(init.size());
    }

    #[inline]
    pub unsafe fn assign_i32(&self, other: Ptr<Self>) -> Ptr<Self> {
        if self.p() == other {
            return self.p();
        }
        let other_size = other.size();
        if self.capacity() < other_size {
            // Create large-enough heap-allocated storage.
            self.free_storage();
            self.m().begin = self.allocate_dynamic_storage(other_size);
            self.m().end_of_storage = self.begin.add(other_size);
            memory::uninitialized_copy(other.begin, other.end, self.begin);
        } else {
            let to_copy = (other_size as isize).min(rt::ptr_diff(self.end, self.begin));
            copy_ptr(other.begin, other.begin.offset(to_copy), self.begin);
            if other.begin.offset(to_copy) < other.end {
                memory::uninitialized_copy(other.begin.offset(to_copy), other.end, self.begin.offset(to_copy));
            } else {
                destroy_n(self.begin.offset(to_copy), self.size().wrapping_sub(to_copy as usize));
            }
        }
        self.m().end = self.begin.add(other_size);
        self.p()
    }

    #[inline]
    pub unsafe fn assign_move_i32<const N: usize>(&self, other: Ptr<Self>) -> Ptr<Self> {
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
            move_ptr::<NonTrivial>(other.begin, other.begin.offset(to_move), self.begin);
            if other.begin.offset(to_move) < other.end {
                memory::uninitialized_move(other.begin.offset(to_move), other.end, self.begin.offset(to_move));
            } else {
                destroy_n(self.begin.offset(to_move), self.size().wrapping_sub(to_move as usize));
            }
            self.m().end = self.begin.add(other_size);
        }
        other.reset_to_inline_storage_2::<N>();
        self.p()
    }

    #[inline]
    pub unsafe fn push_back_i32(&self, x: Ptr<NonTrivial>) {
        if self.end == self.end_of_storage {
            self.grow_and_push_back_i32(Ptr::to(&mut rt::scoped(NonTrivial::new_move(x)).0));
            return;
        }
        self.emplace_back_unchecked_i32(x);
    }

    #[inline]
    pub unsafe fn pop_back_2(&self, count: usize) {
        // DCHECK_GE(size(), count);
        self.m().end = self.end.offset((count as isize).wrapping_neg());
        destroy_n(self.end, count);
    }

    #[inline]
    pub unsafe fn insert_i32(&self, pos: Ptr<NonTrivial>, value: Ptr<NonTrivial>) -> Ptr<NonTrivial> {
        self.insert_usize_i32(pos, 1, value)
    }

    #[inline]
    pub unsafe fn insert_usize_i32(
        &self,
        mut pos: Ptr<NonTrivial>,
        count: usize,
        value: Ptr<NonTrivial>,
    ) -> Ptr<NonTrivial> {
        // DCHECK_LE(pos, end);
        let offset = rt::ptr_diff(pos, self.begin) as usize;
        let old_size = self.size();
        self.resize_3(old_size.wrapping_add(count));
        pos = self.begin.add(offset);
        let old_end = self.begin.add(old_size);
        // DCHECK_LE(old_end, end);
        move_backward_ptr::<NonTrivial>(pos, old_end, self.end);
        algorithm::fill_n(pos, count, value);
        pos
    }

    #[inline]
    pub unsafe fn insert_with_end_i32<It: Copy>(&self, mut pos: Ptr<NonTrivial>, begin: It, end: It) -> Ptr<NonTrivial>
    where
        It: Distance + UnwrapRange<Ptr<NonTrivial>>,
        __unwrap_iter_impl<It>: Rewrap<It, Ptr<NonTrivial>>,
    {
        // DCHECK_LE(pos, end);
        let offset = rt::ptr_diff(pos, self.begin) as usize;
        let count = distance(begin, end) as usize;
        let old_size = self.size();
        self.resize_3(old_size.wrapping_add(count));
        pos = self.begin.add(offset);
        let old_end = self.begin.add(old_size);
        // DCHECK_LE(old_end, end);
        move_backward_ptr::<NonTrivial>(pos, old_end, self.end);
        copy_ptr(begin, end, pos);
        pos
    }

    #[inline]
    pub unsafe fn insert_as_i32(&self, pos: Ptr<NonTrivial>, values: initializer_list<NonTrivial>) -> Ptr<NonTrivial> {
        self.insert_with_end_i32(pos, begin_initializer_list(values), end_initializer_list(values))
    }

    #[inline]
    pub unsafe fn erase_erase_start(
        &self,
        erase_start: Ptr<NonTrivial>,
        erase_end: Ptr<NonTrivial>,
    ) -> Ptr<NonTrivial> {
        // DCHECK_GE(erase_start, begin);
        // DCHECK_LE(erase_start, erase_end);
        // DCHECK_LE(erase_end, end);
        let new_end = move_ptr::<NonTrivial>(erase_end, self.end, erase_start);
        destroy(new_end, self.end);
        self.m().end = new_end;
        erase_start
    }

    #[inline]
    pub unsafe fn resize_3(&self, new_size: usize) {
        if new_size > self.capacity() {
            self.grow_with_min_capacity_usize(new_size);
        }
        let new_end = self.begin.add(new_size);
        if new_end > self.end {
            uninitialized_default_construct(self.end, new_end);
        } else {
            destroy(new_end, self.end);
        }
        self.m().end = new_end;
    }

    #[inline]
    pub unsafe fn resize_with_initial_value_i32(&self, new_size: usize, initial_value: Ptr<NonTrivial>) {
        if new_size > self.capacity() {
            self.grow_with_min_capacity_usize(new_size);
        }
        let new_end = self.begin.add(new_size);
        if new_end > self.end {
            memory::uninitialized_fill(self.end, new_end, initial_value);
        } else {
            destroy(new_end, self.end);
        }
        self.m().end = new_end;
    }

    #[inline]
    pub unsafe fn reserve_usize(&self, new_capacity: usize) {
        if new_capacity > self.capacity() {
            self.grow_with_min_capacity_usize(new_capacity);
        }
    }

    #[inline(never)]
    pub unsafe fn grow_2(&self) { self.grow_with_min_capacity_usize(0); }

    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_i32(&self, args: Ptr<NonTrivial>) {
        let storage = self.end.cast::<rt::c_void>();
        self.m().end = self.end.add(1);
        rt::new_at(storage.cast::<NonTrivial>(), NonTrivial::new_move(args));
    }

    #[inline(never)]
    pub unsafe fn grow_and_emplace_back_i32(&self, args: Ptr<i32>) {
        self.grow_2();
        self.emplace_back_unchecked_3(args);
    }

    #[inline(never)]
    pub unsafe fn grow_and_push_back_i32(&self, x: Ptr<NonTrivial>) {
        self.grow_2();
        self.emplace_back_unchecked_i32(x);
    }

    #[inline(never)]
    pub unsafe fn grow_with_min_capacity_usize(&self, min_capacity: usize) {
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

#[cfg(feature = "v8")]
impl SmallVector<Handle<Object>, 128> {
    #[inline]
    pub unsafe fn emplace_back_handle<T: Copy>(&self, args: Ptr<Handle<T>>)
    where
        Handle<Object>: New<Handle<T>, T>,
    {
        if self.end == self.end_of_storage {
            self.grow_and_emplace_back_handle(args);
            return;
        }
        self.emplace_back_unchecked_handle(args);
    }

    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_handle<T: Copy>(&self, args: Ptr<Handle<T>>)
    where
        Handle<Object>: New<Handle<T>, T>,
    {
        let storage = self.end.cast::<rt::c_void>();
        self.m().end = self.end.add(1);
        rt::new_at(storage.cast::<Handle<Object>>(), <Handle<Object> as New<Handle<T>, T>>::new(*args));
    }

    #[inline(never)]
    pub unsafe fn grow_and_emplace_back_handle<T: Copy>(&self, args: Ptr<Handle<T>>)
    where
        Handle<Object>: New<Handle<T>, T>,
    {
        self.grow();
        self.emplace_back_unchecked_handle(args);
    }
}

#[cfg(feature = "v8")]
impl SmallVectorZoneAllocator<OpIndex, 4> {
    #[inline]
    pub unsafe fn emplace_back_2<T: Copy>(&self, args: Ptr<V<T>>) {
        if self.end == self.end_of_storage {
            self.grow_and_emplace_back_2(args);
            return;
        }
        self.emplace_back_unchecked_2(args);
    }

    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_2<T: Copy>(&self, args: Ptr<V<T>>) {
        let storage = self.end.cast::<rt::c_void>();
        self.m().end = self.end.add(1);
        rt::new_at(storage.cast::<OpIndex>(), args.base);
    }

    #[inline(never)]
    pub unsafe fn grow_and_emplace_back_2<T: Copy>(&self, args: Ptr<V<T>>) {
        self.grow();
        self.emplace_back_unchecked_2(args);
    }
}

#[cfg(feature = "v8")]
impl SmallVectorZoneAllocator<Ptr<Tree>, 8> {
    #[inline]
    pub unsafe fn emplace_back_2<T: Copy>(&self, args: Ptr<Ptr<T>>) {
        if self.end == self.end_of_storage {
            self.grow_and_emplace_back_2(args);
            return;
        }
        self.emplace_back_unchecked_2(args);
    }

    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_2<T: Copy>(&self, args: Ptr<Ptr<T>>) {
        let storage = self.end.cast::<rt::c_void>();
        self.m().end = self.end.add(1);
        rt::new_at(storage.cast::<Ptr<Tree>>(), (*args).cast::<Tree>());
    }

    #[inline(never)]
    pub unsafe fn grow_and_emplace_back_2<T: Copy>(&self, args: Ptr<Ptr<T>>) {
        self.grow();
        self.emplace_back_unchecked_2(args);
    }
}

#[cfg(feature = "v8")]
impl SmallVectorZoneAllocator<LiftoffVarState, 16> {
    #[inline]
    pub unsafe fn emplace_back_ref<T: Copy>(&self, args: Ptr<ValueKind>, args_2: Ptr<T>, args_3: Ptr<i32>)
    where
        LiftoffVarState: NewWithKind<T>,
    {
        if self.end == self.end_of_storage {
            self.grow_and_emplace_back_ref(args, args_2, args_3);
            return;
        }
        self.emplace_back_unchecked_ref(args, args_2, args_3);
    }

    #[inline]
    pub unsafe fn emplace_back_i32(&self, args: Ptr<ValueKind>, args_2: Ptr<i32>) {
        if self.end == self.end_of_storage {
            self.grow_and_emplace_back_i32(args, args_2);
            return;
        }
        self.emplace_back_unchecked_i32(args, args_2);
    }

    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_ref<T: Copy>(&self, args: Ptr<ValueKind>, args_2: Ptr<T>, args_3: Ptr<i32>)
    where
        LiftoffVarState: NewWithKind<T>,
    {
        let storage = self.end.cast::<rt::c_void>();
        self.m().end = self.end.add(1);
        rt::new_at(
            storage.cast::<LiftoffVarState>(),
            <LiftoffVarState as NewWithKind<T>>::new(*args, *args_2, *args_3),
        );
    }

    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_i32(&self, args: Ptr<ValueKind>, args_2: Ptr<i32>) {
        let storage = self.end.cast::<rt::c_void>();
        self.m().end = self.end.add(1);
        rt::new_at(storage.cast::<LiftoffVarState>(), LiftoffVarState::new(*args, *args_2));
    }

    #[inline(never)]
    pub unsafe fn grow_and_emplace_back_ref<T: Copy>(&self, args: Ptr<ValueKind>, args_2: Ptr<T>, args_3: Ptr<i32>)
    where
        LiftoffVarState: NewWithKind<T>,
    {
        self.grow();
        self.emplace_back_unchecked_ref(args, args_2, args_3);
    }

    #[inline(never)]
    pub unsafe fn grow_and_emplace_back_i32(&self, args: Ptr<ValueKind>, args_2: Ptr<i32>) {
        self.grow();
        self.emplace_back_unchecked_i32(args, args_2);
    }
}

impl<const SIZE: usize, T: Copy> SmallVector<i32, SIZE, T> {
    #[inline]
    pub unsafe fn erase_erase_start(&self, erase_start: Ptr<i32>, erase_end: Ptr<i32>) -> Ptr<i32> {
        // DCHECK_GE(erase_start, begin);
        // DCHECK_LE(erase_start, erase_end);
        // DCHECK_LE(erase_end, end);
        let new_end = move_(erase_end, self.end, erase_start);
        self.m().end = new_end;
        erase_start
    }

    #[inline]
    pub unsafe fn erase(&self, pos: Ptr<i32>) -> Ptr<i32> { self.erase_erase_start(pos, pos.add(1)) }
}

#[cfg(feature = "v8")]
impl<const SIZE: usize> SmallVectorZoneAllocator<Ptr<ScheduleGraphNode>, SIZE> {
    #[inline]
    pub unsafe fn erase_with_erase_end(
        &self,
        erase_start: Ptr<Ptr<ScheduleGraphNode>>,
        erase_end: Ptr<Ptr<ScheduleGraphNode>>,
    ) -> Ptr<Ptr<ScheduleGraphNode>> {
        // DCHECK_GE(erase_start, begin);
        // DCHECK_LE(erase_start, erase_end);
        // DCHECK_LE(erase_end, end);
        let new_end = move_(erase_end, self.end, erase_start);
        self.m().end = new_end;
        erase_start
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> SmallVectorZoneAllocator<Ptr<T>, 8> {
    #[inline]
    pub unsafe fn clear(&self) { self.m().end = self.begin; }
}

#[cfg(feature = "v8")]
impl SmallVector<SwitchOpCase, 16> {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_block(
        &self,
        args: Ptr<i32>,
        args_2: Ptr<Ptr<Block>>,
        args_3: Ptr<BranchHint>,
    ) {
        let storage = self.end.cast::<rt::c_void>();
        self.m().end = self.end.add(1);
        rt::new_at(storage.cast::<SwitchOpCase>(), SwitchOpCase::new(*args, *args_2, *args_3));
    }
}

#[cfg(feature = "v8")]
impl CallTargetVector {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_u32(&self, args: Ptr<u32>, args_2: Ptr<u32>) {
        let storage = self.end.cast::<rt::c_void>();
        self.m().end = self.end.add(1);
        rt::new_at(storage.cast::<CallTarget>(), {
            let mut v = rt::room!(CallTarget);
            v.function_index = *args;
            v.call_frequency_percent = *args_2;
            v
        });
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> Construct_2 for SmallVector<T, 4> {
    #[inline(always)]
    unsafe fn construct(&self) { <SmallVector<T, 4>>::construct(self) }
}

#[cfg(feature = "v8")]
impl<T: Copy> Construct_2 for SmallVector<T, 8> {
    #[inline(always)]
    unsafe fn construct(&self) { <SmallVector<T, 8>>::construct(self) }
}

#[cfg(feature = "v8")]
impl<T: Copy> Construct_2 for SmallVector<T, 16> {
    #[inline(always)]
    unsafe fn construct(&self) { <SmallVector<T, 16>>::construct(self) }
}

#[cfg(feature = "v8")]
impl<T: Copy> Construct_2 for SmallVector<T, 32> {
    #[inline(always)]
    unsafe fn construct(&self) { <SmallVector<T, 32>>::construct(self) }
}

#[cfg(feature = "v8")]
impl<T: Copy> Construct_2 for SmallVector<T, 1> {
    #[inline(always)]
    unsafe fn construct(&self) { <SmallVector<T, 1>>::construct(self) }
}

#[cfg(feature = "unittests")]
impl<T: Copy> Construct_2 for SmallVector<T, 10> {
    #[inline(always)]
    unsafe fn construct(&self) { <SmallVector<T, 10>>::construct(self) }
}

pub trait Resize: Sized {
    unsafe fn resize(&self, new_size: usize);
}

pub trait Resize_2: Sized {
    unsafe fn resize(&self, new_size: usize);
}

pub trait AssignMove: Sized {
    unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self>;
}

#[cfg(feature = "unittests")]
rt::forward!(SmallVector<i32, 0, i8> as small_vector_unittest::AssignMove<0>: assign_move(&self, other: Ptr<SmallVector<i32, 0, i8>>) -> Ptr<SmallVector<i32, 0, i8>> = Self::assign_move);

#[cfg(feature = "v8")]
impl<T: Copy, const SIZE: usize, const N: usize> small_vector_unittest::AssignMove<N> for SmallVector<T, SIZE> {
    #[inline(always)]
    unsafe fn assign_move(&self, other: Ptr<SmallVector<T, SIZE>>) -> Ptr<SmallVector<T, SIZE>> {
        <SmallVector<T, SIZE>>::assign_move_small_vector_move::<N>(self, other)
    }
}

#[cfg(feature = "v8")]
rt::forward!(SmallVectorZoneAllocator<tuple_3<Ptr<ValueNode>>, 8> as AssignMove: assign_move(&self, other: Ptr<SmallVectorZoneAllocator<tuple_3<Ptr<ValueNode>>, 8>>) -> Ptr<SmallVectorZoneAllocator<tuple_3<Ptr<ValueNode>>, 8>> = Self::assign_move);
#[cfg(feature = "v8")]
rt::forward!(SmallVectorZoneAllocator<LiftoffVarState, 16> as AssignMove: assign_move(&self, other: Ptr<SmallVectorZoneAllocator<LiftoffVarState, 16>>) -> Ptr<SmallVectorZoneAllocator<LiftoffVarState, 16>> = Self::assign_move);

pub trait EmplaceBackUnchecked<T, U, Args0, Args1>: Sized {
    unsafe fn emplace_back_unchecked(&self, args: Args0, args_2: Ptr<U>);
}

pub trait EmplaceBackUncheckedI32<T, Args1, U, Args0, Args2>: Sized {
    unsafe fn emplace_back_unchecked(&self, args: Ptr<T>, args_2: Ptr<Args1>, args_3: Ptr<U>);
}

pub trait GrowAndEmplaceBack<T, Args0>: Sized {
    unsafe fn grow_and_emplace_back(&self, args: Ptr<T>);
}

#[cfg(feature = "v8")]
impl<T: Copy> Resize for SmallVector<DecodedLocalEntry<T>, 8> {
    #[inline(always)]
    unsafe fn resize(&self, new_size: usize) { <SmallVector<DecodedLocalEntry<T>, 8>>::resize_2(self, new_size) }
}

#[cfg(feature = "unittests")]
impl<const N: usize, T: Copy> Resize for SmallVector<ImplicitLifetimeNonTrivialConstructor, N, T> {
    #[inline(always)]
    unsafe fn resize(&self, new_size: usize) {
        SmallVector::<ImplicitLifetimeNonTrivialConstructor, N, T>::resize_2(self, new_size)
    }
}

#[cfg(feature = "v8")]
rt::forward!(SmallVector<Vector<u8>, 16> as Resize: resize(&self, new_size: usize) = <SmallVector<Vector<u8>, 16>>::resize_2);
#[cfg(feature = "v8")]
rt::forward!(SmallVector<FuncNameInferrerName, 8> as Resize: resize(&self, new_size: usize) = <SmallVector<FuncNameInferrerName, 8>>::resize_2);

#[cfg(feature = "v8")]
impl<const N: usize> Resize for SmallVector<Handle<Object>, N> {
    #[inline(always)]
    unsafe fn resize(&self, new_size: usize) { <SmallVector<Handle<Object>, N>>::resize_2(self, new_size) }
}

#[cfg(feature = "v8")]
rt::forward!(SmallVector<JsonProperty, 32> as Resize: resize(&self, new_size: usize) = <SmallVector<JsonProperty, 32>>::resize_2);

#[cfg(feature = "v8")]
impl<const N: usize> Resize for SmallVector<OpIndex, N> {
    #[inline(always)]
    unsafe fn resize(&self, new_size: usize) { <SmallVector<OpIndex, N>>::resize_2(self, new_size) }
}

#[cfg(feature = "v8")]
impl<const N: usize> Resize for SmallVector<ValueType, N> {
    #[inline(always)]
    unsafe fn resize(&self, new_size: usize) { <SmallVector<ValueType, N>>::resize_2(self, new_size) }
}

#[cfg(feature = "v8")]
rt::forward!(SmallVectorZoneAllocator<bool, 32> as Resize_2: resize(&self, new_size: usize) = Self::resize);
#[cfg(feature = "v8")]
rt::forward!(SmallVectorZoneAllocator<Ptr<ScheduleGraphNode>, 8> as Resize_2: resize(&self, new_size: usize) = Self::resize);
#[cfg(feature = "v8")]
rt::forward!(SmallVector<i8, 128> as Resize: resize(&self, new_size: usize) = <SmallVector<i8, 128>>::resize);

#[cfg(feature = "v8")]
impl<T: Copy, const N: usize> Resize for SmallVector<Ptr<T>, N> {
    #[inline(always)]
    unsafe fn resize(&self, new_size: usize) { <SmallVector<Ptr<T>, N>>::resize(self, new_size) }
}

#[cfg(feature = "v8")]
impl<const N: usize> Resize for SmallVector<f64, N> {
    #[inline(always)]
    unsafe fn resize(&self, new_size: usize) { <SmallVector<f64, N>>::resize(self, new_size) }
}

#[cfg(feature = "v8")]
rt::forward!(SmallVector<f32, 16> as Resize: resize(&self, new_size: usize) = <SmallVector<f32, 16>>::resize);

#[cfg(feature = "v8")]
impl<const N: usize, T: Copy> Resize for SmallVector<i32, N, T> {
    #[inline(always)]
    unsafe fn resize(&self, new_size: usize) { SmallVector::<i32, N, T>::resize(self, new_size) }
}

#[cfg(feature = "v8")]
impl<const N: usize> Resize for SmallVector<u8, N> {
    #[inline(always)]
    unsafe fn resize(&self, new_size: usize) { <SmallVector<u8, N>>::resize(self, new_size) }
}

#[cfg(feature = "v8")]
rt::forward!(SmallVector<u32, 16> as Resize: resize(&self, new_size: usize) = <SmallVector<u32, 16>>::resize);

#[cfg(feature = "v8")]
impl<const N: usize> Resize for SmallVector<usize, N> {
    #[inline(always)]
    unsafe fn resize(&self, new_size: usize) { <SmallVector<usize, N>>::resize(self, new_size) }
}

#[cfg(feature = "v8")]
rt::forward!(SmallVector<UseCounterFeature, 8> as Resize: resize(&self, new_size: usize) = <SmallVector<UseCounterFeature, 8>>::resize);
#[cfg(feature = "v8")]
rt::forward!(SmallVector<UsedNode, 32> as Resize: resize(&self, new_size: usize) = <SmallVector<UsedNode, 32>>::resize);

#[cfg(feature = "unittests")]
impl<const SIZE: usize, T: Copy> Resize for SmallVector<NonTrivial, SIZE, T> {
    #[inline(always)]
    unsafe fn resize(&self, new_size: usize) { SmallVector::<NonTrivial, SIZE, T>::resize_3(self, new_size) }
}

#[cfg(feature = "v8")]
rt::forward!(SmallVectorZoneAllocator<OpIndex, 16> as Resize_2: resize(&self, new_size: usize) = Self::resize_2);
#[cfg(feature = "v8")]
rt::forward!(SmallVectorZoneAllocator<Interval, 1> as Resize_2: resize(&self, new_size: usize) = Self::resize_2);

pub trait New<T, S>: Sized {
    unsafe fn new(handle: T) -> Self;
}

pub trait NewWithObject<T, U>: Sized {
    unsafe fn new(object: T, isolate: U) -> Self;
}

pub trait NewWithOther<T>: Sized {
    unsafe fn new(other: T) -> Self;
}

#[cfg(feature = "v8")]
pub trait NewWithKind<T>: Sized {
    unsafe fn new(kind: ValueKind, r: T, offset: i32) -> LiftoffVarState;
}

rt::forward!(SmallVector<AddressRegion, 1> as EmplaceBackUnchecked<usize, usize, Ptr<usize>, usize>: emplace_back_unchecked(&self, args: Ptr<usize>, args_2: Ptr<usize>) = <SmallVector<AddressRegion, 1>>::emplace_back_unchecked_2::<usize, usize>);
#[cfg(feature = "v8")]
rt::forward!(SmallVector<JsonProperty, 32> as EmplaceBackUnchecked<JsonString, Handle<Object>, Ptr<JsonString>, Ptr<Handle<Object>>>: emplace_back_unchecked(&self, args: Ptr<JsonString>, args_2: Ptr<Handle<Object>>) = <SmallVector<JsonProperty, 32>>::emplace_back_unchecked_2::<JsonString, Handle<Object>>);

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> EmplaceBackUncheckedI32<i32, Ptr<Block>, BranchHint, T, U> for SmallVector<SwitchOpCase, 16> {
    #[inline(always)]
    unsafe fn emplace_back_unchecked(&self, args: Ptr<i32>, args_2: Ptr<Ptr<Block>>, args_3: Ptr<BranchHint>) {
        <SmallVector<SwitchOpCase, 16>>::emplace_back_unchecked_block(self, args, args_2, args_3)
    }
}

#[cfg(feature = "v8")]
rt::forward!(SmallVector<SwitchOpCase, 16> as EmplaceBackUncheckedI32<u32, Ptr<Block>, BranchHint, Ptr<u32>, Ptr<BranchHint>>: emplace_back_unchecked(&self, args: Ptr<u32>, args_2: Ptr<Ptr<Block>>, args_3: Ptr<BranchHint>) = Self::emplace_back_unchecked_block_u32);
#[cfg(feature = "v8")]
rt::forward!(SmallVector<DotCandidate, 2> as EmplaceBackUncheckedI32<OpIndex, V<Simd128>, V<Simd128>, OpIndex, V<Simd128>>: emplace_back_unchecked(&self, args: Ptr<OpIndex>, args_2: Ptr<V<Simd128>>, args_3: Ptr<V<Simd128>>) = Self::emplace_back_unchecked_simd128);
#[cfg(feature = "v8")]
rt::forward!(SmallVector<ExceptionHandlerTrampolineBuilderMove, 16> as EmplaceBackUnchecked<ValueLocation, Ptr<ValueNode>, Ptr<ValueLocation>, Ptr<Ptr<ValueNode>>>: emplace_back_unchecked(&self, args: Ptr<ValueLocation>, args_2: Ptr<Ptr<ValueNode>>) = Self::emplace_back_unchecked_value_node);

#[cfg(feature = "v8")]
impl<T: Copy> EmplaceBackUnchecked<u32, u32, Ptr<u32>, T> for CallTargetVector {
    #[inline(always)]
    unsafe fn emplace_back_unchecked(&self, args: Ptr<u32>, args_2: Ptr<u32>) {
        CallTargetVector::emplace_back_unchecked_u32(self, args, args_2)
    }
}

#[cfg(feature = "unittests")]
impl<const SIZE: usize, T: Copy> GrowAndEmplaceBack<i32, i32> for SmallVector<NonTrivial, SIZE, T> {
    #[inline(always)]
    unsafe fn grow_and_emplace_back(&self, args: Ptr<i32>) {
        SmallVector::<NonTrivial, SIZE, T>::grow_and_emplace_back_i32(self, args)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, V: Copy> GrowAndEmplaceBack<DirectHandle<T, U>, V>
    for SmallVector<DirectHandleUnchecked<T, U>, 8>
{
    #[inline(always)]
    unsafe fn grow_and_emplace_back(&self, args: Ptr<DirectHandle<T, U>>) {
        <SmallVector<DirectHandleUnchecked<T, U>, 8>>::grow_and_emplace_back::<DirectHandle<T, U>>(self, args)
    }
}

#[cfg(feature = "v8")]
rt::forward!(SmallVector<JsonProperty, 32> as GrowAndEmplaceBack<JsonString, JsonString>: grow_and_emplace_back(&self, args: Ptr<JsonString>) = <SmallVector<JsonProperty, 32>>::grow_and_emplace_back::<JsonString>);
