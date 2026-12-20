// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/container-utils.h

use crate::include::v8_internal::ExternalPointerTag;
use crate::lib::algorithm;
use crate::lib::algorithm::{all_of_op_index, find, find_ptr, find_wrap_iter, remove_if, remove_if_f32};
use crate::lib::iterator::{
    __wrap_iter, begin_2, begin_mut, begin_vector, distance, distance_2, end_2, end_mut, end_vector,
    eq_wrap_iter_wrap_iter, size_vector,
};
use crate::lib::memory::allocator;
use crate::lib::optional::{NULLOPT, optional};
use crate::lib::set::SetElementsKind;
use crate::lib::tree::{__tree_const_iterator, __tree_node_2};
use crate::lib::type_traits::CallWithArgsAndArgs;
use crate::lib::vector::vector;
use crate::src::base::small_vector::{Resize, SmallVector};
use crate::src::base::vector::ConstVector;
use crate::src::compiler::heap_refs::MapRef;
use crate::src::compiler::node::{Node, NodeUses, UsesConstIterator};
use crate::src::compiler::turboshaft::index::{Any, OpIndex, V};
use crate::src::copies::lib::algorithm::{any_of_op_index, find_const_iterator, find_map_ref};
use crate::src::copies::lib::array::Array0ExternalPointerTag;
use crate::src::copies::lib::iterator::{
    begin_c_external_pointer_tag, begin_c_node_uses, end_c_external_pointer_tag, end_c_node_uses,
};
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_known_node_aspects::{Begin, End};
use crate::src::maglev::maglev_reducer::Contains;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::zone::zone_compact_set::{ZoneCompactSet, ZoneCompactSetConstIterator};
use crate::src::zone::zone_containers::NodeVector;

/// Returns true iff the {element} is found in the {container}.
pub unsafe fn contains_external_pointer_tag(
    container: Array0ExternalPointerTag,
    element: *const ExternalPointerTag,
) -> bool {
    let e = end_c_external_pointer_tag(container);
    !eq_wrap_iter_wrap_iter::<ExternalPointerTag>(
        find_wrap_iter::<*const ExternalPointerTag, ExternalPointerTag>(
            begin_c_external_pointer_tag(container),
            e,
            element,
        ),
        e,
    )
}

pub unsafe fn contains_map_ref_vector(container: ConstVector<MapRef>, element: *const MapRef) -> bool {
    let e = end_vector::<MapRef>(container);
    find_map_ref(begin_vector::<MapRef>(container), e, element) != e
}

pub unsafe fn contains_op_index(container: ConstVector<OpIndex>, element: *const OpIndex) -> bool {
    let e = end_vector::<OpIndex>(container);
    find::<OpIndex, OpIndex>(begin_vector::<OpIndex>(container), e, element) != e
}

pub unsafe fn contains_map_ref_zone_compact_set(
    container: *const ZoneCompactSet<MapRef>,
    element: *const MapRef,
) -> bool {
    let e = end_2::<ZoneCompactSet<MapRef>, ZoneCompactSetConstIterator>(container);
    find_const_iterator(begin_2::<ZoneCompactSet<MapRef>, ZoneCompactSetConstIterator>(container), e, element).ne(e)
}

rt::forward!(ConstVector<MapRef> as Contains<ConstVector<MapRef>>: contains(container: Self, element: *const MapRef) -> bool = contains_map_ref_vector);
rt::forward!(*const ZoneCompactSet<MapRef> as Contains<ZoneCompactSet<MapRef>>: contains(container: Self, element: *const MapRef) -> bool = contains_map_ref_zone_compact_set);

