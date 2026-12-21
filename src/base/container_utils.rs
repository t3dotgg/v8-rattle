// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/container-utils.h

use crate::include::v8_internal::ExternalPointerTag;
use crate::lib::algorithm::{
    Find, InvokeAllOfClosure, all_of_2, all_of_3, any_of_4, find_2, find_basic_block, find_wrap_iter,
};
use crate::lib::iterator::{
    __wrap_iter, begin_2, begin_basic_block, begin_mut, distance, end_2, end_basic_block, end_mut,
    end_mut_small_vector, end_mut_zone_vector, eq_wrap_iter, size,
};
use crate::lib::memory::allocator;
use crate::lib::optional::{NULLOPT, optional_2};
use crate::lib::set::SetElementsKind;
use crate::lib::vector::vector;
use crate::src::base::small_vector::{Resize, SmallVector};
use crate::src::base::vector::Vector;
use crate::src::compiler::heap_refs::MapRef;
use crate::src::compiler::node::{Node, NodeUses};
use crate::src::compiler::turboshaft::index::{Any, OpIndex, V};
use crate::src::copies::lib::algorithm::{find_const_iterator, find_map_ref};
use crate::src::copies::lib::array::Array0ExternalPointerTag;
use crate::src::copies::lib::iterator::{
    begin_elements_kind, begin_external_pointer_tag, begin_map_ref, begin_node_uses, end_value_elements_kind,
    end_value_external_pointer_tag, end_value_map_ref, end_value_node_uses,
};
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_reducer::Contains;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::zone::zone_compact_set::ZoneCompactSet;
use crate::src::zone::zone_containers::NodeVector;
use rt::{Place as _, Ptr, Text as _};

/// Returns true iff the {element} is found in the {container}.
pub unsafe fn contains_external_pointer_tag(
    container: Array0ExternalPointerTag,
    element: Ptr<ExternalPointerTag>,
) -> bool {
    let e = end_value_external_pointer_tag(container);
    !eq_wrap_iter(find_wrap_iter(begin_external_pointer_tag(container), e, element), e)
}

pub unsafe fn contains_basic_block(
    container: Ptr<SmallVector<Ptr<BasicBlock>, 4>>,
    element: Ptr<Ptr<BasicBlock>>,
) -> bool {
    let e = end_basic_block(container);
    find_basic_block::<*mut BasicBlock>(begin_basic_block(container), e, element) != e
}

pub unsafe fn contains_map_ref_vector(container: Vector<MapRef>, element: Ptr<MapRef>) -> bool {
    let e = end_2(container);
    find_map_ref(begin_2(container), e, element) != e
}

pub unsafe fn contains<C: Copy, T_2: Copy, T: Copy, U: Copy>(container: T, element: Ptr<T_2>) -> bool
where
    T: End<Ptr<U>, C> + Begin<Ptr<U>, C>,
    Ptr<U>: Find<T_2>,
{
    let e = <T as End<Ptr<U>, C>>::end(container);
    find_2(<T as Begin<Ptr<U>, C>>::begin(container), e, element) != e
}

pub unsafe fn contains_map_ref_zone_compact_set(container: Ptr<ZoneCompactSet<MapRef>>, element: Ptr<MapRef>) -> bool {
    let e = end_value_map_ref(container);
    find_const_iterator(begin_map_ref(container), e, element).ne(e)
}

pub trait Begin<T, _Cp>: Sized {
    unsafe fn begin(__c: Self) -> T;
}

pub trait End<T, _Cp>: Sized {
    unsafe fn end(__c: Self) -> T;
}

rt::forward!(Vector<MapRef> as Contains<Vector<MapRef>>: contains(container: Self, element: Ptr<MapRef>) -> bool = contains_map_ref_vector);
rt::forward!(Ptr<ZoneCompactSet<MapRef>> as Contains<ZoneCompactSet<MapRef>>: contains(container: Self, element: Ptr<MapRef>) -> bool = contains_map_ref_zone_compact_set);

/// Returns the first index of {element} in {container}. Returns std::nullopt if
/// {container} does not contain {element}.
pub unsafe fn index_of(
    container: Ptr<SmallVector<Ptr<BasicBlock>, 16>>,
    element: Ptr<Ptr<BasicBlock>>,
) -> optional_2<usize> {
    let b = begin_basic_block(container);
    let e = end_basic_block(container);
    let it = find_basic_block::<*const BasicBlock>(b, e, element);
    if it != e {
        return optional_2::<usize>::from_value_isize(distance(b, it));
    }
    optional_2::from_nullopt_t(NULLOPT)
}

