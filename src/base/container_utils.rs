// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/container-utils.h

use crate::experimental::redline::commands::minimize_command;
use crate::lib::algorithm;
use crate::lib::algorithm::{Sort, all_of_2, remove_if};
use crate::lib::iterator::{__wrap_iter, begin_2, begin_ref, distance_4, end_2, end_ref};
use crate::lib::memory::allocator;
use crate::lib::vector::vector;
use crate::src::base::small_vector::{Begin, End, Resize, SmallVector};
#[cfg(feature = "v8")]
use crate::lib::iterator::{begin_vector, end_vector};
#[cfg(feature = "v8")]
use crate::lib::set::SetElementsKind;
#[cfg(feature = "v8")]
use crate::lib::tree::TreeConstIteratorElementsKind;
#[cfg(feature = "v8")]
use crate::src::base::vector::ConstVector;
#[cfg(feature = "v8")]
use crate::src::compiler::heap_refs::MapRef;
#[cfg(feature = "v8")]
use crate::src::compiler::node::Node;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::index::OpIndex;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::machine_optimization_reducer::MachineOptimizationReducerTryMatchHeapObjectClosure;
#[cfg(feature = "v8")]
use crate::src::copies::base::container_utils::{
    AllEqualClosureNodeUses, AllEqualClosureOpIndex, AllOfClosure, contains_map_ref_vector,
    contains_map_ref_zone_compact_set,
};
#[cfg(feature = "v8")]
use crate::src::objects::elements_kind::ElementsKind;
#[cfg(feature = "v8")]
use crate::src::zone::zone_compact_set::ZoneCompactSet;

#[cfg(feature = "v8")]
pub trait Contains<C>: Sized {
    unsafe fn contains(container: Self, element: *const MapRef) -> bool;
}

#[cfg(feature = "v8")]
impl Contains<ConstVector<MapRef>> for ConstVector<MapRef> {
    #[inline(always)]
    unsafe fn contains(container: Self, element: *const MapRef) -> bool { contains_map_ref_vector(container, element) }
}

#[cfg(feature = "v8")]
impl Contains<ZoneCompactSet<MapRef>> for *const ZoneCompactSet<MapRef> {
    #[inline(always)]
    unsafe fn contains(container: Self, element: *const MapRef) -> bool {
        contains_map_ref_zone_compact_set(container, element)
    }
}

/// Removes all elements from {container} that satisfy {predicate}. Returns the
/// number of removed elements.
/// TODO(C++20): Replace with std::erase_if.
#[inline]
pub unsafe fn erase_if<T: Copy, P: Copy>(container: *mut vector<T, allocator<T>>, predicate: *const P) -> usize
where
    P: minimize_command::Call<T, bool, 0, (), 0>,
{
    let it = remove_if::<T, P>(
        begin_ref::<vector<T, allocator<T>>, __wrap_iter<*mut T>>(container),
        end_ref::<vector<T, allocator<T>>, __wrap_iter<*mut T>>(container),
        *predicate,
    );
    let count = distance_4::<__wrap_iter<*mut T>, *mut T>(
        it,
        end_ref::<vector<T, allocator<T>>, __wrap_iter<*mut T>>(container),
    );
    vector::<T, allocator<T>>::erase_wrap_iter(
        container,
        __wrap_iter::<*const T>::from_ptr(it),
        __wrap_iter::<*const T>::from_ptr(end_ref::<vector<T, allocator<T>>, __wrap_iter<*mut T>>(container)),
    );
    count as usize
}

/// Helper for std::all_of.
#[cfg(feature = "v8")]
#[inline]
pub unsafe fn all_of<P: Copy>(container: *const SetElementsKind, predicate: *const P) -> bool
where
    P: Call<ElementsKind, bool, ElementsKind, 0, 0, 0>,
{
    algorithm::all_of::<TreeConstIteratorElementsKind, P>(
        begin_2::<SetElementsKind, TreeConstIteratorElementsKind>(container),
        end_2::<SetElementsKind, TreeConstIteratorElementsKind>(container),
        *predicate,
    )
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn all_of_op_index<T: Copy>(
    container: ConstVector<OpIndex>,
    predicate: *const MachineOptimizationReducerTryMatchHeapObjectClosure<T>,
) -> bool {
    all_of_2::<*const OpIndex, MachineOptimizationReducerTryMatchHeapObjectClosure<T>>(
        begin_vector::<OpIndex>(container),
        end_vector::<OpIndex>(container),
        *predicate,
    )
}

pub trait Call<T, U, _ValT, const N: u8, const M: u8, const K: i32>: Sized {
    unsafe fn call(this: *const Self, __val: T) -> U;
}

#[cfg(feature = "v8")]
impl Call<bool, bool, bool, 0, 0, 0> for AllOfClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, value: bool) -> bool { AllOfClosure::call(this, value) }
}

/// Helper for std::sort.
#[inline]
pub unsafe fn sort<C: Copy, T: Copy>(container: *mut C)
where
    T: Sort,
    C: Begin<*mut C, T> + End<*mut C, T>,
{
    <T as Sort>::sort(begin_ref::<C, T>(container), end_ref::<C, T>(container));
}

#[cfg(feature = "v8")]
impl Call<OpIndex, bool, OpIndex, 0, 0, 0> for AllEqualClosureOpIndex {
    #[inline(always)]
    unsafe fn call(this: *const Self, v: OpIndex) -> bool { AllEqualClosureOpIndex::call(this, v) }
}

#[cfg(feature = "v8")]
impl Call<*mut Node, bool, *mut Node, 0, 0, 0> for AllEqualClosureNodeUses {
    #[inline(always)]
    unsafe fn call(this: *const Self, v: *mut Node) -> bool { AllEqualClosureNodeUses::call(this, v) }
}

/// Appends to vector {v} all the elements in the range {std::begin(container)}
/// and {std::end(container)}.
#[cfg(feature = "v8")]
#[inline]
pub unsafe fn vector_append<T: Copy>(v: *mut SmallVector<T, 16>, container: ConstVector<T>)
where
    SmallVector<T, 16>: Resize,
{
    <SmallVector<T, 16>>::insert_with_end::<*const T, *const T>(
        v,
        end_ref::<SmallVector<T, 16>, *mut T>(v),
        begin_vector::<T>(container),
        end_vector::<T>(container),
    );
}