/// Returns the first index of {element} in {container}. Returns std::nullopt if
/// {container} does not contain {element}.
pub unsafe fn index_of(
    container: *const SmallVector<*const BasicBlock, 16>,
    element: *const *const BasicBlock,
) -> optional<usize> {
    let b = begin_2::<SmallVector<*const BasicBlock, 16>, *const *const BasicBlock>(container);
    let e = end_2::<SmallVector<*const BasicBlock, 16>, *const *const BasicBlock>(container);
    let it = find_ptr::<*const *const BasicBlock, *const *const BasicBlock, *const BasicBlock>(b, e, element);
    if it != e {
        return optional::<usize>::from_v_isize(distance::<*const *const BasicBlock>(b, it));
    }
    optional::<usize>::from_nullopt_t_nullopt_t(NULLOPT)
}

/// Removes all elements from {container} that satisfy {predicate}. Returns the
/// number of removed elements.
/// TODO(C++20): Replace with std::erase_if.
#[inline]
pub unsafe fn erase_if(container: *mut vector<f64, allocator<f64>>, predicate: impl Fn(f64) -> bool + Copy) -> usize {
    let it = remove_if(
        begin_mut::<vector<f64, allocator<f64>>, __wrap_iter<*mut f64>>(container),
        end_mut::<vector<f64, allocator<f64>>, __wrap_iter<*mut f64>>(container),
        predicate,
    );
    let count = distance_2::<__wrap_iter<*mut f64>, *mut f64>(
        it,
        end_mut::<vector<f64, allocator<f64>>, __wrap_iter<*mut f64>>(container),
    );
    vector::<f64, allocator<f64>>::erase_wrap_iter(
        container,
        __wrap_iter::<*const f64>::from_ptr(it),
        __wrap_iter::<*const f64>::from_ptr(end_mut::<vector<f64, allocator<f64>>, __wrap_iter<*mut f64>>(container)),
    );
    count as usize
}

#[inline]
pub unsafe fn erase_if_f32(
    container: *mut vector<f32, allocator<f32>>,
    predicate: impl Fn(f32) -> bool + Copy,
) -> usize {
    let it = remove_if_f32(
        begin_mut::<vector<f32, allocator<f32>>, __wrap_iter<*mut f32>>(container),
        end_mut::<vector<f32, allocator<f32>>, __wrap_iter<*mut f32>>(container),
        predicate,
    );
    let count = distance_2::<__wrap_iter<*mut f32>, *mut f32>(
        it,
        end_mut::<vector<f32, allocator<f32>>, __wrap_iter<*mut f32>>(container),
    );
    vector::<f32, allocator<f32>>::erase_wrap_iter(
        container,
        __wrap_iter::<*const f32>::from_ptr(it),
        __wrap_iter::<*const f32>::from_ptr(end_mut::<vector<f32, allocator<f32>>, __wrap_iter<*mut f32>>(container)),
    );
    count as usize
}

/// Helper for std::all_of.
#[inline]
pub unsafe fn all_of_container<P: Copy>(container: *const SetElementsKind, predicate: *const P) -> bool
where
    P: CallWithArgsAndArgs<ElementsKind, bool, ElementsKind, (), 0, 0, 0>,
{
    algorithm::all_of::<__tree_const_iterator<ElementsKind, *mut __tree_node_2<ElementsKind>>, P>(
        begin_2::<SetElementsKind, __tree_const_iterator<ElementsKind, *mut __tree_node_2<ElementsKind>>>(container),
        end_2::<SetElementsKind, __tree_const_iterator<ElementsKind, *mut __tree_node_2<ElementsKind>>>(container),
        *predicate,
    )
}

#[inline]
pub unsafe fn all_of_container_op_index(
    container: ConstVector<OpIndex>,
    predicate: impl Fn(V<Any>) -> bool + Copy,
) -> bool {
    all_of_op_index(begin_vector::<OpIndex>(container), end_vector::<OpIndex>(container), predicate)
}

