// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/small-vector.h

use crate::experimental::fuzztests::modules_fuzztest;
use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::experimental::redline::base::json_parser::ConstructCopy;
use crate::experimental::redline::fast::scope::New;
use crate::include::v8_local_handle::{Data, Size};
use crate::lib::iterator;
use crate::lib::algorithm::{
    CopyTrivialImpl, Rewrap, UnwrapRange, __unwrap_iter_impl, copy, copy_ptr, copy_ptr_2, fill_n, fill_n_ptr, move_,
    move_backward, move_backward_ptr, move_backward_ptr_2, move_ptr,
};
use crate::lib::bit::bit_ceil;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{
    Distance, Distance_2, __wrap_iter, begin_initializer_list, distance, distance_4, end_initializer_list,
    make_reverse_iterator, reverse_iterator,
};
use crate::lib::memory::{
    allocator, destroy, destroy_n, uninitialized_copy, uninitialized_default_construct, uninitialized_fill,
    uninitialized_move, uninitialized_move_2,
};
use crate::lib::span::span;
use crate::lib::tuple::tuple_2;
use crate::lib::utility::pair;
use crate::src::base::address_region::AddressRegion;
use crate::src::base::logging::{OOMType, fatal_oom};
use crate::src::common::globals::BranchHint;
use crate::src::handles::handles::{DirectHandle, DirectHandleUnchecked, Handle, New_2};
#[cfg(feature = "testing")]
use crate::test_::inspector::task_runner::TaskRunner;
#[cfg(feature = "unittests")]
use crate::lib::algorithm::copy_i32;
#[cfg(feature = "unittests")]
use crate::test_::unittests::base::small_vector_unittest::{ImplicitLifetimeNonTrivialConstructor, NonTrivial};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::{algorithm, memory};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::memory::uninitialized_copy_i32_non_trivial_ptr;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::src::base::small_vector::INLINE_SIZE_0;
#[cfg(feature = "v8")]
use crate::include::v8_isolate::UseCounterFeature;
#[cfg(feature = "v8")]
use crate::src::base::memcopy::mem_copy;
#[cfg(feature = "v8")]
use crate::src::base::vector::ConstVector;
#[cfg(feature = "v8")]
use crate::src::compiler::backend::instruction_scheduler::ScheduleGraphNode;
#[cfg(feature = "v8")]
use crate::src::compiler::heap_refs::MapRef;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::graph::Block;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::index::{Any, FloatWithBits, OpIndex, V, WordWithBits};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::operations::{PhiOp, SwitchOpCase};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::representations::MemoryRepresentation;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::snapshot_table::SnapshotTableSnapshot;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::wasm_shuffle_reducer::DotCandidate;
#[cfg(feature = "v8")]
use crate::src::copies::base::small_vector::{
    INLINE_SIZE_1, INLINE_SIZE_10, INLINE_SIZE_128, INLINE_SIZE_16, INLINE_SIZE_2, INLINE_SIZE_3, INLINE_SIZE_32,
    INLINE_SIZE_4, INLINE_SIZE_5, INLINE_SIZE_64, INLINE_SIZE_8,
};
#[cfg(feature = "v8")]
use crate::src::deoptimizer::translated_state::TranslatedValue;
#[cfg(feature = "v8")]
use crate::src::execution::frames::FrameSummary;
#[cfg(feature = "v8")]
use crate::src::json::json_parser::{JsonProperty, JsonString};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_basic_block::BasicBlock;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_code_generator::ExceptionHandlerTrampolineBuilderMove;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_ir::{Field, PropertyKey, ValueNode};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_kna_map::{
    KnaMapLeafNode, KnaMapLeafNode_2, KnaMapTreeNodeBase, KnaMapValueNodePtrValueNodePtr,
};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_known_node_aspects::{AvailableExpression, NodeInfo};
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_regalloc_node_info::ValueLocation;
#[cfg(feature = "v8")]
use crate::src::maglev::turbolev_escape_analysis::ObjectField;
#[cfg(feature = "v8")]
use crate::src::objects::bigint::BigInt;
#[cfg(feature = "v8")]
use crate::src::objects::heap_number::HeapNumber;
#[cfg(feature = "v8")]
use crate::src::objects::heap_object::HeapObject;
#[cfg(feature = "v8")]
use crate::src::objects::instance_type::InstanceType;
#[cfg(feature = "v8")]
use crate::src::objects::js_generator::JSGeneratorObject;
#[cfg(feature = "v8")]
use crate::src::objects::map::Map;
#[cfg(feature = "v8")]
use crate::src::objects::objects::Object;
#[cfg(feature = "v8")]
use crate::src::objects::oddball::Boolean;
#[cfg(feature = "v8")]
use crate::src::objects::smi::Smi;
#[cfg(feature = "v8")]
use crate::src::objects::string::{InternalizedString, String};
#[cfg(feature = "v8")]
use crate::src::objects::tagged::Tagged;
#[cfg(feature = "v8")]
use crate::src::objects::union::{UnionHeapNumberBigInt, UnionHeapNumberUndefined};
#[cfg(feature = "v8")]
use crate::src::parsing::func_name_inferrer::FuncNameInferrerName;
#[cfg(feature = "v8")]
use crate::src::regexp::regexp_ast::{Interval, Tree};
#[cfg(feature = "v8")]
use crate::src::wasm::baseline::liftoff_varstate;
#[cfg(feature = "v8")]
use crate::src::wasm::baseline::liftoff_varstate::LiftoffVarState;
#[cfg(feature = "v8")]
use crate::src::wasm::decoder::{FullValidationTag, NoValidationTag};
#[cfg(feature = "v8")]
use crate::src::wasm::function_body_decoder_impl::DecodedLocalEntry;
#[cfg(feature = "v8")]
use crate::src::wasm::value_type::{ValueKind, ValueType};
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_module::CallTarget;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_objects::WasmFuncRef;
#[cfg(feature = "v8")]
use crate::src::zone::zone_allocator::ZoneAllocator;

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
pub type SmallVectorDecodedLocalEntry_2 = SmallVector<DecodedLocalEntry<FullValidationTag>, 8>;

#[cfg(feature = "v8")]
pub type SmallVectorDecodedLocalEntry = SmallVector<DecodedLocalEntry<NoValidationTag>, 8>;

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

pub type SmallVectorI32Allocator = SmallVector<i32, 0, i8>;

#[cfg(feature = "v8")]
pub type SmallVectorPhiOp = SmallVector<pair<*const PhiOp, OpIndex>, 16>;

#[cfg(feature = "v8")]
pub type SmallVectorInstanceType = SmallVector<pair<InstanceType, MapRef>, 3>;

#[cfg(feature = "v8")]
pub type SmallVectorValueNodePtrPairZoneAllocator = SmallVectorZoneAllocator<pair<*mut ValueNode, Field>, 8>;

#[cfg(feature = "v8")]
pub type SmallVectorValueNodePtrTupleZoneAllocator = SmallVectorZoneAllocator<tuple_2<*mut ValueNode, i32>, 8>;

