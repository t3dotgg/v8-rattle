//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/fill_n.h

use crate::include::cppgc::internal::caged_heap_local_data::AgeTable_Age;
use crate::lib::__atomic::atomic::atomic_u32;
use crate::lib::__bit_reference::{
    __bit_iterator___bitset_2_128_0, __bit_iterator_vector_bool_0, __specialized_algorithm___fill_n_105e,
    __specialized_algorithm___fill_n_2e3a,
};
use crate::lib::__utility::convert_to_integral::{
    __Cr___convert_to_integral_usize_33f73, __convert_to_integral, __convert_to_integral_u32,
};
use crate::lib::regex::csub_match;
use crate::src::base::vector::Vector_const_u8;
use crate::src::codegen::source_position::SourcePosition;
use crate::src::compiler::backend::instruction::InstructionOperand;
use crate::src::compiler::backend::register_allocator::LifetimePosition;
use crate::src::compiler::node::Node;
use crate::src::compiler::turboshaft::index::{BlockIndex, OpIndex};
use crate::src::compiler::turboshaft::types::Type;
use crate::src::copies::lib::__hash_table::{
    __hash_node_base_83ab, __hash_node_base___hash_node_Builtin_void_ptr_ptr, __hash_node_base_f4a0,
};
use crate::src::copies::lib::__iterator::wrap_iter::{__wrap_iter_Entry_ptr_ptr, __wrap_iter_u8_ptr};
use crate::src::flags::flags::FlagValue_i32;
use crate::src::heap::cppgc_internal::free_list::FreeList_Entry;
use crate::src::ic::stub_cache::StubCache_Entry;
use crate::src::maglev::maglev_ir::ValueNode;
use crate::src::objects::slots::{
    SlotBase_UnalignedSlot_f32_f32_1, SlotBase_UnalignedSlot_f64_f64_1, SlotBase_UnalignedSlot_i16_i16_1,
    SlotBase_UnalignedSlot_i32_i32_1, SlotBase_UnalignedSlot_i8_i8_1, SlotBase_UnalignedSlot_isize_isize_1,
    SlotBase_UnalignedSlot_u16_u16_1, SlotBase_UnalignedSlot_u32_u32_1, SlotBase_UnalignedSlot_u8_u8_1,
    SlotBase_UnalignedSlot_usize_usize_1, UnalignedSlot_f32, UnalignedSlot_f32_Reference, UnalignedSlot_f64,
    UnalignedSlot_f64_Reference, UnalignedSlot_i16, UnalignedSlot_i16_Reference, UnalignedSlot_i32,
    UnalignedSlot_i32_Reference, UnalignedSlot_i8, UnalignedSlot_i8_Reference, UnalignedSlot_isize,
    UnalignedSlot_isize_Reference, UnalignedSlot_u16, UnalignedSlot_u16_Reference, UnalignedSlot_u32,
    UnalignedSlot_u32_Reference, UnalignedSlot_u8, UnalignedSlot_u8_Reference, UnalignedSlot_usize,
    UnalignedSlot_usize_Reference,
};
use crate::src::regexp::experimental::experimental_interpreter::{
    NfaInterpreter_u16_LastInputIndex, NfaInterpreter_u8_LastInputIndex,
};
use crate::src::wasm::value_type::ValueType;

#[inline]
pub unsafe fn __fill_n_bool_ptr_isize_bool_0(
    mut __first: *mut bool,
    mut __n: isize,
    __value: *const bool,
) -> *mut bool {
    while __n > 0 {
        *__first = *__value;
        __first = __first.add(1);
        __n = __n.wrapping_sub(1);
    }
    __first
}

#[inline]
pub unsafe fn __fill_n_bool_ptr_usize_bool_0(
    mut __first: *mut bool,
    mut __n: usize,
    __value: *const bool,
) -> *mut bool {
    while __n > 0 {
        *__first = *__value;
        __first = __first.add(1);
        __n = __n.wrapping_sub(1);
    }
    __first
}

#[inline]
pub unsafe fn __fill_n_i8_ptr_i32_i8_0(mut __first: *mut i8, mut __n: i32, __value: *const i8) -> *mut i8 {
    while __n > 0 {
        *__first = *__value;
        __first = __first.add(1);
        __n = __n.wrapping_sub(1);
    }
    __first
}