#[inline]
pub unsafe fn all_of(container: ConstVector<bool>) -> bool {
    algorithm::all_of::<*const bool, AllOfClosure>(
        begin_vector::<bool>(container),
        end_vector::<bool>(container),
        AllOfClosure { _empty: 0 },
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllOfClosure {
    pub _empty: u8,
}

impl AllOfClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, value: bool) -> bool { value }
}

rt::forward!(AllOfClosure as CallWithArgsAndArgs<bool, bool, bool, (), 0, 0, 0>: call(this: *const Self, value: bool) -> bool = Self::call);

/// Helper for std::any_of.
#[inline]
pub unsafe fn any_of(container: ConstVector<OpIndex>, predicate: impl Fn(OpIndex) -> bool + Copy) -> bool {
    any_of_op_index(begin_vector::<OpIndex>(container), end_vector::<OpIndex>(container), predicate)
}

/// Helper for std::sort.
#[inline]
pub unsafe fn sort<C: Copy, T: Copy>(container: *mut C)
where
    T: Sort,
    C: Begin<*mut C, T> + End<*mut C, T>,
{
    <T as Sort>::sort(begin_mut::<C, T>(container), end_mut::<C, T>(container));
}

pub trait Sort: Sized {
    unsafe fn sort(__first: Self, __last: Self);
}

/// Returns true iff all elements of {container} compare equal using operator==.
#[inline]
pub unsafe fn all_equal(container: ConstVector<OpIndex>) -> bool {
    if size_vector::<OpIndex>(container) <= 1 {
        return true;
    }
    let mut b = begin_vector::<OpIndex>(container);
    let value = b;
    b = b.add(1);
    algorithm::all_of::<*const OpIndex, AllEqualClosureOpIndex>(
        b,
        end_vector::<OpIndex>(container),
        AllEqualClosureOpIndex { value },
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllEqualClosureOpIndex {
    pub value: *const OpIndex,
}

impl AllEqualClosureOpIndex {
    #[inline]
    pub unsafe fn call(this: *const Self, v: OpIndex) -> bool { v.eq(*(*this).value) }
}

rt::forward!(AllEqualClosureOpIndex as CallWithArgsAndArgs<OpIndex, bool, OpIndex, (), 0, 0, 0>: call(this: *const Self, v: OpIndex) -> bool = Self::call);

/// Returns true iff all elements of {container} compare equal to {value} using
/// operator==.
#[inline]
pub unsafe fn all_equal_node_uses(container: NodeUses, value: *const *mut Node) -> bool {
    algorithm::all_of::<UsesConstIterator, AllEqualClosureNodeUses>(
        begin_c_node_uses(container),
        end_c_node_uses(container),
        AllEqualClosureNodeUses { value },
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllEqualClosureNodeUses {
    pub value: *const *mut Node,
}

impl AllEqualClosureNodeUses {
    #[inline]
    pub unsafe fn call(this: *const Self, v: *mut Node) -> bool { v == *(*this).value }
}

rt::forward!(AllEqualClosureNodeUses as CallWithArgsAndArgs<*mut Node, bool, *mut Node, (), 0, 0, 0>: call(this: *const Self, v: *mut Node) -> bool = Self::call);

/// Appends to vector {v} all the elements in the range {std::begin(container)}
/// and {std::end(container)}.
#[inline]
pub unsafe fn vector_append<T: Copy>(v: *mut SmallVector<T, 16>, container: ConstVector<T>)
where
    SmallVector<T, 16>: Resize,
{
    <SmallVector<T, 16>>::insert_with_end::<*const T, *const T>(
        v,
        end_mut::<SmallVector<T, 16>, *mut T>(v),
        begin_vector::<T>(container),
        end_vector::<T>(container),
    );
}

#[inline]
pub unsafe fn vector_append_node_vector(v: *mut NodeVector, container: NodeUses) {
    NodeVector::insert_const_iterator(
        v,
        end_mut::<NodeVector, *mut *mut Node>(v),
        begin_c_node_uses(container),
        end_c_node_uses(container),
    );
}