#[cfg(feature = "unittests")]
pub type SmallVectorImplicitLifetimeNonTrivialConstructor = SmallVector<ImplicitLifetimeNonTrivialConstructor, 0, i8>;

#[cfg(feature = "unittests")]
pub type SmallVectorI32NonTrivialAllocator = SmallVector<NonTrivial, 0, i8>;

#[cfg(feature = "v8")]
pub type SmallVectorU8 = SmallVector<ConstVector<u8>, 16>;

#[cfg(feature = "unittests")]
pub type SmallVectorHeapNumber = SmallVector<DirectHandleUnchecked<HeapNumber>, 10>;

#[cfg(feature = "v8")]
pub type SmallVectorJSGeneratorObject = SmallVector<DirectHandleUnchecked<JSGeneratorObject>, 4>;

#[cfg(feature = "v8")]
pub type SmallVectorMapDirectHandleUncheckedAllocator = SmallVector<DirectHandleUnchecked<Map>, 4>;

#[cfg(feature = "v8")]
pub type SmallVectorObjectDirectHandleUncheckedAllocator4 = SmallVector<DirectHandleUnchecked<Object>, 4>;

#[cfg(feature = "v8")]
pub type SmallVectorObjectDirectHandleUncheckedAllocator8 = SmallVector<DirectHandleUnchecked<Object>, 8>;

#[cfg(feature = "unittests")]
pub type SmallVectorStringDirectHandleUncheckedAllocator10 = SmallVector<DirectHandleUnchecked<String>, 10>;

#[cfg(feature = "v8")]
pub type SmallVectorStringDirectHandleUncheckedAllocator8 = SmallVector<DirectHandleUnchecked<String>, 8>;

#[cfg(feature = "v8")]
pub type SmallVectorJSAny = SmallVector<DirectHandleUnchecked<UnionHeapNumberBigInt>, 8>;

#[cfg(feature = "v8")]
pub type SmallVectorMapHandleAllocator = SmallVector<Handle<Map>, 8>;

#[cfg(feature = "v8")]
pub type SmallVectorObjectHandleAllocator128 = SmallVector<Handle<Object>, 128>;

#[cfg(feature = "v8")]
pub type SmallVectorObjectHandleAllocator16 = SmallVector<Handle<Object>, 16>;

#[cfg(feature = "v8")]
pub type SmallVectorObjectHandleAllocator4 = SmallVector<Handle<Object>, 4>;

#[cfg(feature = "v8")]
pub type SmallVectorMapTaggedAllocator16 = SmallVector<Tagged<Map>, 16>;

#[cfg(feature = "v8")]
pub type SmallVectorMapTaggedAllocator64 = SmallVector<Tagged<Map>, 64>;

#[cfg(feature = "v8")]
pub type SmallVectorStringTaggedAllocator = SmallVector<Tagged<String>, 32>;

#[cfg(feature = "v8")]
pub type SmallVectorSnapshotTableSnapshot4 = SmallVector<SnapshotTableSnapshot<*mut ValueNode, ObjectField>, 4>;

#[cfg(feature = "v8")]
pub type SmallVectorSnapshotTableSnapshot8 = SmallVector<SnapshotTableSnapshot<ValueType>, 8>;

#[cfg(feature = "v8")]
pub type SmallVectorBigInt = SmallVector<V<BigInt>, 2>;

#[cfg(feature = "v8")]
pub type SmallVectorBoolean = SmallVector<V<Boolean>, 2>;

#[cfg(feature = "v8")]
pub type SmallVectorHeapObject = SmallVector<V<HeapObject>, 2>;

#[cfg(feature = "v8")]
pub type SmallVectorInternalizedString = SmallVector<V<InternalizedString>, 2>;

#[cfg(feature = "v8")]
pub type SmallVectorMapVAllocator = SmallVector<V<Map>, 2>;

#[cfg(feature = "v8")]
pub type SmallVectorObjectVAllocator16 = SmallVector<V<Object>, 16>;

#[cfg(feature = "v8")]
pub type SmallVectorObjectVAllocator2 = SmallVector<V<Object>, 2>;

#[cfg(feature = "v8")]
pub type SmallVectorSmiVAllocator = SmallVector<V<Smi>, 2>;

#[cfg(feature = "v8")]
pub type SmallVectorStringVAllocator = SmallVector<V<String>, 2>;

#[cfg(feature = "v8")]
pub type SmallVectorSmiUnionVAllocator = SmallVector<V<UnionHeapNumberUndefined>, 2>;

#[cfg(feature = "v8")]
pub type SmallVectorWasmFuncRef = SmallVector<V<WasmFuncRef>, 2>;

#[cfg(feature = "v8")]
pub type SmallVectorAny = SmallVector<V<Any>, 8>;

#[cfg(feature = "v8")]
pub type SmallVectorFloat64 = SmallVector<V<FloatWithBits<64>>, 2>;

#[cfg(feature = "v8")]
pub type SmallVectorWord32 = SmallVector<V<WordWithBits<32>>, 2>;

#[cfg(feature = "v8")]
pub type SmallVectorWord64 = SmallVector<V<WordWithBits<64>>, 2>;

#[cfg(feature = "unittests")]
pub type SmallVectorLeafNode = SmallVector<*mut KnaMapLeafNode_2<i32, i32>, 64>;

#[cfg(feature = "unittests")]
pub type SmallVectorTreeNodeBase = SmallVector<*mut KnaMapTreeNodeBase<i32, i32>, 64>;

#[cfg(feature = "v8")]
pub type SmallVectorLeafNode_2 = SmallVector<*mut KnaMapLeafNode<u32, AvailableExpression>, 64>;

#[cfg(feature = "v8")]
pub type SmallVectorTreeNodeBase_2 = SmallVector<*mut KnaMapTreeNodeBase<u32, AvailableExpression>, 64>;

#[cfg(feature = "v8")]
pub type SmallVectorLeafNode_3 = SmallVector<*mut KnaMapLeafNode<PropertyKey, KnaMapValueNodePtrValueNodePtr>, 64>;

#[cfg(feature = "v8")]
pub type SmallVectorTreeNodeBase_3 =
    SmallVector<*mut KnaMapTreeNodeBase<PropertyKey, KnaMapValueNodePtrValueNodePtr>, 64>;

#[cfg(feature = "v8")]
pub type SmallVectorLeafNode_4 = SmallVector<*mut KnaMapLeafNode<*mut ValueNode, NodeInfo>, 64>;

#[cfg(feature = "v8")]
pub type SmallVectorTreeNodeBase_4 = SmallVector<*mut KnaMapTreeNodeBase<*mut ValueNode, NodeInfo>, 64>;

#[cfg(feature = "v8")]
pub type SmallVectorLeafNode_5 = SmallVector<*mut KnaMapLeafNode<*mut ValueNode, *mut ValueNode>, 64>;

#[cfg(feature = "v8")]
pub type SmallVectorTreeNodeBase_5 = SmallVector<*mut KnaMapTreeNodeBase<*mut ValueNode, *mut ValueNode>, 64>;