#[inline]
pub unsafe fn __fill_n_Age_ptr_isize_Age_0(
    mut __first: *mut AgeTable_Age,
    mut __n: isize,
    __value: *const AgeTable_Age,
) -> *mut AgeTable_Age {
    while __n > 0 {
        *__first = *__value;
        __first = __first.add(1);
        __n = __n.wrapping_sub(1);
    }
    __first
}

#[inline]
pub unsafe fn __fill_n_f64_ptr_isize_f64_0(mut __first: *mut f64, mut __n: isize, __value: *const f64) -> *mut f64 {
    while __n > 0 {
        *__first = *__value;
        __first = __first.add(1);
        __n = __n.wrapping_sub(1);
    }
    __first
}

#[inline]
pub unsafe fn __fill_n_f32_ptr_isize_f32_0(mut __first: *mut f32, mut __n: isize, __value: *const f32) -> *mut f32 {
    while __n > 0 {
        *__first = *__value;
        __first = __first.add(1);
        __n = __n.wrapping_sub(1);
    }
    __first
}

#[inline]
pub unsafe fn __fill_n_i32_ptr_isize_i32_0(mut __first: *mut i32, mut __n: isize, __value: *const i32) -> *mut i32 {
    while __n > 0 {
        *__first = *__value;
        __first = __first.add(1);
        __n = __n.wrapping_sub(1);
    }
    __first
}

#[inline]
pub unsafe fn __fill_n_isize_ptr_isize_isize_0(
    mut __first: *mut isize,
    mut __n: isize,
    __value: *const isize,
) -> *mut isize {
    while __n > 0 {
        *__first = *__value;
        __first = __first.add(1);
        __n = __n.wrapping_sub(1);
    }
    __first
}

#[inline]
pub unsafe fn __fill_n_isize_ptr_usize_isize_0(
    mut __first: *mut isize,
    mut __n: usize,
    __value: *const isize,
) -> *mut isize {
    while __n > 0 {
        *__first = *__value;
        __first = __first.add(1);
        __n = __n.wrapping_sub(1);
    }
    __first
}

#[inline]
pub unsafe fn __fill_n_i16_ptr_isize_i16_0(mut __first: *mut i16, mut __n: isize, __value: *const i16) -> *mut i16 {
    while __n > 0 {
        *__first = *__value;
        __first = __first.add(1);
        __n = __n.wrapping_sub(1);
    }
    __first
}

#[inline]
pub unsafe fn __fill_n_i8_ptr_isize_i8_0(mut __first: *mut i8, mut __n: isize, __value: *const i8) -> *mut i8 {
    while __n > 0 {
        *__first = *__value;
        __first = __first.add(1);
        __n = __n.wrapping_sub(1);
    }
    __first
}

#[inline]
pub unsafe fn __fill_n_14d9(
    mut __first: *mut *mut __hash_node_base_83ab,
    mut __n: usize,
    __value: *const *mut rt::c_void,
) -> *mut *mut __hash_node_base_83ab {
    while __n > 0 {
        *__first = std::ptr::null_mut::<__hash_node_base_83ab>();
        __first = __first.add(1);
        __n = __n.wrapping_sub(1);
    }
    __first
}

#[inline]
pub unsafe fn __fill_n_16a4(
    mut __first: *mut *mut __hash_node_base_f4a0,
    mut __n: usize,
    __value: *const *mut rt::c_void,
) -> *mut *mut __hash_node_base_f4a0 {
    while __n > 0 {
        *__first = std::ptr::null_mut::<__hash_node_base_f4a0>();
        __first = __first.add(1);
        __n = __n.wrapping_sub(1);
    }
    __first
}

#[inline]
pub unsafe fn __fill_n_4ed9(
    mut __first: *mut *mut __hash_node_base___hash_node_Builtin_void_ptr_ptr,
    mut __n: usize,
    __value: *const *mut rt::c_void,
) -> *mut *mut __hash_node_base___hash_node_Builtin_void_ptr_ptr {
    while __n > 0 {
        *__first = std::ptr::null_mut::<__hash_node_base___hash_node_Builtin_void_ptr_ptr>();
        __first = __first.add(1);
        __n = __n.wrapping_sub(1);
    }
    __first
}

