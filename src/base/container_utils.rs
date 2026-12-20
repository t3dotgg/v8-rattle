// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/container-utils.h

use crate::include::v8_internal::ExternalPointerTag;
use crate::lib::algorithm::{all_of_2, all_of_3, any_of_4, find, find_ptr, find_wrap_iter};
use crate::lib::iterator::{
    __wrap_iter, begin_2, begin_3, begin_mut_2, distance, distance_2, end_2, end_3, end_mut, eq_wrap_iter_wrap_iter,
    size,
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
use crate::src::compiler::node::{Node, NodeUses};
use crate::src::compiler::turboshaft::index::{Any, OpIndex, V};
use crate::src::copies::lib::algorithm::{all_of_const_iterator, find_const_iterator, find_map_ref};
use crate::src::copies::lib::array::Array0ExternalPointerTag;
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_known_node_aspects::{Begin, End};
use crate::src::maglev::maglev_reducer::Contains;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::zone::zone_compact_set::ZoneCompactSet;
use crate::src::zone::zone_containers::NodeVector;

/// Returns true iff the {element} is found in the {container}.
pub unsafe fn contains_external_pointer_tag(
    container: Array0ExternalPointerTag,
    element: *const ExternalPointerTag,
) -> bool {
    let e = end_2(container);
    !eq_wrap_iter_wrap_iter(find_wrap_iter(begin_2(container), e, element), e)
}

pub unsafe fn contains_map_ref_vector(container: ConstVector<MapRef>, element: *const MapRef) -> bool {
    let e = end_2(container);
    find_map_ref(begin_2(container), e, element) != e
}

pub unsafe fn contains_op_index(container: ConstVector<OpIndex>, element: *const OpIndex) -> bool {
    let e = end_2(container);
    find(begin_2(container), e, element) != e
}

pub unsafe fn contains_map_ref_zone_compact_set(
    container: *const ZoneCompactSet<MapRef>,
    element: *const MapRef,
) -> bool {
    let e = end_3(container);
    find_const_iterator(begin_3(container), e, element).ne(e)
}

rt::forward!(ConstVector<MapRef> as Contains<ConstVector<MapRef>>: contains(container: Self, element: *const MapRef) -> bool = contains_map_ref_vector);
rt::forward!(*const ZoneCompactSet<MapRef> as Contains<ZoneCompactSet<MapRef>>: contains(container: Self, element: *const MapRef) -> bool = contains_map_ref_zone_compact_set);

/// Returns the first index of {element} in {container}. Returns std::nullopt if
/// {container} does not contain {element}.
pub unsafe fn index_of(
    container: *const SmallVector<*const BasicBlock, 16>,
    element: *const *const BasicBlock,
) -> optional<usize> {
    let b = begin_3::<_, *const *const BasicBlock>(container);
    let e = end_3::<_, *const *const BasicBlock>(container);
    let it = find_ptr(b, e, element);
    if it != e {
        return optional::<usize>::from_value_isize(distance(b, it));
    }
    optional::<usize>::from_nullopt_t_nullopt_t(NULLOPT)
}

/// Removes all elements from {container} that satisfy {predicate}. Returns the
/// number of removed elements.
/// TODO(C++20): Replace with std::erase_if.
#[inline]
pub unsafe fn erase_if<T: Copy>(container: *mut vector<T, allocator<T>>, predicate: impl Fn(T) -> bool + Copy) -> usize
where
    __wrap_iter<*mut T>: RemoveIf<T>,
{
    let it = <__wrap_iter<*mut T> as RemoveIf<T>>::remove_if(begin_mut_2(container), end_mut(container), predicate);
    let count = distance_2::<__wrap_iter<*mut T>, _>(it, end_mut(container));
    vector::erase_wrap_iter(
        container,
        __wrap_iter::from_ptr(it),
        __wrap_iter::<*const T>::from_ptr(end_mut(container)),
    );
    count as usize
}

pub trait RemoveIf<T>: Sized {
    unsafe fn remove_if(__first: Self, __last: Self, __pred: impl Fn(T) -> bool + Copy) -> Self;
}

/// Helper for std::all_of.
#[inline]
pub unsafe fn all_of_container<P: Copy>(container: *const SetElementsKind, predicate: *const P) -> bool
where
    P: CallWithArgsAndArgs<ElementsKind, bool, ElementsKind, (), 0, 0, 0>,
{
    all_of_2::<_, _, ElementsKind>(
        begin_3::<_, __tree_const_iterator<ElementsKind, *mut __tree_node_2<ElementsKind>>>(container),
        end_3::<_, __tree_const_iterator<ElementsKind, *mut __tree_node_2<ElementsKind>>>(container),
        *predicate,
    )
}

#[inline]
pub unsafe fn all_of_container_op_index(
    container: ConstVector<OpIndex>,
    predicate: impl Fn(V<Any>) -> bool + Copy,
) -> bool {
    all_of_3::<*const OpIndex, _>(begin_2(container), end_2(container), predicate)
}

#[inline]
pub unsafe fn all_of(container: ConstVector<bool>) -> bool {
    all_of_2::<*const bool, _, _>(begin_2(container), end_2(container), AllOfClosure { _empty: 0 })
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
    any_of_4::<*const OpIndex, _>(begin_2(container), end_2(container), predicate)
}

/// Helper for std::sort.
#[inline]
pub unsafe fn sort<C: Copy, T: Copy>(container: *mut C)
where
    T: Sort,
    C: Begin<*mut C, T> + End<*mut C, T>,
{
    <T as Sort>::sort(begin_mut_2::<_, T>(container), end_mut::<_, T>(container));
}

pub trait Sort: Sized {
    unsafe fn sort(__first: Self, __last: Self);
}

/// Returns true iff all elements of {container} compare equal using operator==.
#[inline]
pub unsafe fn all_equal(container: ConstVector<OpIndex>) -> bool {
    if size(container) <= 1 {
        return true;
    }
    let mut b = begin_2(container);
    let value = b;
    b = b.add(1);
    all_of_2::<*const OpIndex, _, _>(b, end_2(container), AllEqualClosureOpIndex { value })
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
    all_of_const_iterator(begin_2(container), end_2(container), AllEqualClosureNodeUses { value })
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
    <SmallVector<T, 16>>::insert_with_end::<*const T, *const T>(v, end_mut(v), begin_2(container), end_2(container));
}

#[inline]
pub unsafe fn vector_append_node_vector(v: *mut NodeVector, container: NodeUses) {
    NodeVector::insert_const_iterator(v, end_mut::<_, *mut *mut Node>(v), begin_2(container), end_2(container));
}