impl<T: Copy> SmallVector<T, 2> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn construct_2(this: *mut Self) {
        (*this).begin = Self::inline_storage_begin(this);
        (*this).end = (*this).begin;
        (*this).end_of_storage = (*this).begin.add(INLINE_SIZE_2);
    }
}

impl<T: Copy> SmallVector<T, 8> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn construct_3(this: *mut Self) {
        (*this).begin = Self::inline_storage_begin(this);
        (*this).end = (*this).begin;
        (*this).end_of_storage = (*this).begin.add(INLINE_SIZE_8);
    }
}

impl<T: Copy> SmallVector<T, 128> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn construct_4(this: *mut Self) {
        (*this).begin = Self::inline_storage_begin(this);
        (*this).end = (*this).begin;
        (*this).end_of_storage = (*this).begin.add(INLINE_SIZE_128);
    }
}

impl<T: Copy> SmallVector<T, 16> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).begin = Self::inline_storage_begin(this);
        (*this).end = (*this).begin;
        (*this).end_of_storage = (*this).begin.add(INLINE_SIZE_16);
    }
}

impl<T: Copy> SmallVector<T, 4> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn construct_5(this: *mut Self) {
        (*this).begin = Self::inline_storage_begin(this);
        (*this).end = (*this).begin;
        (*this).end_of_storage = (*this).begin.add(INLINE_SIZE_4);
    }
}

impl<T: Copy> SmallVector<T, 32> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn construct_6(this: *mut Self) {
        (*this).begin = Self::inline_storage_begin(this);
        (*this).end = (*this).begin;
        (*this).end_of_storage = (*this).begin.add(INLINE_SIZE_32);
    }
}

impl<T: Copy> SmallVector<T, 64> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn construct_7(this: *mut Self) {
        (*this).begin = Self::inline_storage_begin(this);
        (*this).end = (*this).begin;
        (*this).end_of_storage = (*this).begin.add(INLINE_SIZE_64);
    }
}

impl<T: Copy> SmallVector<T, 0, i8> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn construct_8(this: *mut Self) {
        (*this).begin = Self::inline_storage_begin(this);
        (*this).end = (*this).begin;
        (*this).end_of_storage = (*this).begin.add(INLINE_SIZE_0);
    }
}

impl<T: Copy> SmallVector<T, 1> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn construct_9(this: *mut Self) {
        (*this).begin = Self::inline_storage_begin(this);
        (*this).end = (*this).begin;
        (*this).end_of_storage = (*this).begin.add(INLINE_SIZE_1);
    }
}

impl<T: Copy> SmallVector<T, 10> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn construct_10(this: *mut Self) {
        (*this).begin = Self::inline_storage_begin(this);
        (*this).end = (*this).begin;
        (*this).end_of_storage = (*this).begin.add(INLINE_SIZE_10);
    }
}

impl<T: Copy> SmallVector<T, 3> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn construct_11(this: *mut Self) {
        (*this).begin = Self::inline_storage_begin(this);
        (*this).end = (*this).begin;
        (*this).end_of_storage = (*this).begin.add(INLINE_SIZE_3);
    }
}

