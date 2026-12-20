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

use crate::lib::__iterator::wrap_iter::__wrap_iter_usize_ptr;
use crate::lib::__vector::vector::vector_usize;
use crate::src::base::small_vector::{
    SmallVector_Interval_1_bd67, SmallVector_LiftoffVarState_be21, SmallVector_const_BasicBlock_ptr_16,
    SmallVector_f32_16, SmallVector_f64_16, SmallVector_u32_16, SmallVector_u32_8, SmallVector_usize_16,
    SmallVector_usize_8,
};
use crate::src::base::vector::{
    Vector_const_MapRef, Vector_const_OpIndex, Vector_const_RegisterRepresentation, Vector_const_ValueType,
    Vector_const_bool, Vector_const_f32, Vector_const_f64, Vector_const_u16, Vector_const_u32, Vector_const_u8,
    Vector_const_usize, Vector_usize,
};
use crate::src::builtins::builtins::Builtin;
use crate::src::compiler::heap_refs::MapRef;
use crate::src::compiler::node::{Node, Node_Uses, Node_Uses_const_iterator};
use crate::src::compiler::turboshaft::graph::{Graph_OpIndexIterator, Graph_OperationIterator_const_Operation_const_Graph};
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::compiler::turboshaft::representations::RegisterRepresentation;
use crate::src::copies::base::iterator::{
    iterator_range_OpIndexIterator, iterator_range_b68d, iterator_range_const_bool_ptr,
};
use crate::src::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_const_ExternalPointerTag_ptr, __wrap_iter_f32_ptr, __wrap_iter_f64_ptr, __wrap_iter_u32_ptr,
};
use crate::src::copies::lib::__tree::__tree_const_iterator_ElementsKind_60fc;
use crate::src::copies::lib::__vector::vector::{vector_f32, vector_f64, vector_u32};
use crate::src::copies::lib::array::array_ExternalPointerTag_0;
use crate::src::copies::lib::set::set_ElementsKind;
use crate::src::flags::flags_impl::Flag;
use crate::src::interpreter::bytecode_generator::BytecodeGenerator_ControlScope_DeferredCommands_Entry;
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::regexp::regexp_ast::Interval;
use crate::src::wasm::baseline::liftoff_varstate::LiftoffVarState;
use crate::src::wasm::value_type::ValueType;
use crate::src::zone::zone_compact_set::{ZoneCompactSet_MapRef, ZoneCompactSet_MapRef_const_iterator};
use crate::src::zone::zone_containers::{
    SmallZoneVector_Interval_1, SmallZoneVector_LiftoffVarState_16, internal_ZoneVector_Entry_94e18,
    internal_ZoneVector_Node_ptr_45226,
};

#[inline]
pub unsafe fn begin_const_u8_16(__array: *const [u8; 16]) -> *const u8 { __array as *const u8 }

#[inline]
pub unsafe fn begin_const_u32_1000(__array: *const [u32; 1000]) -> *const u32 { __array as *const u32 }

#[inline]
pub unsafe fn begin_const_usize_6(__array: *const [usize; 6]) -> *const usize { __array as *const usize }

#[inline]
pub unsafe fn begin_const_Builtin_14(__array: *const [Builtin; 14]) -> *const Builtin { __array as *const Builtin }

#[inline]
pub unsafe fn begin_u32_1000(__array: *mut [u32; 1000]) -> *mut u32 { __array as *mut u32 }

#[inline]
pub unsafe fn begin_u32_8(__array: *mut [u32; 8]) -> *mut u32 { __array as *mut u32 }

#[inline]
pub unsafe fn begin_usize_6(__array: *mut [usize; 6]) -> *mut usize { __array as *mut usize }

#[inline]
pub unsafe fn begin_Flag_999(__array: *mut [Flag; 999]) -> *mut Flag { __array as *mut Flag }

#[inline]
pub unsafe fn end_const_u8_16(__array: *const [u8; 16]) -> *const u8 { (__array as *const u8).add(16) }

#[inline]
pub unsafe fn end_const_u32_1000(__array: *const [u32; 1000]) -> *const u32 { (__array as *const u32).add(1000) }

#[inline]
pub unsafe fn end_const_usize_6(__array: *const [usize; 6]) -> *const usize { (__array as *const usize).add(6) }

#[inline]
pub unsafe fn end_const_Builtin_14(__array: *const [Builtin; 14]) -> *const Builtin {
    (__array as *const Builtin).add(14)
}