#[inline]
pub unsafe fn __fill_n_5f3d(
    mut __first: __wrap_iter_Entry_ptr_ptr,
    mut __n: isize,
    __value: *const *mut rt::c_void,
) -> __wrap_iter_Entry_ptr_ptr {
    while __n > 0 {
        *__first.op_deref() = std::ptr::null_mut::<FreeList_Entry>();
        __wrap_iter_Entry_ptr_ptr::op_inc(&raw mut __first);
        __n = __n.wrapping_sub(1);
    }
    __first
}

#[inline]
pub unsafe fn __fill_n___wrap_iter_u8_ptr_isize_i32_0(
    mut __first: __wrap_iter_u8_ptr,
    mut __n: isize,
    __value: *const i32,
) -> __wrap_iter_u8_ptr {
    while __n > 0 {
        *__first.op_deref() = *__value as u8;
        __wrap_iter_u8_ptr::op_inc(&raw mut __first);
        __n = __n.wrapping_sub(1);
    }
    __first
}

#[inline]
pub unsafe fn __fill_n_atomic_u32_ptr_f387(
    mut __first: *mut atomic_u32,
    mut __n: u32,
    __value: *const FlagValue_i32,
) -> *mut atomic_u32 {
    while __n > 0 {
        atomic_u32::op_assign(__first, (*__value).to_i32() as u32);
        __first = __first.add(1);
        __n = __n.wrapping_sub(1);
    }
    __first
}

#[inline]
pub unsafe fn __fill_n_csub_match_ptr_f5f7(
    mut __first: *mut csub_match,
    mut __n: usize,
    __value: *const csub_match,
) -> *mut csub_match {
    while __n > 0 {
        csub_match::op_assign(__first, __value);
        __first = __first.add(1);
        __n = __n.wrapping_sub(1);
    }
    __first
}

#[inline]
pub unsafe fn __fill_n_u8_ptr_i32_i32_0(mut __first: *mut u8, mut __n: i32, __value: *const i32) -> *mut u8 {
    while __n > 0 {
        *__first = *__value as u8;
        __first = __first.add(1);
        __n = __n.wrapping_sub(1);
    }
    __first
}

#[inline]
pub unsafe fn __fill_n_u8_ptr_isize_i32_0(mut __first: *mut u8, mut __n: isize, __value: *const i32) -> *mut u8 {
    while __n > 0 {
        *__first = *__value as u8;
        __first = __first.add(1);
        __n = __n.wrapping_sub(1);
    }
    __first
}

#[inline]
pub unsafe fn __fill_n_u8_ptr_isize_u8_0(mut __first: *mut u8, mut __n: isize, __value: *const u8) -> *mut u8 {
    while __n > 0 {
        *__first = *__value;
        __first = __first.add(1);
        __n = __n.wrapping_sub(1);
    }
    __first
}

#[inline]
pub unsafe fn __fill_n_u8_ptr_u32_i32_0(mut __first: *mut u8, mut __n: u32, __value: *const i32) -> *mut u8 {
    while __n > 0 {
        *__first = *__value as u8;
        __first = __first.add(1);
        __n = __n.wrapping_sub(1);
    }
    __first
}

#[inline]
pub unsafe fn __fill_n_u8_ptr_usize_u8_0(mut __first: *mut u8, mut __n: usize, __value: *const u8) -> *mut u8 {
    while __n > 0 {
        *__first = *__value;
        __first = __first.add(1);
        __n = __n.wrapping_sub(1);
    }
    __first
}

#[inline]
pub unsafe fn __fill_n_u32_ptr_i32_i32_0(mut __first: *mut u32, mut __n: i32, __value: *const i32) -> *mut u32 {
    while __n > 0 {
        *__first = *__value as u32;
        __first = __first.add(1);
        __n = __n.wrapping_sub(1);
    }
    __first
}

#[inline]
pub unsafe fn __fill_n_u32_ptr_isize_u32_0(mut __first: *mut u32, mut __n: isize, __value: *const u32) -> *mut u32 {
    while __n > 0 {
        *__first = *__value;
        __first = __first.add(1);
        __n = __n.wrapping_sub(1);
    }
    __first
}

#[inline]
pub unsafe fn __fill_n_u32_ptr_u32_i32_0(mut __first: *mut u32, mut __n: u32, __value: *const i32) -> *mut u32 {
    while __n > 0 {
        *__first = *__value as u32;
        __first = __first.add(1);
        __n = __n.wrapping_sub(1);
    }
    __first
}

