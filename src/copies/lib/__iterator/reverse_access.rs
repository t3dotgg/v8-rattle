// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/reverse_access.h

use crate::lib::__iterator::reverse_iterator::reverse_iterator;
use crate::src::base::iterator::iterator_range;
use crate::src::base::small_vector::{base_SmallVector_cb3a9, base_SmallVector_fb147};
use crate::src::base::unique_array::UniqueArray;
use crate::src::codegen::reglist_base::{RegListBase, RegListBase_ReverseIterator};
use crate::src::codegen::x64::register_x64::Register;
use crate::src::compiler::backend::instruction::InstructionBlock;
use crate::src::maglev::maglev_assembler::RepeatIterator_Register;
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_code_generator::ExceptionHandlerTrampolineBuilder_Move;
use crate::src::maglev::maglev_graph::Graph;
use crate::src::wasm::baseline::liftoff_varstate::LiftoffVarState;
use crate::src::wasm::value_type::ValueType;
use crate::src::zone::zone_containers::{SmallZoneVector, ZoneVector};

#[inline]
pub unsafe fn rbegin_UniqueArray_ValueType(__c: *mut UniqueArray<ValueType>) -> reverse_iterator<*mut ValueType> {
    // --------
    <UniqueArray<ValueType>>::rbegin(__c)
}

#[inline]
pub unsafe fn rbegin_f4f1(__c: iterator_range<RepeatIterator_Register>) -> reverse_iterator<RepeatIterator_Register> {
    // --------
    __c.base_rbegin_const_841eb()
}

#[inline]
pub unsafe fn rbegin_RegListBase_Register(__c: RegListBase<Register>) -> RegListBase_ReverseIterator<Register> {
    // --------
    __c.rbegin()
}

#[inline]
pub unsafe fn rbegin_c40c(__c: *mut SmallZoneVector<LiftoffVarState, 16>) -> reverse_iterator<*mut LiftoffVarState> {
    // --------
    base_SmallVector_cb3a9::<LiftoffVarState, 16>::rbegin(__c as *mut base_SmallVector_cb3a9<LiftoffVarState, 16>)
}

#[inline]
pub unsafe fn rbegin_Graph(__c: *mut Graph) -> reverse_iterator<*const *mut BasicBlock> {
    // --------
    Graph::rbegin(__c)
}

#[inline]
pub unsafe fn rbegin_SmallVector_Move_16(
    __c: *const base_SmallVector_fb147<ExceptionHandlerTrampolineBuilder_Move, 16>,
) -> reverse_iterator<*mut ExceptionHandlerTrampolineBuilder_Move> {
    // --------
    <base_SmallVector_fb147<ExceptionHandlerTrampolineBuilder_Move, 16>>::rbegin_const(__c)
}

#[inline]
pub unsafe fn rbegin_ZoneVector_InstructionBlock_ptr(
    __c: *const ZoneVector<*mut InstructionBlock>,
) -> reverse_iterator<*const *mut InstructionBlock> {
    // --------
    ZoneVector::<*mut InstructionBlock>::rbegin_const(__c)
}

#[inline]
pub unsafe fn rend_UniqueArray_ValueType(__c: *mut UniqueArray<ValueType>) -> reverse_iterator<*mut ValueType> {
    // --------
    <UniqueArray<ValueType>>::rend(__c)
}

#[inline]
pub unsafe fn rend_09ac(__c: iterator_range<RepeatIterator_Register>) -> reverse_iterator<RepeatIterator_Register> {
    // --------
    __c.base_rend_const_4ca6f()
}

#[inline]
pub unsafe fn rend_RegListBase_Register(__c: RegListBase<Register>) -> RegListBase_ReverseIterator<Register> {
    // --------
    __c.rend()
}

#[inline]
pub unsafe fn rend_142a(__c: *mut SmallZoneVector<LiftoffVarState, 16>) -> reverse_iterator<*mut LiftoffVarState> {
    // --------
    base_SmallVector_cb3a9::<LiftoffVarState, 16>::rend(__c as *mut base_SmallVector_cb3a9<LiftoffVarState, 16>)
}

#[inline]
pub unsafe fn rend_Graph(__c: *mut Graph) -> reverse_iterator<*const *mut BasicBlock> {
    // --------
    Graph::rend(__c)
}

#[inline]
pub unsafe fn rend_SmallVector_Move_16(
    __c: *const base_SmallVector_fb147<ExceptionHandlerTrampolineBuilder_Move, 16>,
) -> reverse_iterator<*mut ExceptionHandlerTrampolineBuilder_Move> {
    // --------
    <base_SmallVector_fb147<ExceptionHandlerTrampolineBuilder_Move, 16>>::rend_const(__c)
}

#[inline]
pub unsafe fn rend_ZoneVector_InstructionBlock_ptr(
    __c: *const ZoneVector<*mut InstructionBlock>,
) -> reverse_iterator<*const *mut InstructionBlock> {
    // --------
    ZoneVector::<*mut InstructionBlock>::rend_const(__c)
}