impl<T: Copy> SmallVector<T, 5> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn construct_12(this: *mut Self) {
        (*this).begin = Self::inline_storage_begin(this);
        (*this).end = (*this).begin;
        (*this).end_of_storage = (*this).begin.add(INLINE_SIZE_5);
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, const SIZE: usize> SmallVectorZoneAllocator<T, SIZE> {
    #[inline]
    pub unsafe fn construct<const N: usize>(this: *mut Self, allocator: ZoneAllocator<T>) {
        (*this).allocator = allocator;
        (*this).begin = Self::inline_storage_begin(this);
        (*this).end = (*this).begin;
        (*this).end_of_storage = (*this).begin.add(N);
    }

    /// Constructs a SmallVector with `size` elements. These elements will be
    /// default-initialized(!), differently to e.g. `std::vector`. If
    /// value-initialization is desired, use the constructor overload with an
    /// explicit `initial_value` instead.
    #[inline(always)]
    pub unsafe fn construct_with_size<const N: usize>(this: *mut Self, size: usize, allocator: ZoneAllocator<T>)
    where
        Self: Resize_2,
    {
        (*this).allocator = allocator;
        (*this).begin = Self::inline_storage_begin(this);
        (*this).end = (*this).begin;
        (*this).end_of_storage = (*this).begin.add(N);
        <Self as Resize_2>::resize(this, size);
    }

    #[inline]
    pub unsafe fn construct_move<const N: usize>(this: *mut Self, other: *mut Self)
    where
        Self: AssignMove_2,
    {
        (*this).allocator = (*other).allocator;
        (*this).begin = Self::inline_storage_begin(this);
        (*this).end = (*this).begin;
        (*this).end_of_storage = (*this).begin.add(N);
        <Self as AssignMove_2>::assign_move(this, other);
    }

    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut T { (*this).begin }

    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut T { (*this).begin }

    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> *const T { (*this).begin }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut T { (*this).end }

    #[inline]
    pub unsafe fn end_const(this: *const Self) -> *const T { (*this).end }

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
    pub unsafe fn back(this: *mut Self) -> *mut T { (*this).end.offset(-1) }

    #[inline]
    pub unsafe fn back_const(this: *const Self) -> *const T { (*this).end.offset(-1) }

    #[inline]
    pub unsafe fn index(this: *mut Self, index: usize) -> *mut T { (*this).begin.add(index) }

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
        It: Distance_2 + UnwrapRange<pair<It, It>> + CopyTrivialImpl<T>,
        Self: Resize_2,
        __unwrap_iter_impl<It>: Rewrap<It, It>,
    {
        let offset = rt::ptr_diff(pos, (*this).begin) as usize;
        let count = distance::<It>(begin, end) as usize;
        let old_size = Self::size(this);
        <Self as Resize_2>::resize(this, old_size.wrapping_add(count));
        pos = (*this).begin.add(offset);
        let old_end = (*this).begin.add(old_size);
        move_backward::<*mut T, 0>(pos, old_end, (*this).end);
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

    /// Resizes the SmallVector to the provided `new_size`. If `new_size` is larger
    /// than the current size, the new elements will be default-initialized.
    #[inline]
    pub unsafe fn resize(this: *mut Self, new_size: usize)
    where
        T: New,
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

    /// Grows the backing store by a factor of two. Returns the new end of the used
    /// storage (this reduces binary size).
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

    /// Grows the backing store by a factor of two, and at least to {min_capacity}.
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
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin as *const T != Self::inline_storage_begin_const(this)
    }

    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut T { &raw mut (*this).inline_storage as *mut T }

    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const T {
        &raw const (*this).inline_storage as *const T
    }
}

impl<T: Copy, const SIZE: usize, U: Copy> SmallVector<T, SIZE, U> {
    #[inline(always)]
    pub unsafe fn construct_with_size<const N: usize>(this: *mut Self, size: usize, allocator: allocator<T>)
    where
        Self: Resize,
    {
        (*this).begin = Self::inline_storage_begin(this);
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
        (*this).begin = Self::inline_storage_begin(this);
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
                size_of::<[i8; N]>(),
            );
            (*this).end = (*this).begin.add(other_size);
        }
        Self::reset_to_inline_storage::<M>(other);
        this
    }

    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut T { (*this).begin }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut T { (*this).end }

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
    pub unsafe fn front(this: *mut Self) -> *mut T { (*this).begin.add(0) }

    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut T { (*this).end.offset(-1) }

    #[inline]
    pub unsafe fn at(this: *mut Self, index: usize) -> *mut T { (*this).begin.add(index) }

    #[inline]
    pub unsafe fn index(this: *mut Self, index: usize) -> *mut T { (*this).begin.add(index) }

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
        T: New_2<V>,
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
        move_backward::<*mut T, 0>(pos, old_end, (*this).end);
        fill_n::<*mut T, usize, T>(pos, count, value);
        pos
    }

    #[inline]
    pub unsafe fn insert_with_end<It: Copy, V: Copy>(this: *mut Self, mut pos: *mut T, begin: It, end: It) -> *mut T
    where
        It: Distance + UnwrapRange<pair<V, V>>,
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
        move_backward::<*mut T, 0>(pos, old_end, (*this).end);
        copy::<It, *mut T, V>(begin, end, pos);
        pos
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn resize_2(this: *mut Self, new_size: usize)
    where
        T: New,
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

    #[cfg(feature = "v8")]
    #[inline(never)]
    pub unsafe fn grow_2(this: *mut Self)
    where
        T: modules_fuzztest::New<*mut T, false, (), (), (), false> + Destroy<(), (), (), 0, 0, 0>,
    {
        Self::grow_with_min_capacity_usize(this, 0);
    }

    #[cfg(feature = "v8")]
    #[inline(never)]
    pub unsafe fn grow(this: *mut Self) { Self::grow_with_min_capacity(this, 0); }

    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_move(this: *mut Self, args: *mut T)
    where
        T: modules_fuzztest::New<*mut T, false, (), (), (), false>,
    {
        let storage = (*this).end as *mut rt::c_void;
        (*this).end = (*this).end.add(1);
        rt::new_at(storage as *mut T, <T as modules_fuzztest::New<*mut T, false, (), (), (), false>>::new(args));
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
        T: New_2<V>,
    {
        let storage = (*this).end as *mut rt::c_void;
        (*this).end = (*this).end.add(1);
        rt::new_at(storage as *mut T, <T as New_2<V>>::new(*args));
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
        T: modules_fuzztest::New<*mut T, false, (), (), (), false> + Destroy<(), (), (), 0, 0, 0>,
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
        (*this).begin = Self::inline_storage_begin(this);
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
        (*this).begin = Self::inline_storage_begin(this);
        (*this).end = (*this).begin;
        (*this).end_of_storage = (*this).begin.add(N);
    }

    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin as *const T != Self::inline_storage_begin_const(this)
    }

    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut T { &raw mut (*this).inline_storage as *mut T }

    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const T {
        &raw const (*this).inline_storage as *const T
    }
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
        (*this).begin = Self::inline_storage_begin(this);
        (*this).end = (*this).begin;
        (*this).end_of_storage = (*this).begin.add(N);
        Self::resize_with_initial_value(this, size, initial_value);
    }

    #[inline]
    pub unsafe fn construct_copy<const N: usize>(this: *mut Self, other: *const Self) {
        (*this).begin = Self::inline_storage_begin(this);
        (*this).end = (*this).begin;
        (*this).end_of_storage = (*this).begin.add(N);
        Self::assign(this, other);
    }

    #[inline]
    pub unsafe fn construct_move<const N: usize, const M: usize>(this: *mut Self, other: *mut Self)
    where
        Self: AssignMove<M>,
    {
        (*this).begin = Self::inline_storage_begin(this);
        (*this).end = (*this).begin;
        (*this).end_of_storage = (*this).begin.add(N);
        <Self as AssignMove<M>>::assign_move(this, other);
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn construct_with_init_initializer_list<const N: usize>(
        this: *mut Self,
        init: initializer_list<T>,
        allocator: allocator<T>,
    ) {
        (*this).begin = Self::inline_storage_begin(this);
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
        (*this).begin = Self::inline_storage_begin(this);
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
            copy_ptr_2::<*mut T, T>((*other).begin, (*other).end, (*this).begin);
        }
        (*this).end = (*this).begin.add(other_size);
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
    pub unsafe fn data(this: *mut Self) -> *mut T { (*this).begin }

    #[inline]
    pub unsafe fn data_const(this: *const Self) -> *const T { (*this).begin }

    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> *const T { (*this).begin }

    #[inline]
    pub unsafe fn end_const(this: *const Self) -> *const T { (*this).end }

    #[inline]
    pub unsafe fn at_const(this: *const Self, index: usize) -> *const T { (*this).begin.add(index) }

    #[inline]
    pub unsafe fn index_const(this: *const Self, index: usize) -> *const T { Self::at_const(this, index) }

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
        Self: EmplaceBackUnchecked_2<U, Args1, V, Args0, Args2>,
    {
        if (*this).end == (*this).end_of_storage {
            Self::grow_and_emplace_back_2::<U, Args1, V, Args0, Args2>(this, args, args_2, args_3);
            return;
        }
        <Self as EmplaceBackUnchecked_2<U, Args1, V, Args0, Args2>>::emplace_back_unchecked(this, args, args_2, args_3);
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
        T: New_2<U>,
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
        Self: EmplaceBackUnchecked_2<U, Args1, V, Args0, Args2>,
    {
        Self::grow(this);
        <Self as EmplaceBackUnchecked_2<U, Args1, V, Args0, Args2>>::emplace_back_unchecked(this, args, args_2, args_3);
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
            uninitialized_copy_i32_non_trivial_ptr((*other).begin, (*other).end, (*this).begin);
        } else {
            let to_copy = (other_size as isize).min(rt::ptr_diff((*this).end, (*this).begin));
            copy_i32::<*mut NonTrivial>((*other).begin, (*other).begin.offset(to_copy), (*this).begin);
            if (*other).begin.offset(to_copy) < (*other).end {
                uninitialized_copy_i32_non_trivial_ptr(
                    (*other).begin.offset(to_copy),
                    (*other).end,
                    (*this).begin.offset(to_copy),
                );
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
            move_ptr::<NonTrivial>((*other).begin, (*other).begin.offset(to_move), (*this).begin);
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
        move_backward_ptr::<NonTrivial>(pos, old_end, (*this).end);
        fill_n_ptr::<NonTrivial>(pos, count, value);
        pos
    }

    #[inline]
    pub unsafe fn insert_with_end_i32_non_trivial_ptr(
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
        move_backward_ptr::<NonTrivial>(pos, old_end, (*this).end);
        algorithm::copy_i32(begin, end, pos);
        pos
    }

    #[inline]
    pub unsafe fn insert_with_end_i32_non_trivial_ptr_wrap_iter(
        this: *mut Self,
        mut pos: *mut NonTrivial,
        begin: __wrap_iter<*mut NonTrivial>,
        end: __wrap_iter<*mut NonTrivial>,
    ) -> *mut NonTrivial {
        let offset = rt::ptr_diff(pos, (*this).begin) as usize;
        let count = distance_4::<__wrap_iter<*mut NonTrivial>, *mut NonTrivial>(begin, end) as usize;
        let old_size = Self::size(this);
        Self::resize_4(this, old_size.wrapping_add(count));
        pos = (*this).begin.add(offset);
        let old_end = (*this).begin.add(old_size);
        move_backward_ptr::<NonTrivial>(pos, old_end, (*this).end);
        copy_i32::<__wrap_iter<*mut NonTrivial>>(begin, end, pos);
        pos
    }

    #[inline]
    pub unsafe fn insert_i32_non_trivial_initializer_list(
        this: *mut Self,
        pos: *mut NonTrivial,
        values: initializer_list<NonTrivial>,
    ) -> *mut NonTrivial {
        Self::insert_with_end_i32_non_trivial_ptr(
            this,
            pos,
            begin_initializer_list::<NonTrivial>(values),
            end_initializer_list::<NonTrivial>(values),
        )
    }

    #[inline]
    pub unsafe fn erase_erase_start_i32(
        this: *mut Self,
        erase_start: *mut NonTrivial,
        erase_end: *mut NonTrivial,
    ) -> *mut NonTrivial {
        let new_end = move_ptr::<NonTrivial>(erase_end, (*this).end, erase_start);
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
impl SmallVectorObjectHandleAllocator128 {
    #[inline]
    pub unsafe fn emplace_back_handle_move<T: Copy>(this: *mut Self, args: *mut Handle<T>) {
        if (*this).end == (*this).end_of_storage {
            Self::grow_and_emplace_back_handle_move::<T>(this, args);
            return;
        }
        Self::emplace_back_unchecked_handle_move::<T>(this, args);
    }

    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_handle_move<T: Copy>(this: *mut Self, args: *mut Handle<T>) {
        let storage = (*this).end as *mut rt::c_void;
        (*this).end = (*this).end.add(1);
        rt::new_at(storage as *mut Handle<Object>, Handle::<Object>::from_handle::<T>(*args));
    }

    #[inline(never)]
    pub unsafe fn grow_and_emplace_back_handle_move<T: Copy>(this: *mut Self, args: *mut Handle<T>) {
        Self::grow(this);
        Self::emplace_back_unchecked_handle_move::<T>(this, args);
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
        LiftoffVarState: liftoff_varstate::New<T>,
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
        LiftoffVarState: liftoff_varstate::New<T>,
    {
        let storage = (*this).end as *mut rt::c_void;
        (*this).end = (*this).end.add(1);
        rt::new_at(
            storage as *mut LiftoffVarState,
            <LiftoffVarState as liftoff_varstate::New<T>>::new(*args, *args_2, *args_3),
        );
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
        LiftoffVarState: liftoff_varstate::New<T>,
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

impl<const SIZE: usize> SmallVector<u8, SIZE> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn insert_with_end_u8<It: Copy>(this: *mut Self, mut pos: *mut u8, begin: It, end: It) -> *mut u8
    where
        It: Distance + UnwrapRange<pair<*const u8, *const u8>>,
        __unwrap_iter_impl<It>: Rewrap<It, *const u8>,
    {
        let offset = rt::ptr_diff(pos, (*this).begin) as usize;
        let count = <It as Distance>::distance(begin, end) as usize;
        let old_size = Self::size(this);
        Self::resize_3(this, old_size.wrapping_add(count));
        pos = (*this).begin.add(offset);
        let old_end = (*this).begin.add(old_size);
        move_backward_ptr_2::<u8>(pos, old_end, (*this).end);
        copy_ptr::<It, u8>(begin, end, pos);
        pos
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn insert_initializer_list(this: *mut Self, pos: *mut u8, values: initializer_list<u8>) -> *mut u8 {
        Self::insert_with_end_u8::<*const u8>(this, pos, values.begin(), values.end())
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn insert_2<T: Copy, Container: Copy>(this: *mut Self, pos: *mut u8, values: T) -> *mut u8
    where
        T: iterator::Begin<__wrap_iter<*const u8>, Container> + iterator::End<__wrap_iter<*const u8>, Container>,
    {
        Self::insert_with_end_u8::<__wrap_iter<*const u8>>(
            this,
            pos,
            <T as iterator::Begin<__wrap_iter<*const u8>, Container>>::begin(values),
            <T as iterator::End<__wrap_iter<*const u8>, Container>>::end(values),
        )
    }
}

impl<const SIZE: usize, T: Copy> SmallVector<i32, SIZE, T> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn insert_i32_initializer_list(
        this: *mut Self,
        pos: *mut i32,
        values: initializer_list<i32>,
    ) -> *mut i32 {
        Self::insert_with_end::<*const i32, *const i32>(
            this,
            pos,
            begin_initializer_list::<i32>(values),
            end_initializer_list::<i32>(values),
        )
    }

    #[inline]
    pub unsafe fn erase_erase_start(this: *mut Self, erase_start: *mut i32, erase_end: *mut i32) -> *mut i32 {
        let new_end = move_::<*mut i32, *mut i32, 0>(erase_end, (*this).end, erase_start);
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
            move_::<*mut *mut ScheduleGraphNode, *mut *mut ScheduleGraphNode, 0>(erase_end, (*this).end, erase_start);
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
impl SmallVector<CallTarget, 4> {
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

pub trait Construct_3: Sized {
    unsafe fn construct(this: *mut Self);
}

pub trait Construct_2: Sized {
    unsafe fn construct(this: *mut Self);
}

#[cfg(feature = "v8")]
impl<T: Copy> Construct_3 for SmallVector<T, 2> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { <SmallVector<T, 2>>::construct_2(this) }
}

#[cfg(feature = "v8")]
impl<T: Copy> Construct_2 for SmallVector<T, 8> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { <SmallVector<T, 8>>::construct_3(this) }
}

#[cfg(feature = "v8")]
impl<T: Copy> Construct_2 for SmallVector<T, 16> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { <SmallVector<T, 16>>::construct(this) }
}

#[cfg(feature = "v8")]
impl<T: Copy> Construct_2 for SmallVector<T, 4> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { <SmallVector<T, 4>>::construct_5(this) }
}

#[cfg(feature = "v8")]
impl<T: Copy> Construct_2 for SmallVector<T, 32> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { <SmallVector<T, 32>>::construct_6(this) }
}

#[cfg(feature = "v8")]
impl<T: Copy> Construct_2 for SmallVector<T, 1> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { <SmallVector<T, 1>>::construct_9(this) }
}

#[cfg(feature = "unittests")]
impl<T: Copy> Construct_2 for SmallVector<T, 10> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { <SmallVector<T, 10>>::construct_10(this) }
}

impl<T: Copy, const SIZE: usize, const N: usize>
    ConstructCopy<*const SmallVector<T, SIZE>, N, (), (), (), (), (), (), (), (), (), (), 0> for SmallVector<T, SIZE>
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        <SmallVector<T, SIZE>>::construct_copy::<N>(this, other)
    }
}

impl<T: Copy, const SIZE: usize, const N: usize, const M: usize>
    ConstructCopy<*mut SmallVector<T, SIZE>, N, (), (), (), (), (), (), (), (), (), (), M> for SmallVector<T, SIZE>
where
    Self: AssignMove<M>,
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, other: *mut Self) {
        <SmallVector<T, SIZE>>::construct_move::<N, M>(this, other)
    }
}