#[inline]
pub unsafe fn end_u32_1000(__array: *mut [u32; 1000]) -> *mut u32 { (__array as *mut u32).add(1000) }

#[inline]
pub unsafe fn end_u32_8(__array: *mut [u32; 8]) -> *mut u32 { (__array as *mut u32).add(8) }

#[inline]
pub unsafe fn end_usize_6(__array: *mut [usize; 6]) -> *mut usize { (__array as *mut usize).add(6) }

#[inline]
pub unsafe fn end_Flag_999(__array: *mut [Flag; 999]) -> *mut Flag { (__array as *mut Flag).add(999) }

#[inline]
pub unsafe fn begin_vector_f64(__c: *mut vector_f64) -> __wrap_iter_f64_ptr { vector_f64::begin(__c) }

#[inline]
pub unsafe fn begin_vector_f32(__c: *mut vector_f32) -> __wrap_iter_f32_ptr { vector_f32::begin(__c) }

#[inline]
pub unsafe fn begin_vector_u32(__c: *mut vector_u32) -> __wrap_iter_u32_ptr { vector_u32::begin(__c) }

#[inline]
pub unsafe fn begin_vector_usize(__c: *mut vector_usize) -> __wrap_iter_usize_ptr {
    vector_usize::__Cr_begin_0d1a4(__c)
}

#[inline]
pub unsafe fn begin_SmallVector_f64_16(__c: *mut SmallVector_f64_16) -> *mut f64 { SmallVector_f64_16::begin(__c) }

#[inline]
pub unsafe fn begin_SmallVector_f32_16(__c: *mut SmallVector_f32_16) -> *mut f32 { SmallVector_f32_16::begin(__c) }

#[inline]
pub unsafe fn begin_SmallVector_u32_16(__c: *mut SmallVector_u32_16) -> *mut u32 { SmallVector_u32_16::begin(__c) }

#[inline]
pub unsafe fn begin_SmallVector_u32_8(__c: *mut SmallVector_u32_8) -> *mut u32 { SmallVector_u32_8::begin(__c) }

#[inline]
pub unsafe fn begin_SmallVector_usize_16(__c: *mut SmallVector_usize_16) -> *mut usize {
    SmallVector_usize_16::begin(__c)
}

#[inline]
pub unsafe fn begin_SmallVector_usize_8(__c: *mut SmallVector_usize_8) -> *mut usize { SmallVector_usize_8::begin(__c) }

#[inline]
pub unsafe fn begin_Vector_const_u8(__c: Vector_const_u8) -> *const u8 { __c.begin() }

#[inline]
pub unsafe fn begin_Vector_const_ValueType(__c: Vector_const_ValueType) -> *const ValueType { __c.begin() }

#[inline]
pub unsafe fn begin_iterator_range_const_bool_ptr(__c: iterator_range_const_bool_ptr) -> *const bool { __c.begin() }

#[inline]
pub unsafe fn begin_iterator_range_OpIndexIterator(__c: *mut iterator_range_OpIndexIterator) -> Graph_OpIndexIterator {
    iterator_range_OpIndexIterator::begin(__c)
}

#[inline]
pub unsafe fn begin_3c60(__c: *mut iterator_range_b68d) -> Graph_OperationIterator_const_Operation_const_Graph {
    iterator_range_b68d::begin(__c)
}

#[inline]
pub unsafe fn begin_ZoneVector_Entry(
    __c: *mut internal_ZoneVector_Entry_94e18,
) -> *mut BytecodeGenerator_ControlScope_DeferredCommands_Entry {
    internal_ZoneVector_Entry_94e18::begin(__c)
}

#[inline]
pub unsafe fn begin_array_ExternalPointerTag_0(
    __c: array_ExternalPointerTag_0,
) -> __wrap_iter_const_ExternalPointerTag_ptr {
    __c.begin()
}

#[inline]
pub unsafe fn begin_set_ElementsKind(__c: *const set_ElementsKind) -> __tree_const_iterator_ElementsKind_60fc {
    set_ElementsKind::begin_const(__c)
}

#[inline]
pub unsafe fn begin_25ce(__c: *const SmallVector_const_BasicBlock_ptr_16) -> *const *const BasicBlock {
    SmallVector_const_BasicBlock_ptr_16::begin(__c)
}

#[inline]
pub unsafe fn begin_Vector_const_bool(__c: Vector_const_bool) -> *const bool { __c.begin() }

#[inline]
pub unsafe fn begin_Vector_const_f64(__c: Vector_const_f64) -> *const f64 { __c.begin() }