#[inline]
pub unsafe fn __fill_n_u32_ptr_usize_u32_0(mut __first: *mut u32, mut __n: usize, __value: *const u32) -> *mut u32 {
    while __n > 0 {
        *__first = *__value;
        __first = __first.add(1);
        __n = __n.wrapping_sub(1);
    }
    __first
}

#[inline]
pub unsafe fn __fill_n_usize_ptr_i32_i32_0(mut __first: *mut usize, mut __n: i32, __value: *const i32) -> *mut usize {
    while __n > 0 {
        *__first = *__value as usize;
        __first = __first.add(1);
        __n = __n.wrapping_sub(1);
    }
    __first
}

#[inline]
pub unsafe fn __fill_n_usize_ptr_i32_usize_0(
    mut __first: *mut usize,
    mut __n: i32,
    __value: *const usize,
) -> *mut usize {
    while __n > 0 {
        *__first = *__value;
        __first = __first.add(1);
        __n = __n.wrapping_sub(1);
    }
    __first
}

#[inline]
pub unsafe fn __fill_n_usize_ptr_isize_i32_0(
    mut __first: *mut usize,
    mut __n: isize,
    __value: *const i32,
) -> *mut usize {
    while __n > 0 {
        *__first = *__value as usize;
        __first = __first.add(1);
        __n = __n.wrapping_sub(1);
    }
    __first
}

#[inline]
pub unsafe fn __fill_n_usize_ptr_isize_usize_0(
    mut __first: *mut usize,
    mut __n: isize,
    __value: *const usize,
) -> *mut usize {
    while __n > 0 {
        *__first = *__value;
        __first = __first.add(1);
        __n = __n.wrapping_sub(1);
    }
    __first
}

#[inline]
pub unsafe fn __fill_n_usize_ptr_usize_usize_0(
    mut __first: *mut usize,
    mut __n: usize,
    __value: *const usize,
) -> *mut usize {
    while __n > 0 {
        *__first = *__value;
        __first = __first.add(1);
        __n = __n.wrapping_sub(1);
    }
    __first
}

#[inline]
pub unsafe fn __fill_n_u16_ptr_isize_u16_0(mut __first: *mut u16, mut __n: isize, __value: *const u16) -> *mut u16 {
    while __n > 0 {
        *__first = *__value;
        __first = __first.add(1);
        __n = __n.wrapping_sub(1);
    }
    __first
}

#[inline]
pub unsafe fn __fill_n_a708(
    mut __first: *mut Vector_const_u8,
    mut __n: usize,
    __value: *const Vector_const_u8,
) -> *mut Vector_const_u8 {
    while __n > 0 {
        *__first = *__value;
        __first = __first.add(1);
        __n = __n.wrapping_sub(1);
    }
    __first
}

#[inline]
pub unsafe fn __fill_n_40f2(
    mut __first: *mut SourcePosition,
    mut __n: isize,
    __value: *const SourcePosition,
) -> *mut SourcePosition {
    while __n > 0 {
        *__first = *__value;
        __first = __first.add(1);
        __n = __n.wrapping_sub(1);
    }
    __first
}

#[inline]
pub unsafe fn __fill_n_Entry_ptr_isize_Entry_0(
    mut __first: *mut StubCache_Entry,
    mut __n: isize,
    __value: *const StubCache_Entry,
) -> *mut StubCache_Entry {
    while __n > 0 {
        *__first = *__value;
        __first = __first.add(1);
        __n = __n.wrapping_sub(1);
    }
    __first
}

#[inline]
pub unsafe fn __fill_n_UnalignedSlot_f64_i32_f64_0(
    mut __first: UnalignedSlot_f64,
    mut __n: i32,
    __value: *const f64,
) -> UnalignedSlot_f64 {
    while __n > 0 {
        UnalignedSlot_f64_Reference::op_assign(&mut __first.op_deref(), *__value);
        SlotBase_UnalignedSlot_f64_f64_1::op_inc(&raw mut __first.base);
        __n = __n.wrapping_sub(1);
    }
    __first
}