#[cfg(feature = "unittests")]
pub trait Construct: Sized {
    unsafe fn construct(this: *mut Self, init: span<NonTrivial, *const NonTrivial>, allocator: allocator<NonTrivial>);
}

#[cfg(feature = "unittests")]
impl Construct for SmallVectorI32NonTrivialAllocator {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, init: span<NonTrivial, *const NonTrivial>, allocator: allocator<NonTrivial>) {
        SmallVectorI32NonTrivialAllocator::construct_with_init_span_0(this, init, allocator)
    }
}

#[cfg(feature = "unittests")]
impl Construct for SmallVector<NonTrivial, 10> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, init: span<NonTrivial, *const NonTrivial>, allocator: allocator<NonTrivial>) {
        <SmallVector<NonTrivial, 10>>::construct_with_init_span_10(this, init, allocator)
    }
}

impl<T: Copy, const SIZE: usize, U: Copy> Destroy<(), (), (), 0, 0, 0> for SmallVector<T, SIZE, U> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { SmallVector::<T, SIZE, U>::destroy(this) }
}

pub trait AssignMove<const N: usize>: Sized {
    unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self;
}

pub trait AssignMove_2: Sized {
    unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self;
}

#[cfg(feature = "v8")]
impl<T: Copy, const N: usize> AssignMove<N> for SmallVector<T, 4> {
    #[inline(always)]
    unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        <SmallVector<T, 4>>::assign_move::<N, { INLINE_SIZE_4 }>(this, other)
    }
}