#[inline]
pub unsafe fn begin_Vector_const_f32(__c: Vector_const_f32) -> *const f32 { __c.begin() }

#[inline]
pub unsafe fn begin_Vector_const_u8_42(__c: Vector_const_u8) -> *const u8 { __c.begin() }

#[inline]
pub unsafe fn begin_Vector_const_u32(__c: Vector_const_u32) -> *const u32 { __c.begin() }

#[inline]
pub unsafe fn begin_Vector_const_usize(__c: Vector_const_usize) -> *const usize { __c.begin() }

#[inline]
pub unsafe fn begin_Vector_const_u16(__c: Vector_const_u16) -> *const u16 { __c.begin() }

#[inline]
pub unsafe fn begin_Vector_const_MapRef(__c: Vector_const_MapRef) -> *const MapRef { __c.begin() }

#[inline]
pub unsafe fn begin_Vector_const_OpIndex(__c: Vector_const_OpIndex) -> *const OpIndex { __c.begin() }

#[inline]
pub unsafe fn begin_94d4(__c: Vector_const_RegisterRepresentation) -> *const RegisterRepresentation { __c.begin() }

#[inline]
pub unsafe fn begin_Vector_usize(__c: Vector_usize) -> *mut usize { __c.begin() }

#[inline]
pub unsafe fn begin_SmallZoneVector_Interval_1(__c: *const SmallZoneVector_Interval_1) -> *const Interval {
    SmallVector_Interval_1_bd67::begin_const(__c as *const SmallVector_Interval_1_bd67)
}

#[inline]
pub unsafe fn begin_6114(__c: *const SmallZoneVector_LiftoffVarState_16) -> *const LiftoffVarState {
    SmallVector_LiftoffVarState_be21::begin_const(__c as *const SmallVector_LiftoffVarState_be21)
}

#[inline]
pub unsafe fn begin_ZoneCompactSet_MapRef(__c: *const ZoneCompactSet_MapRef) -> ZoneCompactSet_MapRef_const_iterator {
    ZoneCompactSet_MapRef::begin(__c)
}

#[inline]
pub unsafe fn begin_Uses(__c: Node_Uses) -> Node_Uses_const_iterator { __c.begin() }

#[inline]
pub unsafe fn end_vector_f64(__c: *mut vector_f64) -> __wrap_iter_f64_ptr { vector_f64::end(__c) }

#[inline]
pub unsafe fn end_vector_f32(__c: *mut vector_f32) -> __wrap_iter_f32_ptr { vector_f32::end(__c) }

#[inline]
pub unsafe fn end_vector_u32(__c: *mut vector_u32) -> __wrap_iter_u32_ptr { vector_u32::end(__c) }

#[inline]
pub unsafe fn end_vector_usize(__c: *mut vector_usize) -> __wrap_iter_usize_ptr { vector_usize::__Cr_end_cc3a1(__c) }

#[inline]
pub unsafe fn end_SmallVector_f64_16(__c: *mut SmallVector_f64_16) -> *mut f64 { SmallVector_f64_16::end(__c) }

#[inline]
pub unsafe fn end_SmallVector_f32_16(__c: *mut SmallVector_f32_16) -> *mut f32 { SmallVector_f32_16::end(__c) }

#[inline]
pub unsafe fn end_SmallVector_u32_16(__c: *mut SmallVector_u32_16) -> *mut u32 { SmallVector_u32_16::end(__c) }

#[inline]
pub unsafe fn end_SmallVector_u32_8(__c: *mut SmallVector_u32_8) -> *mut u32 { SmallVector_u32_8::end(__c) }

#[inline]
pub unsafe fn end_SmallVector_usize_16(__c: *mut SmallVector_usize_16) -> *mut usize { SmallVector_usize_16::end(__c) }

#[inline]
pub unsafe fn end_SmallVector_usize_8(__c: *mut SmallVector_usize_8) -> *mut usize { SmallVector_usize_8::end(__c) }

#[inline]
pub unsafe fn end_Vector_const_u8(__c: Vector_const_u8) -> *const u8 { __c.end() }

#[inline]
pub unsafe fn end_Vector_const_ValueType(__c: Vector_const_ValueType) -> *const ValueType { __c.end() }

#[inline]
pub unsafe fn end_iterator_range_const_bool_ptr(__c: iterator_range_const_bool_ptr) -> *const bool { __c.end() }

#[inline]
pub unsafe fn end_iterator_range_OpIndexIterator(__c: *mut iterator_range_OpIndexIterator) -> Graph_OpIndexIterator {
    iterator_range_OpIndexIterator::end(__c)
}