#[inline]
pub unsafe fn __fill_n_UnalignedSlot_f32_i32_f32_0(
    mut __first: UnalignedSlot_f32,
    mut __n: i32,
    __value: *const f32,
) -> UnalignedSlot_f32 {
    while __n > 0 {
        UnalignedSlot_f32_Reference::op_assign(&mut __first.op_deref(), *__value);
        SlotBase_UnalignedSlot_f32_f32_1::op_inc(&raw mut __first.base);
        __n = __n.wrapping_sub(1);
    }
    __first
}

#[inline]
pub unsafe fn __fill_n_UnalignedSlot_i32_i32_i32_0(
    mut __first: UnalignedSlot_i32,
    mut __n: i32,
    __value: *const i32,
) -> UnalignedSlot_i32 {
    while __n > 0 {
        UnalignedSlot_i32_Reference::op_assign(&mut __first.op_deref(), *__value);
        SlotBase_UnalignedSlot_i32_i32_1::op_inc(&raw mut __first.base);
        __n = __n.wrapping_sub(1);
    }
    __first
}

#[inline]
pub unsafe fn __fill_n_UnalignedSlot_isize_i32_isize_0(
    mut __first: UnalignedSlot_isize,
    mut __n: i32,
    __value: *const isize,
) -> UnalignedSlot_isize {
    while __n > 0 {
        UnalignedSlot_isize_Reference::op_assign(&mut __first.op_deref(), *__value);
        SlotBase_UnalignedSlot_isize_isize_1::op_inc(&raw mut __first.base);
        __n = __n.wrapping_sub(1);
    }
    __first
}

#[inline]
pub unsafe fn __fill_n_UnalignedSlot_i16_i32_i16_0(
    mut __first: UnalignedSlot_i16,
    mut __n: i32,
    __value: *const i16,
) -> UnalignedSlot_i16 {
    while __n > 0 {
        UnalignedSlot_i16_Reference::op_assign(&mut __first.op_deref(), *__value);
        SlotBase_UnalignedSlot_i16_i16_1::op_inc(&raw mut __first.base);
        __n = __n.wrapping_sub(1);
    }
    __first
}

#[inline]
pub unsafe fn __fill_n_UnalignedSlot_i8_i32_i8_0(
    mut __first: UnalignedSlot_i8,
    mut __n: i32,
    __value: *const i8,
) -> UnalignedSlot_i8 {
    while __n > 0 {
        UnalignedSlot_i8_Reference::op_assign(&mut __first.op_deref(), *__value);
        SlotBase_UnalignedSlot_i8_i8_1::op_inc(&raw mut __first.base);
        __n = __n.wrapping_sub(1);
    }
    __first
}

#[inline]
pub unsafe fn __fill_n_UnalignedSlot_u8_i32_u8_0(
    mut __first: UnalignedSlot_u8,
    mut __n: i32,
    __value: *const u8,
) -> UnalignedSlot_u8 {
    while __n > 0 {
        UnalignedSlot_u8_Reference::op_assign(&mut __first.op_deref(), *__value);
        SlotBase_UnalignedSlot_u8_u8_1::op_inc(&raw mut __first.base);
        __n = __n.wrapping_sub(1);
    }
    __first
}

#[inline]
pub unsafe fn __fill_n_UnalignedSlot_u32_i32_u32_0(
    mut __first: UnalignedSlot_u32,
    mut __n: i32,
    __value: *const u32,
) -> UnalignedSlot_u32 {
    while __n > 0 {
        UnalignedSlot_u32_Reference::op_assign(&mut __first.op_deref(), *__value);
        SlotBase_UnalignedSlot_u32_u32_1::op_inc(&raw mut __first.base);
        __n = __n.wrapping_sub(1);
    }
    __first
}

#[inline]
pub unsafe fn __fill_n_UnalignedSlot_usize_i32_usize_0(
    mut __first: UnalignedSlot_usize,
    mut __n: i32,
    __value: *const usize,
) -> UnalignedSlot_usize {
    while __n > 0 {
        UnalignedSlot_usize_Reference::op_assign(&mut __first.op_deref(), *__value);
        SlotBase_UnalignedSlot_usize_usize_1::op_inc(&raw mut __first.base);
        __n = __n.wrapping_sub(1);
    }
    __first
}

#[inline]
pub unsafe fn __fill_n_UnalignedSlot_u16_i32_u16_0(
    mut __first: UnalignedSlot_u16,
    mut __n: i32,
    __value: *const u16,
) -> UnalignedSlot_u16 {
    while __n > 0 {
        UnalignedSlot_u16_Reference::op_assign(&mut __first.op_deref(), *__value);
        SlotBase_UnalignedSlot_u16_u16_1::op_inc(&raw mut __first.base);
        __n = __n.wrapping_sub(1);
    }
    __first
}