#[cfg(feature = "unittests")]
impl AssignMove<0> for SmallVectorI32Allocator {
    #[inline(always)]
    unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        SmallVectorI32Allocator::assign_move::<0, { INLINE_SIZE_0 }>(this, other)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, const N: usize> AssignMove<N> for SmallVector<T, 1> {
    #[inline(always)]
    unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        <SmallVector<T, 1>>::assign_move::<N, { INLINE_SIZE_1 }>(this, other)
    }
}

#[cfg(feature = "v8")]
impl AssignMove<0> for SmallVector<u8, 8> {
    #[inline(always)]
    unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        <SmallVector<u8, 8>>::assign_move::<8, { INLINE_SIZE_8 }>(this, other)
    }
}

#[cfg(feature = "v8")]
impl AssignMove<0> for SmallVector<UseCounterFeature, 8> {
    #[inline(always)]
    unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        <SmallVector<UseCounterFeature, 8>>::assign_move::<32, { INLINE_SIZE_8 }>(this, other)
    }
}

#[cfg(feature = "testing")]
impl AssignMove<0> for SmallVector<*mut TaskRunner, 2> {
    #[inline(always)]
    unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        <SmallVector<*mut TaskRunner, 2>>::assign_move::<16, { INLINE_SIZE_2 }>(this, other)
    }
}

#[cfg(feature = "v8")]
impl AssignMove<0> for SmallVector<MemoryRepresentation, 5> {
    #[inline(always)]
    unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        <SmallVector<MemoryRepresentation, 5>>::assign_move::<5, { INLINE_SIZE_5 }>(this, other)
    }
}

#[cfg(feature = "v8")]
impl AssignMove<0> for SmallVector<OpIndex, 6> {
    #[inline(always)]
    unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        <SmallVector<OpIndex, 6>>::assign_move::<24, { <SmallVector<OpIndex, 6>>::INLINE_SIZE }>(this, other)
    }
}

#[cfg(feature = "unittests")]
impl AssignMove<0> for SmallVector<i32, 10> {
    #[inline(always)]
    unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        <SmallVector<i32, 10>>::assign_move_small_vector_move::<{ INLINE_SIZE_10 }>(this, other)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> AssignMove<0> for SmallVector<T, 32> {
    #[inline(always)]
    unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        <SmallVector<T, 32>>::assign_move_small_vector_move::<{ INLINE_SIZE_32 }>(this, other)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> AssignMove<0> for SmallVector<T, 16> {
    #[inline(always)]
    unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        <SmallVector<T, 16>>::assign_move_small_vector_move::<{ INLINE_SIZE_16 }>(this, other)
    }
}

#[cfg(feature = "v8")]
impl AssignMove<0> for SmallVectorMapHandleAllocator {
    #[inline(always)]
    unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        SmallVectorMapHandleAllocator::assign_move_small_vector_move::<{ INLINE_SIZE_8 }>(this, other)
    }
}

#[cfg(feature = "v8")]
impl AssignMove<0> for SmallVector<TranslatedValue, 8> {
    #[inline(always)]
    unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        <SmallVector<TranslatedValue, 8>>::assign_move_small_vector_move::<{ INLINE_SIZE_8 }>(this, other)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, const N: usize> AssignMove<0> for SmallVector<*mut KnaMapTreeNodeBase<T, U, N>, 64> {
    #[inline(always)]
    unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        <SmallVector<*mut KnaMapTreeNodeBase<T, U, N>, 64>>::assign_move_small_vector_move::<{ INLINE_SIZE_64 }>(
            this, other,
        )
    }
}

#[cfg(feature = "v8")]
impl AssignMove<0> for SmallVector<*mut ValueNode, 8> {
    #[inline(always)]
    unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        <SmallVector<*mut ValueNode, 8>>::assign_move_small_vector_move::<{ INLINE_SIZE_8 }>(this, other)
    }
}

#[cfg(feature = "v8")]
impl AssignMove_2 for SmallVectorValueNodePtrTupleZoneAllocator {
    #[inline(always)]
    unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        SmallVectorValueNodePtrTupleZoneAllocator::assign_move(this, other)
    }
}

#[cfg(feature = "unittests")]
impl AssignMove<0> for SmallVectorI32NonTrivialAllocator {
    #[inline(always)]
    unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        SmallVectorI32NonTrivialAllocator::assign_move_i32::<{ INLINE_SIZE_0 }>(this, other)
    }
}

#[cfg(feature = "unittests")]
impl AssignMove<0> for SmallVector<NonTrivial, 10> {
    #[inline(always)]
    unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        <SmallVector<NonTrivial, 10>>::assign_move_i32::<{ INLINE_SIZE_10 }>(this, other)
    }
}

#[cfg(feature = "v8")]
impl AssignMove<0> for SmallVector<FrameSummary, 3> {
    #[inline(always)]
    unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        <SmallVector<FrameSummary, 3>>::assign_move_frame_summary(this, other)
    }
}

#[cfg(feature = "v8")]
impl AssignMove_2 for SmallVectorZoneAllocator<LiftoffVarState, 16> {
    #[inline(always)]
    unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        SmallVectorZoneAllocator::<LiftoffVarState, 16>::assign_move(this, other)
    }
}