#[inline]
pub unsafe fn end_e8ac(__c: *mut iterator_range_b68d) -> Graph_OperationIterator_const_Operation_const_Graph {
    iterator_range_b68d::end(__c)
}

#[inline]
pub unsafe fn end_ZoneVector_Node_ptr(__c: *mut internal_ZoneVector_Node_ptr_45226) -> *mut *mut Node {
    internal_ZoneVector_Node_ptr_45226::end(__c)
}

#[inline]
pub unsafe fn end_ZoneVector_Entry(
    __c: *mut internal_ZoneVector_Entry_94e18,
) -> *mut BytecodeGenerator_ControlScope_DeferredCommands_Entry {
    internal_ZoneVector_Entry_94e18::end(__c)
}

#[inline]
pub unsafe fn end_array_ExternalPointerTag_0(
    __c: array_ExternalPointerTag_0,
) -> __wrap_iter_const_ExternalPointerTag_ptr {
    __c.end()
}

#[inline]
pub unsafe fn end_set_ElementsKind(__c: *const set_ElementsKind) -> __tree_const_iterator_ElementsKind_60fc {
    set_ElementsKind::end(__c)
}

#[inline]
pub unsafe fn end_3c02(__c: *const SmallVector_const_BasicBlock_ptr_16) -> *const *const BasicBlock {
    SmallVector_const_BasicBlock_ptr_16::end(__c)
}

#[inline]
pub unsafe fn end_Vector_const_bool(__c: Vector_const_bool) -> *const bool { __c.end() }

#[inline]
pub unsafe fn end_Vector_const_f64(__c: Vector_const_f64) -> *const f64 { __c.end() }

#[inline]
pub unsafe fn end_Vector_const_f32(__c: Vector_const_f32) -> *const f32 { __c.end() }

#[inline]
pub unsafe fn end_Vector_const_u8_57(__c: Vector_const_u8) -> *const u8 { __c.end() }

#[inline]
pub unsafe fn end_Vector_const_u32(__c: Vector_const_u32) -> *const u32 { __c.end() }

#[inline]
pub unsafe fn end_Vector_const_usize(__c: Vector_const_usize) -> *const usize { __c.end() }

#[inline]
pub unsafe fn end_Vector_const_u16(__c: Vector_const_u16) -> *const u16 { __c.end() }

#[inline]
pub unsafe fn end_Vector_const_MapRef(__c: Vector_const_MapRef) -> *const MapRef { __c.end() }

#[inline]
pub unsafe fn end_Vector_const_OpIndex(__c: Vector_const_OpIndex) -> *const OpIndex { __c.end() }

#[inline]
pub unsafe fn end_bfb7(__c: Vector_const_RegisterRepresentation) -> *const RegisterRepresentation { __c.end() }

#[inline]
pub unsafe fn end_Vector_usize(__c: Vector_usize) -> *mut usize { __c.end() }

#[inline]
pub unsafe fn end_SmallZoneVector_Interval_1(__c: *const SmallZoneVector_Interval_1) -> *const Interval {
    SmallVector_Interval_1_bd67::end(__c as *const SmallVector_Interval_1_bd67)
}

#[inline]
pub unsafe fn end_4475(__c: *const SmallZoneVector_LiftoffVarState_16) -> *const LiftoffVarState {
    SmallVector_LiftoffVarState_be21::end_const(__c as *const SmallVector_LiftoffVarState_be21)
}

#[inline]
pub unsafe fn end_ZoneCompactSet_MapRef(__c: *const ZoneCompactSet_MapRef) -> ZoneCompactSet_MapRef_const_iterator {
    ZoneCompactSet_MapRef::end(__c)
}

#[inline]
pub unsafe fn end_Uses(__c: Node_Uses) -> Node_Uses_const_iterator { __c.end() }

#[inline]
pub unsafe fn cbegin_Vector_const_u8(__c: Vector_const_u8) -> *const u8 { begin_Vector_const_u8_42(__c) }

#[inline]
pub unsafe fn cbegin_Vector_const_u16(__c: Vector_const_u16) -> *const u16 { begin_Vector_const_u16(__c) }

#[inline]
pub unsafe fn cend_Vector_const_u8(__c: Vector_const_u8) -> *const u8 { end_Vector_const_u8_57(__c) }

#[inline]
pub unsafe fn cend_Vector_const_u16(__c: Vector_const_u16) -> *const u16 { end_Vector_const_u16(__c) }