#[inline]
pub unsafe fn __fill_n_ff18(
    mut __first: *mut InstructionOperand,
    mut __n: isize,
    __value: *const InstructionOperand,
) -> *mut InstructionOperand {
    while __n > 0 {
        *__first = *__value;
        __first = __first.add(1);
        __n = __n.wrapping_sub(1);
    }
    __first
}

#[inline]
pub unsafe fn __fill_n_f4f4(
    mut __first: *mut LifetimePosition,
    mut __n: usize,
    __value: *const LifetimePosition,
) -> *mut LifetimePosition {
    while __n > 0 {
        *__first = *__value;
        __first = __first.add(1);
        __n = __n.wrapping_sub(1);
    }
    __first
}

#[inline]
pub unsafe fn __fill_n_Node_ptr_ptr_i32_Node_ptr_0(
    mut __first: *mut *mut Node,
    mut __n: i32,
    __value: *const *mut Node,
) -> *mut *mut Node {
    while __n > 0 {
        *__first = *__value;
        __first = __first.add(1);
        __n = __n.wrapping_sub(1);
    }
    __first
}

#[inline]
pub unsafe fn __fill_n_BlockIndex_ptr_7847(
    mut __first: *mut BlockIndex,
    mut __n: isize,
    __value: *const BlockIndex,
) -> *mut BlockIndex {
    while __n > 0 {
        *__first = *__value;
        __first = __first.add(1);
        __n = __n.wrapping_sub(1);
    }
    __first
}

#[inline]
pub unsafe fn __fill_n_OpIndex_ptr_isize_OpIndex_0(
    mut __first: *mut OpIndex,
    mut __n: isize,
    __value: *const OpIndex,
) -> *mut OpIndex {
    while __n > 0 {
        *__first = *__value;
        __first = __first.add(1);
        __n = __n.wrapping_sub(1);
    }
    __first
}

#[inline]
pub unsafe fn __fill_n_OpIndex_ptr_usize_OpIndex_0(
    mut __first: *mut OpIndex,
    mut __n: usize,
    __value: *const OpIndex,
) -> *mut OpIndex {
    while __n > 0 {
        *__first = *__value;
        __first = __first.add(1);
        __n = __n.wrapping_sub(1);
    }
    __first
}

#[inline]
pub unsafe fn __fill_n_Type_ptr_isize_Type_0(
    mut __first: *mut Type,
    mut __n: isize,
    __value: *const Type,
) -> *mut Type {
    while __n > 0 {
        *__first = *__value;
        __first = __first.add(1);
        __n = __n.wrapping_sub(1);
    }
    __first
}

#[inline]
pub unsafe fn __fill_n_13f4(
    mut __first: *mut *mut ValueNode,
    mut __n: usize,
    __value: *const *mut ValueNode,
) -> *mut *mut ValueNode {
    while __n > 0 {
        *__first = *__value;
        __first = __first.add(1);
        __n = __n.wrapping_sub(1);
    }
    __first
}

#[inline]
pub unsafe fn __fill_n_24c1(
    mut __first: *mut NfaInterpreter_u8_LastInputIndex,
    mut __n: isize,
    __value: *const NfaInterpreter_u8_LastInputIndex,
) -> *mut NfaInterpreter_u8_LastInputIndex {
    while __n > 0 {
        *__first = *__value;
        __first = __first.add(1);
        __n = __n.wrapping_sub(1);
    }
    __first
}

#[inline]
pub unsafe fn __fill_n_7ce3(
    mut __first: *mut NfaInterpreter_u16_LastInputIndex,
    mut __n: isize,
    __value: *const NfaInterpreter_u16_LastInputIndex,
) -> *mut NfaInterpreter_u16_LastInputIndex {
    while __n > 0 {
        *__first = *__value;
        __first = __first.add(1);
        __n = __n.wrapping_sub(1);
    }
    __first
}

#[inline]
pub unsafe fn __fill_n_ValueType_ptr_u32_ValueType_0(
    mut __first: *mut ValueType,
    mut __n: u32,
    __value: *const ValueType,
) -> *mut ValueType {
    while __n > 0 {
        *__first = *__value;
        __first = __first.add(1);
        __n = __n.wrapping_sub(1);
    }
    __first
}