impl<T: Copy, const SIZE: usize> Data<*mut SmallVector<T, SIZE>, *mut T> for SmallVector<T, SIZE> {
    #[inline(always)]
    unsafe fn data(this: *mut Self) -> *mut T { <SmallVector<T, SIZE>>::data(this) }
}

impl<T: Copy, const SIZE: usize> Data<*const SmallVector<T, SIZE>, *const T> for SmallVector<T, SIZE> {
    #[inline(always)]
    unsafe fn data(this: *const Self) -> *const T { <SmallVector<T, SIZE>>::data_const(this) }
}

pub trait Begin<T, U>: Sized {
    unsafe fn begin(this: T) -> U;
}

impl<T: Copy, const SIZE: usize, U: Copy> Begin<*mut SmallVector<T, SIZE, U>, *mut T> for SmallVector<T, SIZE, U> {
    #[inline(always)]
    unsafe fn begin(this: *mut Self) -> *mut T { SmallVector::<T, SIZE, U>::begin(this) }
}

impl<T: Copy, const SIZE: usize> Begin<*const SmallVector<T, SIZE>, *const T> for SmallVector<T, SIZE> {
    #[inline(always)]
    unsafe fn begin(this: *const Self) -> *const T { <SmallVector<T, SIZE>>::begin_const(this) }
}

pub trait End<T, U>: Sized {
    unsafe fn end(this: T) -> U;
}

impl<T: Copy, const SIZE: usize, U: Copy> End<*mut SmallVector<T, SIZE, U>, *mut T> for SmallVector<T, SIZE, U> {
    #[inline(always)]
    unsafe fn end(this: *mut Self) -> *mut T { SmallVector::<T, SIZE, U>::end(this) }
}

impl<T: Copy, const SIZE: usize> End<*const SmallVector<T, SIZE>, *const T> for SmallVector<T, SIZE> {
    #[inline(always)]
    unsafe fn end(this: *const Self) -> *const T { <SmallVector<T, SIZE>>::end_const(this) }
}

pub trait Rbegin<T>: Sized {
    unsafe fn rbegin(this: *mut Self) -> reverse_iterator<T>;
}

impl<T: Copy, const SIZE: usize, U: Copy> Rbegin<*mut T> for SmallVector<T, SIZE, U> {
    #[inline(always)]
    unsafe fn rbegin(this: *mut Self) -> reverse_iterator<*mut T> { SmallVector::<T, SIZE, U>::rbegin(this) }
}

#[cfg(feature = "v8")]
impl crate::src::base::iterator::Rbegin<*mut ExceptionHandlerTrampolineBuilderMove>
    for SmallVector<ExceptionHandlerTrampolineBuilderMove, 16>
{
    #[inline(always)]
    unsafe fn rbegin(this: *const Self) -> reverse_iterator<*mut ExceptionHandlerTrampolineBuilderMove> {
        <SmallVector<ExceptionHandlerTrampolineBuilderMove, 16>>::rbegin_const(this)
    }
}

pub trait Rend<T>: Sized {
    unsafe fn rend(this: *mut Self) -> reverse_iterator<T>;
}

impl<T: Copy, const SIZE: usize, U: Copy> Rend<*mut T> for SmallVector<T, SIZE, U> {
    #[inline(always)]
    unsafe fn rend(this: *mut Self) -> reverse_iterator<*mut T> { SmallVector::<T, SIZE, U>::rend(this) }
}

#[cfg(feature = "v8")]
impl crate::src::base::iterator::Rend<*mut ExceptionHandlerTrampolineBuilderMove>
    for SmallVector<ExceptionHandlerTrampolineBuilderMove, 16>
{
    #[inline(always)]
    unsafe fn rend(this: *const Self) -> reverse_iterator<*mut ExceptionHandlerTrampolineBuilderMove> {
        <SmallVector<ExceptionHandlerTrampolineBuilderMove, 16>>::rend_const(this)
    }
}

impl<T: Copy, const SIZE: usize, U: Copy> Size for SmallVector<T, SIZE, U> {
    #[inline(always)]
    unsafe fn size(this: *const Self) -> usize { SmallVector::<T, SIZE, U>::size(this) }
}

pub trait Back<T, const N: usize>: Sized {
    unsafe fn back(this: *mut Self) -> *mut T;
}

impl<T: Copy, const SIZE: usize, U: Copy> Back<T, 0> for SmallVector<T, SIZE, U> {
    #[inline(always)]
    unsafe fn back(this: *mut Self) -> *mut T { SmallVector::<T, SIZE, U>::back(this) }
}

pub trait Index<T>: Sized {
    unsafe fn index(this: *mut Self, index: usize) -> *mut T;
}

impl<T: Copy, const SIZE: usize, U: Copy> Index<T> for SmallVector<T, SIZE, U> {
    #[inline(always)]
    unsafe fn index(this: *mut Self, index: usize) -> *mut T { SmallVector::<T, SIZE, U>::index(this, index) }
}

pub trait PushBack<T, const N: usize>: Sized {
    unsafe fn push_back(this: *mut Self, __x: T);
}

#[cfg(feature = "v8")]
impl<T: Copy, const SIZE: usize, U: Copy> PushBack<T, 0> for SmallVector<T, SIZE, U> {
    #[inline(always)]
    unsafe fn push_back(this: *mut Self, x: T) { SmallVector::<T, SIZE, U>::push_back(this, x) }
}

pub trait Resize: Sized {
    unsafe fn resize(this: *mut Self, new_size: usize);
}

