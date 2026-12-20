// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/container-utils.h

use crate::include::v8_internal::ExternalPointerTag;
use crate::lib::algorithm;
use crate::lib::algorithm::{all_of_ptr, any_of_ptr, find, find_ptr, find_ptr___wrap_iter_2};
use crate::lib::iterator::{
    begin_2, begin_vector, distance, end_2, end_ref, end_vector, eq_wrap_iter_wrap_iter, size_vector,
};
use crate::lib::optional::{NULLOPT, optional};
use crate::src::base::small_vector::SmallVector;
use crate::src::base::vector::ConstVector;
use crate::src::compiler::heap_refs::MapRef;
use crate::src::compiler::node::{Node, NodeUses, UsesConstIterator};
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::compiler::turboshaft::memory_optimization_reducer::ValueNeedsWriteBarrierClosure;
use crate::src::copies::lib::algorithm::{find_const_iterator, find_map_ref};
use crate::src::copies::lib::array::ArrayExternalPointerTag;
use crate::src::copies::lib::iterator::{
    begin_c_external_pointer_tag, begin_c_node_uses, end_c_external_pointer_tag, end_c_node_uses,
};
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::zone::zone_compact_set::{ZoneCompactSet, ZoneCompactSetConstIterator};
use crate::src::zone::zone_containers::ZoneVector;

/// Returns true iff the {element} is found in the {container}.
pub unsafe fn contains_external_pointer_tag(
    container: ArrayExternalPointerTag,
    element: *const ExternalPointerTag,
) -> bool {
    let e = end_c_external_pointer_tag(container);
    !eq_wrap_iter_wrap_iter::<ExternalPointerTag>(
        find_ptr___wrap_iter_2::<*const ExternalPointerTag, ExternalPointerTag, ExternalPointerTag>(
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

#[inline]
pub unsafe fn all_of(container: ConstVector<bool>) -> bool {
    all_of_ptr::<bool, AllOfClosure>(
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

/// Helper for std::any_of.
#[inline]
pub unsafe fn any_of(container: ConstVector<OpIndex>, predicate: *const ValueNeedsWriteBarrierClosure) -> bool {
    any_of_ptr::<OpIndex, ValueNeedsWriteBarrierClosure>(
        begin_vector::<OpIndex>(container),
        end_vector::<OpIndex>(container),
        *predicate,
    )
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
    all_of_ptr::<OpIndex, AllEqualClosureOpIndex>(b, end_vector::<OpIndex>(container), AllEqualClosureOpIndex { value })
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

/// Appends to vector {v} all the elements in the range {std::begin(container)}
/// and {std::end(container)}.
#[inline]
pub unsafe fn vector_append(v: *mut ZoneVector<*mut Node>, container: NodeUses) {
    ZoneVector::<*mut Node>::insert_const_iterator(
        v,
        end_ref::<ZoneVector<*mut Node>, *mut *mut Node>(v),
        begin_c_node_uses(container),
        end_c_node_uses(container),
    );
}