#[inline]
pub unsafe fn __fill_n_d9e1(
    __first: __bit_iterator___bitset_2_128_0,
    __n: usize,
    __value: *const bool,
) -> __bit_iterator___bitset_2_128_0 {
    __specialized_algorithm___fill_n_2e3a::call_usize_bool(__first, __n, __value)
}

#[inline]
pub unsafe fn __fill_n_ac04(
    __first: __bit_iterator_vector_bool_0,
    __n: usize,
    __value: *const bool,
) -> __bit_iterator_vector_bool_0 {
    __specialized_algorithm___fill_n_105e::call_usize_bool(__first, __n, __value)
}

#[inline]
pub unsafe fn fill_n_bool_ptr_usize_bool(__first: *mut bool, __n: usize, __value: *const bool) -> *mut bool {
    __fill_n_bool_ptr_usize_bool_0(__first, __Cr___convert_to_integral_usize_33f73(__n), __value)
}

#[inline]
pub unsafe fn fill_n_i8_ptr_i32_i8(__first: *mut i8, __n: i32, __value: *const i8) -> *mut i8 {
    __fill_n_i8_ptr_i32_i8_0(__first, __convert_to_integral(__n), __value)
}

#[inline]
pub unsafe fn fill_n_isize_ptr_usize_isize(__first: *mut isize, __n: usize, __value: *const isize) -> *mut isize {
    __fill_n_isize_ptr_usize_isize_0(__first, __Cr___convert_to_integral_usize_33f73(__n), __value)
}

#[inline]
pub unsafe fn fill_n_ee20(
    __first: __bit_iterator___bitset_2_128_0,
    __n: usize,
    __value: *const bool,
) -> __bit_iterator___bitset_2_128_0 {
    __fill_n_d9e1(__first, __Cr___convert_to_integral_usize_33f73(__n), __value)
}

#[inline]
pub unsafe fn fill_n_b064(
    __first: __bit_iterator_vector_bool_0,
    __n: usize,
    __value: *const bool,
) -> __bit_iterator_vector_bool_0 {
    __fill_n_ac04(__first, __Cr___convert_to_integral_usize_33f73(__n), __value)
}

#[inline]
pub unsafe fn fill_n_1107(
    __first: *mut *mut __hash_node_base_83ab,
    __n: usize,
    __value: *const *mut rt::c_void,
) -> *mut *mut __hash_node_base_83ab {
    __fill_n_14d9(__first, __Cr___convert_to_integral_usize_33f73(__n), __value)
}

#[inline]
pub unsafe fn fill_n_a935(
    __first: *mut *mut __hash_node_base_f4a0,
    __n: usize,
    __value: *const *mut rt::c_void,
) -> *mut *mut __hash_node_base_f4a0 {
    __fill_n_16a4(__first, __Cr___convert_to_integral_usize_33f73(__n), __value)
}

#[inline]
pub unsafe fn fill_n_8232(
    __first: *mut *mut __hash_node_base___hash_node_Builtin_void_ptr_ptr,
    __n: usize,
    __value: *const *mut rt::c_void,
) -> *mut *mut __hash_node_base___hash_node_Builtin_void_ptr_ptr {
    __fill_n_4ed9(__first, __Cr___convert_to_integral_usize_33f73(__n), __value)
}

#[inline]
pub unsafe fn fill_n_atomic_u32_ptr_u32_FlagValue_i32(
    __first: *mut atomic_u32,
    __n: u32,
    __value: *const FlagValue_i32,
) -> *mut atomic_u32 {
    __fill_n_atomic_u32_ptr_f387(__first, __convert_to_integral_u32(__n), __value)
}

#[inline]
pub unsafe fn fill_n_csub_match_ptr_usize_csub_match(
    __first: *mut csub_match,
    __n: usize,
    __value: *const csub_match,
) -> *mut csub_match {
    __fill_n_csub_match_ptr_f5f7(__first, __Cr___convert_to_integral_usize_33f73(__n), __value)
}

#[inline]
pub unsafe fn fill_n_u8_ptr_i32_i32(__first: *mut u8, __n: i32, __value: *const i32) -> *mut u8 {
    __fill_n_u8_ptr_i32_i32_0(__first, __convert_to_integral(__n), __value)
}