/// Removes all elements from {container} that satisfy {predicate}. Returns the
/// number of removed elements.
/// TODO(C++20): Replace with std::erase_if.
#[inline]
pub unsafe fn erase_if<T: Copy>(container: Ptr<vector<T, allocator<T>>>, predicate: impl Fn(T) -> bool + Copy) -> usize
where
    __wrap_iter<Ptr<T>>: RemoveIf<T>,
{
    let it = <__wrap_iter<Ptr<T>> as RemoveIf<T>>::remove_if(begin_mut(container), end_mut(container), predicate);
    let count = distance(it, end_mut(container));
    container.erase_wrap_iter(__wrap_iter::from_ptr(it), __wrap_iter::from_ptr(end_mut(container)));
    count as usize
}

pub trait RemoveIf<T>: Sized {
    unsafe fn remove_if(__first: Self, __last: Self, __pred: impl Fn(T) -> bool + Copy) -> Self;
}

/// Helper for std::all_of.
#[inline]
pub unsafe fn all_of_container<P: Copy>(container: Ptr<SetElementsKind>, predicate: Ptr<P>) -> bool
where
    Ptr<P>: InvokeAllOfClosure<ElementsKind, Ptr<ElementsKind>>,
{
    all_of_2::<_, _, ElementsKind, ElementsKind>(
        begin_elements_kind(container),
        end_value_elements_kind(container),
        *predicate,
    )
}

#[inline]
pub unsafe fn all_of_container_op_index(container: Vector<OpIndex>, predicate: impl Fn(V<Any>) -> bool + Copy) -> bool {
    all_of_3(begin_2(container), end_2(container), predicate)
}

#[inline]
pub unsafe fn all_of(container: Vector<bool>) -> bool {
    all_of_2(begin_2(container), end_2(container), AllOfClosure { _empty: 0 })
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllOfClosure {
    pub _empty: u8,
}

impl AllOfClosure {
    #[inline]
    pub unsafe fn call(&self, value: bool) -> bool { value }
}

/// Helper for std::any_of.
#[inline]
pub unsafe fn any_of(container: Vector<OpIndex>, predicate: impl Fn(OpIndex) -> bool + Copy) -> bool {
    any_of_4(begin_2(container), end_2(container), predicate)
}

/// Helper for std::sort.
#[inline]
pub unsafe fn sort<C: Copy, T: Copy>(container: Ptr<C>)
where
    T: Sort,
    Ptr<C>: BeginF64<T> + EndF64<T>,
{
    <T as Sort>::sort(<Ptr<C> as BeginF64<T>>::begin(container), <Ptr<C> as EndF64<T>>::end(container));
}

pub trait Sort: Sized {
    unsafe fn sort(__first: Self, __last: Self);
}

pub trait BeginF64<T>: Sized {
    unsafe fn begin(__c: Self) -> T;
}

pub trait EndF64<T>: Sized {
    unsafe fn end(__c: Self) -> T;
}

/// Returns true iff all elements of {container} compare equal using operator==.
#[inline]
pub unsafe fn all_equal(container: Vector<OpIndex>) -> bool {
    if size(container) <= 1 {
        return true;
    }
    let mut b = begin_2(container);
    let value = b;
    b = b.add(1);
    all_of_2(b, end_2(container), AllEqualClosureOpIndex { value })
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllEqualClosureOpIndex {
    pub value: Ptr<OpIndex>,
}

impl AllEqualClosureOpIndex {
    #[inline]
    pub unsafe fn call(&self, v: OpIndex) -> bool { v.eq(*self.value) }
}

/// Returns true iff all elements of {container} compare equal to {value} using
/// operator==.
#[inline]
pub unsafe fn all_equal_node_uses(container: NodeUses, value: Ptr<Ptr<Node>>) -> bool {
    all_of_2(begin_node_uses(container), end_value_node_uses(container), AllEqualClosureNodeUses { value })
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllEqualClosureNodeUses {
    pub value: Ptr<Ptr<Node>>,
}

impl AllEqualClosureNodeUses {
    #[inline]
    pub unsafe fn call(&self, v: Ptr<Node>) -> bool { v == *self.value }
}

/// Appends to vector {v} all the elements in the range {std::begin(container)}
/// and {std::end(container)}.
#[inline]
pub unsafe fn vector_append<T: Copy>(v: Ptr<SmallVector<T, 16>>, container: Vector<T>)
where
    SmallVector<T, 16>: Resize,
{
    v.insert_with_end::<Ptr<T>>(end_mut_small_vector(v), begin_2(container), end_2(container));
}

#[inline]
pub unsafe fn vector_append_node_vector(v: Ptr<NodeVector>, container: NodeUses) {
    v.insert_const_iterator(end_mut_zone_vector(v), begin_node_uses(container), end_value_node_uses(container));
}
