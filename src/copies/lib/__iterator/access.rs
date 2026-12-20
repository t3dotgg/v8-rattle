// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/access.h

use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__tree::{__Cr___tree_node_51565, __tree_const_iterator_u8_7503};
use crate::lib::set::set_u8;
use crate::src::base::iterator::iterator_range;
use crate::src::base::small_vector::base_SmallVector_fb147;
use crate::src::compiler::heap_refs::MapRef;
use crate::src::compiler::node::{Node_Uses, Node_Uses_const_iterator};
use crate::src::copies::lib::array::array_ExternalPointerTag_0;
use crate::src::interpreter::bytecode_generator::BytecodeGenerator_ControlScope_DeferredCommands_Entry;
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::zone::zone_compact_set::{ZoneCompactSet, ZoneCompactSet_MapRef_const_iterator};
use crate::src::zone::zone_containers::ZoneVector;

#[inline]
pub unsafe fn begin_iterator_range_const_bool_ptr(__c: iterator_range<*const bool>) -> *const bool {
    // --------
    __c.base_begin_const_9c209()
}

#[inline]
pub unsafe fn begin_ZoneVector_Entry(
    __c: *mut ZoneVector<BytecodeGenerator_ControlScope_DeferredCommands_Entry>,
) -> *mut BytecodeGenerator_ControlScope_DeferredCommands_Entry {
    // --------
    ZoneVector::<BytecodeGenerator_ControlScope_DeferredCommands_Entry>::begin(__c)
}

#[inline]
pub unsafe fn begin_array_ExternalPointerTag_0(__c: array_ExternalPointerTag_0) -> __wrap_iter<*const u16> {
    // --------
    __c.begin()
}

#[inline]
pub unsafe fn begin_set_ElementsKind(__c: *const set_u8) -> __tree_const_iterator_u8_7503 {
    // --------
    set_u8::__Cr_begin_const_c3da7::<__Cr___tree_node_51565<u8>>(__c)
}

#[inline]
pub unsafe fn begin_25ce(__c: *const base_SmallVector_fb147<*const BasicBlock, 16>) -> *const *const BasicBlock {
    // --------
    <base_SmallVector_fb147<*const BasicBlock, 16>>::begin_const(__c)
}

#[inline]
pub unsafe fn begin_ZoneCompactSet_MapRef(__c: *const ZoneCompactSet<MapRef>) -> ZoneCompactSet_MapRef_const_iterator {
    // --------
    ZoneCompactSet::<MapRef>::begin(__c)
}

#[inline]
pub unsafe fn begin_Uses(__c: Node_Uses) -> Node_Uses_const_iterator {
    // --------
    __c.begin()
}

#[inline]
pub unsafe fn end_iterator_range_const_bool_ptr(__c: iterator_range<*const bool>) -> *const bool {
    // --------
    __c.base_end_const_3780d()
}

#[inline]
pub unsafe fn end_array_ExternalPointerTag_0(__c: array_ExternalPointerTag_0) -> __wrap_iter<*const u16> {
    // --------
    __c.end()
}

#[inline]
pub unsafe fn end_set_ElementsKind(__c: *const set_u8) -> __tree_const_iterator_u8_7503 {
    // --------
    set_u8::__Cr_end_const_3a711::<__Cr___tree_node_51565<u8>>(__c)
}

#[inline]
pub unsafe fn end_3c02(__c: *const base_SmallVector_fb147<*const BasicBlock, 16>) -> *const *const BasicBlock {
    // --------
    <base_SmallVector_fb147<*const BasicBlock, 16>>::end_const(__c)
}

#[inline]
pub unsafe fn end_ZoneCompactSet_MapRef(__c: *const ZoneCompactSet<MapRef>) -> ZoneCompactSet_MapRef_const_iterator {
    // --------
    ZoneCompactSet::<MapRef>::end(__c)
}

#[inline]
pub unsafe fn end_Uses(__c: Node_Uses) -> Node_Uses_const_iterator {
    // --------
    __c.end()
}