pub trait Resize_2: Sized {
    unsafe fn resize(this: *mut Self, new_size: usize);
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
impl Resize for SmallVectorU8 {
    #[inline(always)]
    unsafe fn resize(this: *mut Self, new_size: usize) { SmallVectorU8::resize_2(this, new_size) }
}

#[cfg(feature = "v8")]
impl Resize for SmallVector<FuncNameInferrerName, 8> {
    #[inline(always)]
    unsafe fn resize(this: *mut Self, new_size: usize) {
        <SmallVector<FuncNameInferrerName, 8>>::resize_2(this, new_size)
    }
}

#[cfg(feature = "v8")]
impl<const N: usize> Resize for SmallVector<Handle<Object>, N> {
    #[inline(always)]
    unsafe fn resize(this: *mut Self, new_size: usize) { <SmallVector<Handle<Object>, N>>::resize_2(this, new_size) }
}

#[cfg(feature = "v8")]
impl Resize for SmallVector<JsonProperty, 32> {
    #[inline(always)]
    unsafe fn resize(this: *mut Self, new_size: usize) { <SmallVector<JsonProperty, 32>>::resize_2(this, new_size) }
}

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
impl Resize_2 for SmallVectorZoneAllocator<bool, 32> {
    #[inline(always)]
    unsafe fn resize(this: *mut Self, new_size: usize) {
        SmallVectorZoneAllocator::<bool, 32>::resize_bool(this, new_size)
    }
}

#[cfg(feature = "v8")]
impl Resize for SmallVector<i8, 128> {
    #[inline(always)]
    unsafe fn resize(this: *mut Self, new_size: usize) { <SmallVector<i8, 128>>::resize_3(this, new_size) }
}

#[cfg(feature = "v8")]
impl<const N: usize> Resize for SmallVector<u8, N> {
    #[inline(always)]
    unsafe fn resize(this: *mut Self, new_size: usize) { <SmallVector<u8, N>>::resize_3(this, new_size) }
}

#[cfg(feature = "v8")]
impl Resize for SmallVector<*const BasicBlock, 16> {
    #[inline(always)]
    unsafe fn resize(this: *mut Self, new_size: usize) { <SmallVector<*const BasicBlock, 16>>::resize(this, new_size) }
}

#[cfg(feature = "v8")]
impl<const N: usize> Resize for SmallVector<f64, N> {
    #[inline(always)]
    unsafe fn resize(this: *mut Self, new_size: usize) { <SmallVector<f64, N>>::resize(this, new_size) }
}

#[cfg(feature = "v8")]
impl Resize for SmallVector<f32, 16> {
    #[inline(always)]
    unsafe fn resize(this: *mut Self, new_size: usize) { <SmallVector<f32, 16>>::resize(this, new_size) }
}

#[cfg(feature = "v8")]
impl<const N: usize, T: Copy> Resize for SmallVector<i32, N, T> {
    #[inline(always)]
    unsafe fn resize(this: *mut Self, new_size: usize) { SmallVector::<i32, N, T>::resize(this, new_size) }
}

#[cfg(feature = "v8")]
impl Resize for SmallVector<u32, 16> {
    #[inline(always)]
    unsafe fn resize(this: *mut Self, new_size: usize) { <SmallVector<u32, 16>>::resize(this, new_size) }
}

#[cfg(feature = "v8")]
impl<const N: usize> Resize for SmallVector<usize, N> {
    #[inline(always)]
    unsafe fn resize(this: *mut Self, new_size: usize) { <SmallVector<usize, N>>::resize(this, new_size) }
}

#[cfg(feature = "v8")]
impl Resize for SmallVector<UseCounterFeature, 8> {
    #[inline(always)]
    unsafe fn resize(this: *mut Self, new_size: usize) { <SmallVector<UseCounterFeature, 8>>::resize(this, new_size) }
}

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
impl Resize_2 for SmallVectorZoneAllocator<*mut ScheduleGraphNode, 8> {
    #[inline(always)]
    unsafe fn resize(this: *mut Self, new_size: usize) {
        SmallVectorZoneAllocator::<*mut ScheduleGraphNode, 8>::resize_schedule_graph_node(this, new_size)
    }
}

#[cfg(feature = "v8")]
impl Resize_2 for SmallVectorZoneAllocator<OpIndex, 16> {
    #[inline(always)]
    unsafe fn resize(this: *mut Self, new_size: usize) {
        SmallVectorZoneAllocator::<OpIndex, 16>::resize(this, new_size)
    }
}

#[cfg(feature = "v8")]
impl Resize_2 for SmallVectorZoneAllocator<Interval, 1> {
    #[inline(always)]
    unsafe fn resize(this: *mut Self, new_size: usize) {
        SmallVectorZoneAllocator::<Interval, 1>::resize(this, new_size)
    }
}

pub trait EmplaceBackUnchecked<Args0, T, Args1>: Sized {
    unsafe fn emplace_back_unchecked(this: *mut Self, args: Args0, args_2: *mut T);
}

pub trait EmplaceBackUnchecked_2<T, Args1, U, Args0, Args2>: Sized {
    unsafe fn emplace_back_unchecked(this: *mut Self, args: *mut T, args_2: *mut Args1, args_3: *mut U);
}

#[cfg(feature = "v8")]
impl EmplaceBackUnchecked<*mut usize, usize, usize> for SmallVector<AddressRegion, 1> {
    #[inline(always)]
    unsafe fn emplace_back_unchecked(this: *mut Self, args: *mut usize, args_2: *mut usize) {
        <SmallVector<AddressRegion, 1>>::emplace_back_unchecked_usize(this, args, args_2)
    }
}

#[cfg(feature = "v8")]
impl EmplaceBackUnchecked<*const JsonString, Handle<Object>, *mut Handle<Object>> for SmallVector<JsonProperty, 32> {
    #[inline(always)]
    unsafe fn emplace_back_unchecked(this: *mut Self, args: *const JsonString, args_2: *mut Handle<Object>) {
        <SmallVector<JsonProperty, 32>>::emplace_back_unchecked_object_handle_ref(this, args, args_2)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> EmplaceBackUnchecked_2<i32, *mut Block, BranchHint, T, U> for SmallVector<SwitchOpCase, 16> {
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
impl EmplaceBackUnchecked_2<u32, *mut Block, BranchHint, *mut u32, *mut BranchHint> for SmallVector<SwitchOpCase, 16> {
    #[inline(always)]
    unsafe fn emplace_back_unchecked(
        this: *mut Self,
        args: *mut u32,
        args_2: *mut *mut Block,
        args_3: *mut BranchHint,
    ) {
        <SmallVector<SwitchOpCase, 16>>::emplace_back_unchecked_block_u32(this, args, args_2, args_3)
    }
}

#[cfg(feature = "v8")]
impl EmplaceBackUnchecked_2<OpIndex, V<WordWithBits<128>>, V<WordWithBits<128>>, OpIndex, V<WordWithBits<128>>>
    for SmallVector<DotCandidate, 2>
{
    #[inline(always)]
    unsafe fn emplace_back_unchecked(
        this: *mut Self,
        args: *mut OpIndex,
        args_2: *mut V<WordWithBits<128>>,
        args_3: *mut V<WordWithBits<128>>,
    ) {
        <SmallVector<DotCandidate, 2>>::emplace_back_unchecked_simd128(this, args, args_2, args_3)
    }
}

#[cfg(feature = "v8")]
impl EmplaceBackUnchecked<*const ValueLocation, *mut ValueNode, *mut *mut ValueNode>
    for SmallVector<ExceptionHandlerTrampolineBuilderMove, 16>
{
    #[inline(always)]
    unsafe fn emplace_back_unchecked(this: *mut Self, args: *const ValueLocation, args_2: *mut *mut ValueNode) {
        <SmallVector<ExceptionHandlerTrampolineBuilderMove, 16>>::emplace_back_unchecked_value_node(this, args, args_2)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> EmplaceBackUnchecked<*mut u32, u32, T> for SmallVector<CallTarget, 4> {
    #[inline(always)]
    unsafe fn emplace_back_unchecked(this: *mut Self, args: *mut u32, args_2: *mut u32) {
        <SmallVector<CallTarget, 4>>::emplace_back_unchecked_2(this, args, args_2)
    }
}

pub trait GrowAndEmplaceBack<T, Args0>: Sized {
    unsafe fn grow_and_emplace_back(this: *mut Self, args: *mut T);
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
impl GrowAndEmplaceBack<JsonString, JsonString> for SmallVector<JsonProperty, 32> {
    #[inline(always)]
    unsafe fn grow_and_emplace_back(this: *mut Self, args: *mut JsonString) {
        <SmallVector<JsonProperty, 32>>::grow_and_emplace_back::<JsonString>(this, args)
    }
}