#[inline]
pub unsafe fn fill_n_u8_ptr_u32_i32(__first: *mut u8, __n: u32, __value: *const i32) -> *mut u8 {
    __fill_n_u8_ptr_u32_i32_0(__first, __convert_to_integral_u32(__n), __value)
}

#[inline]
pub unsafe fn fill_n_u8_ptr_usize_u8(__first: *mut u8, __n: usize, __value: *const u8) -> *mut u8 {
    __fill_n_u8_ptr_usize_u8_0(__first, __Cr___convert_to_integral_usize_33f73(__n), __value)
}

#[inline]
pub unsafe fn fill_n_u32_ptr_i32_i32(__first: *mut u32, __n: i32, __value: *const i32) -> *mut u32 {
    __fill_n_u32_ptr_i32_i32_0(__first, __convert_to_integral(__n), __value)
}

#[inline]
pub unsafe fn fill_n_u32_ptr_u32_i32(__first: *mut u32, __n: u32, __value: *const i32) -> *mut u32 {
    __fill_n_u32_ptr_u32_i32_0(__first, __convert_to_integral_u32(__n), __value)
}

#[inline]
pub unsafe fn fill_n_u32_ptr_usize_u32(__first: *mut u32, __n: usize, __value: *const u32) -> *mut u32 {
    __fill_n_u32_ptr_usize_u32_0(__first, __Cr___convert_to_integral_usize_33f73(__n), __value)
}

#[inline]
pub unsafe fn fill_n_usize_ptr_i32_i32(__first: *mut usize, __n: i32, __value: *const i32) -> *mut usize {
    __fill_n_usize_ptr_i32_i32_0(__first, __convert_to_integral(__n), __value)
}

#[inline]
pub unsafe fn fill_n_usize_ptr_i32_usize(__first: *mut usize, __n: i32, __value: *const usize) -> *mut usize {
    __fill_n_usize_ptr_i32_usize_0(__first, __convert_to_integral(__n), __value)
}

#[inline]
pub unsafe fn fill_n_usize_ptr_usize_usize(__first: *mut usize, __n: usize, __value: *const usize) -> *mut usize {
    __fill_n_usize_ptr_usize_usize_0(__first, __Cr___convert_to_integral_usize_33f73(__n), __value)
}

#[inline]
pub unsafe fn fill_n_241f(
    __first: *mut Vector_const_u8,
    __n: usize,
    __value: *const Vector_const_u8,
) -> *mut Vector_const_u8 {
    __fill_n_a708(__first, __Cr___convert_to_integral_usize_33f73(__n), __value)
}

#[inline]
pub unsafe fn fill_n_4a4b(
    __first: *mut LifetimePosition,
    __n: usize,
    __value: *const LifetimePosition,
) -> *mut LifetimePosition {
    __fill_n_f4f4(__first, __Cr___convert_to_integral_usize_33f73(__n), __value)
}

#[inline]
pub unsafe fn fill_n_Node_ptr_ptr_i32_Node_ptr(
    __first: *mut *mut Node,
    __n: i32,
    __value: *const *mut Node,
) -> *mut *mut Node {
    __fill_n_Node_ptr_ptr_i32_Node_ptr_0(__first, __convert_to_integral(__n), __value)
}

#[inline]
pub unsafe fn fill_n_OpIndex_ptr_usize_OpIndex(
    __first: *mut OpIndex,
    __n: usize,
    __value: *const OpIndex,
) -> *mut OpIndex {
    __fill_n_OpIndex_ptr_usize_OpIndex_0(__first, __Cr___convert_to_integral_usize_33f73(__n), __value)
}

#[inline]
pub unsafe fn fill_n_0733(
    __first: *mut *mut ValueNode,
    __n: usize,
    __value: *const *mut ValueNode,
) -> *mut *mut ValueNode {
    __fill_n_13f4(__first, __Cr___convert_to_integral_usize_33f73(__n), __value)
}

#[inline]
pub unsafe fn fill_n_ValueType_ptr_u32_ValueType(
    __first: *mut ValueType,
    __n: u32,
    __value: *const ValueType,
) -> *mut ValueType {
    __fill_n_ValueType_ptr_u32_ValueType_0(__first, __convert_to_integral_u32(__n), __value)
}
