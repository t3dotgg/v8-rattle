// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/small-vector.h

use crate::lib::__bit::bit_ceil::bit_ceil_usize;
use crate::lib::__iterator::distance::{
    distance___wrap_iter_const_u8_ptr, distance___wrap_iter_i32_ptr, distance___wrap_iter_u8_ptr,
    distance_const_i32_ptr, distance_const_u8_ptr,
};
use crate::lib::__memory::allocator::allocator_usize;
use crate::lib::__memory::uninitialized_algorithms::{
    uninitialized_fill_i32_ptr_i32, uninitialized_move_1cfd, uninitialized_move_const_i32_ptr_i32_ptr,
    uninitialized_move_e4cf, uninitialized_move_i32_ptr_i32_ptr, uninitialized_move_u8_ptr_u8_ptr,
};
use crate::src::base::logging::{FatalOOM, oom_type};
use crate::src::base::memcopy::MemCopy;
use crate::src::base::small_vector::{
    CallTargetVector, SmallVector_DirectHandleUnchecked_Map_4, SmallVector_OpIndex_32, SmallVector_OpIndex_4,
    SmallVector_RegisterRepresentation_2, SmallVector_i32_2, SmallVector_u32_16, SmallVector_u32_8,
    SmallVector_usize_16,
};
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::compiler::turboshaft::representations::RegisterRepresentation;
use crate::src::copies::lib::__algorithm::copy::{
    copy_const_i32_ptr_i32_ptr, copy_const_u8_ptr_u8_ptr, copy_i32_ptr_i32_ptr,
};
use crate::src::copies::lib::__algorithm::move_::move__i32_ptr_i32_ptr;
use crate::src::copies::lib::__algorithm::move_backward::{move_backward_i32_ptr_i32_ptr, move_backward_u8_ptr_u8_ptr};
use crate::src::copies::lib::__iterator::wrap_iter::{__wrap_iter_const_u8_ptr, __wrap_iter_i32_ptr, __wrap_iter_u8_ptr};
use crate::src::copies::lib::__memory::allocator::{
    allocator_DirectHandleUnchecked_String_, allocator_RegisterRepresentation, allocator_i32, allocator_u32,
    allocator_u8,
};
use crate::src::copies::lib::initializer_list::{
    initializer_list_RegisterRepresentation, initializer_list_const_u8, initializer_list_i32, initializer_list_u32,
    initializer_list_usize,
};
use crate::src::copies::lib::span::span_const_i32;
use crate::src::handles::handles::{DirectHandleUnchecked_Map, DirectHandleUnchecked_String_};
use crate::src::utils::boxed_float::Float32;
use crate::src::wasm::value_type::GenericKind;
use crate::src::wasm::wasm_module::CallTarget;
use crate::test_::unittests::base::small_vector_unittest::{ImplicitLifetimeNonTrivialConstructor, NonTrivial_i32};
use crate::test_::unittests::copies::lib::__algorithm::copy::{
    copy_1018, copy_27d7, copy___wrap_iter_const_u8_ptr_u8_ptr, copy___wrap_iter_i32_ptr_i32_ptr,
    copy___wrap_iter_u8_ptr_u8_ptr, copy_aa30,
};
use crate::test_::unittests::copies::lib::__algorithm::fill_n::{fill_n_e446, fill_n_i32_ptr_usize_i32};
use crate::test_::unittests::copies::lib::__algorithm::move_::move__49fa;
use crate::test_::unittests::copies::lib::__algorithm::move_backward::move_backward_63c3;
use crate::test_::unittests::copies::lib::__iterator::access::{
    begin_array_u8_0, begin_array_u8_1, begin_array_u8_19, begin_array_u8_2, begin_array_u8_5, begin_array_u8_6,
    begin_array_u8_7, begin_initializer_list_NonTrivial_i32, begin_initializer_list_i32, end_array_u8_0,
    end_array_u8_1, end_array_u8_19, end_array_u8_2, end_array_u8_5, end_array_u8_6, end_array_u8_7,
    end_initializer_list_NonTrivial_i32, end_initializer_list_i32,
};
use crate::test_::unittests::copies::lib::__iterator::distance::{
    distance___wrap_iter_NonTrivial_i32_ptr, distance_const_NonTrivial_i32_ptr,
};
use crate::test_::unittests::copies::lib::__iterator::reverse_iterator::{
    make_reverse_iterator_NonTrivial_i32_ptr, make_reverse_iterator_i32_ptr, reverse_iterator_NonTrivial_i32_ptr,
    reverse_iterator_i32_ptr,
};
use crate::test_::unittests::copies::lib::__iterator::wrap_iter::__wrap_iter_NonTrivial_i32_ptr;
use crate::test_::unittests::copies::lib::__memory::allocator::{
    __Cr_allocator_LeafNode_ptr_24e06, __Cr_allocator_LeafNode_ptr_30386, __Cr_allocator_LeafNode_ptr_44096,
    __Cr_allocator_LeafNode_ptr_d6e66, __Cr_allocator_LeafNode_ptr_e0ec2, __Cr_allocator_TreeNodeBase_ptr_0f807,
    __Cr_allocator_TreeNodeBase_ptr_220a8, __Cr_allocator_TreeNodeBase_ptr_7697b,
    __Cr_allocator_TreeNodeBase_ptr_832df, __Cr_allocator_TreeNodeBase_ptr_84652, allocator_7622,
    allocator_DirectHandleUnchecked_HeapNumber, allocator_Float32, allocator_GenericKind, allocator_NonTrivial_i32,
};
use crate::test_::unittests::copies::lib::__memory::destroy::{
    destroy_NonTrivial_i32_ptr, destroy_n_NonTrivial_i32_ptr_usize,
};
use crate::test_::unittests::copies::lib::__memory::uninitialized_algorithms::{
    uninitialized_copy_90f7, uninitialized_copy_c1fb, uninitialized_copy_d539, uninitialized_copy_i32_ptr_i32_ptr,
    uninitialized_default_construct_9030, uninitialized_default_construct_NonTrivial_i32_ptr, uninitialized_fill_2e3e,
    uninitialized_move_0e3d, uninitialized_move_3200, uninitialized_move_3812, uninitialized_move_63e8,
    uninitialized_move_Float32_ptr_Float32_ptr, uninitialized_move_GenericKind_ptr_GenericKind_ptr,
    uninitialized_move_LeafNode_ptr_ptr_0642, uninitialized_move_LeafNode_ptr_ptr_70a6,
    uninitialized_move_LeafNode_ptr_ptr_b716, uninitialized_move_LeafNode_ptr_ptr_b98c,
    uninitialized_move_LeafNode_ptr_ptr_cb5e, uninitialized_move_a745, uninitialized_move_a98b,
    uninitialized_move_c5cb, uninitialized_move_const_Float32_ptr_Float32_ptr,
    uninitialized_move_const_u32_ptr_u32_ptr, uninitialized_move_const_usize_ptr_usize_ptr, uninitialized_move_dde2,
    uninitialized_move_f2a0, uninitialized_move_f542,
};
use crate::test_::unittests::copies::lib::array::{
    array_u8_0, array_u8_1, array_u8_19, array_u8_2, array_u8_5, array_u8_6, array_u8_7,
};
use crate::test_::unittests::copies::lib::initializer_list::{initializer_list_Float32, initializer_list_NonTrivial_i32};
use crate::test_::unittests::copies::lib::span::span_const_NonTrivial_i32;
use crate::test_::unittests::copies::src::handles::handles::DirectHandleUnchecked_HeapNumber;
use crate::test_::unittests::copies::src::maglev::maglev_kna_map::{
    KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode, KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase,
    KnaMap_i32_MockNodeInfo_4_LeafNode, KnaMap_i32_MockNodeInfo_4_TreeNodeBase, KnaMap_i32_i32_4_LeafNode,
    KnaMap_i32_i32_4_TreeNodeBase, KnaMap_i32_i32_LeafNode, KnaMap_i32_i32_TreeNodeBase,
    KnaMap_u32_MockAvailableExpression_4_LeafNode, KnaMap_u32_MockAvailableExpression_4_TreeNodeBase,
};

// Minimal SmallVector implementation. Uses inline storage first, switches to
// dynamic storage when it overflows.
// The alignment is necessary for 32-bit MSVC: When passing SmallVector by
// value, it ends up being 4-byte aligned only (and so does `inline_storage`),
// unless we specify alignment here.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_i32_0 {
    pub begin_: *mut i32,
    pub end_: *mut i32,
    pub end_of_storage_: *mut i32,
    pub inline_storage_: [i8; 0],
}

impl rt::Destroy for SmallVector_i32_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_i32_0) { SmallVector_i32_0::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_i32_10 {
    pub begin_: *mut i32,
    pub end_: *mut i32,
    pub end_of_storage_: *mut i32,
    pub inline_storage_: [i8; 40],
}

impl rt::Destroy for SmallVector_i32_10 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_i32_10) { SmallVector_i32_10::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_u8_10 {
    pub begin_: *mut u8,
    pub end_: *mut u8,
    pub end_of_storage_: *mut u8,
    pub inline_storage_: [i8; 10],
}

impl rt::Destroy for SmallVector_u8_10 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_u8_10) { SmallVector_u8_10::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_u8_16 {
    pub begin_: *mut u8,
    pub end_: *mut u8,
    pub end_of_storage_: *mut u8,
    pub inline_storage_: [i8; 16],
}

impl rt::Destroy for SmallVector_u8_16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_u8_16) { SmallVector_u8_16::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_u8_220 {
    pub begin_: *mut u8,
    pub end_: *mut u8,
    pub end_of_storage_: *mut u8,
    pub inline_storage_: [i8; 220],
}

impl rt::Destroy for SmallVector_u8_220 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_u8_220) { SmallVector_u8_220::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_u8_232 {
    pub begin_: *mut u8,
    pub end_: *mut u8,
    pub end_of_storage_: *mut u8,
    pub inline_storage_: [i8; 232],
}

impl rt::Destroy for SmallVector_u8_232 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_u8_232) { SmallVector_u8_232::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_u8_255 {
    pub begin_: *mut u8,
    pub end_: *mut u8,
    pub end_of_storage_: *mut u8,
    pub inline_storage_: [i8; 255],
}

impl rt::Destroy for SmallVector_u8_255 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_u8_255) { SmallVector_u8_255::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_u8_402 {
    pub begin_: *mut u8,
    pub end_: *mut u8,
    pub end_of_storage_: *mut u8,
    pub inline_storage_: [i8; 402],
}

impl rt::Destroy for SmallVector_u8_402 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_u8_402) { SmallVector_u8_402::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_u8_652 {
    pub begin_: *mut u8,
    pub end_: *mut u8,
    pub end_of_storage_: *mut u8,
    pub inline_storage_: [i8; 652],
}

impl rt::Destroy for SmallVector_u8_652 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_u8_652) { SmallVector_u8_652::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_e194 {
    pub begin_: *mut ImplicitLifetimeNonTrivialConstructor,
    pub end_: *mut ImplicitLifetimeNonTrivialConstructor,
    pub end_of_storage_: *mut ImplicitLifetimeNonTrivialConstructor,
    pub inline_storage_: [i8; 0],
}

impl rt::Destroy for SmallVector_e194 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_e194) { SmallVector_e194::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_e044 {
    pub begin_: *mut ImplicitLifetimeNonTrivialConstructor,
    pub end_: *mut ImplicitLifetimeNonTrivialConstructor,
    pub end_of_storage_: *mut ImplicitLifetimeNonTrivialConstructor,
    pub inline_storage_: [i8; 16],
}

impl rt::Destroy for SmallVector_e044 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_e044) { SmallVector_e044::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_NonTrivial_i32_0 {
    pub begin_: *mut NonTrivial_i32,
    pub end_: *mut NonTrivial_i32,
    pub end_of_storage_: *mut NonTrivial_i32,
    pub inline_storage_: [i8; 0],
}

impl rt::Destroy for SmallVector_NonTrivial_i32_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_NonTrivial_i32_0) { SmallVector_NonTrivial_i32_0::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_NonTrivial_i32_10 {
    pub begin_: *mut NonTrivial_i32,
    pub end_: *mut NonTrivial_i32,
    pub end_of_storage_: *mut NonTrivial_i32,
    pub inline_storage_: [i8; 80],
}

impl rt::Destroy for SmallVector_NonTrivial_i32_10 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_NonTrivial_i32_10) { SmallVector_NonTrivial_i32_10::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_cae6 {
    pub begin_: *mut DirectHandleUnchecked_HeapNumber,
    pub end_: *mut DirectHandleUnchecked_HeapNumber,
    pub end_of_storage_: *mut DirectHandleUnchecked_HeapNumber,
    pub inline_storage_: [i8; 80],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_DirectHandleUnchecked_String__10 {
    pub begin_: *mut DirectHandleUnchecked_String_,
    pub end_: *mut DirectHandleUnchecked_String_,
    pub end_of_storage_: *mut DirectHandleUnchecked_String_,
    pub inline_storage_: [i8; 80],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_Float32_5 {
    pub begin_: *mut Float32,
    pub end_: *mut Float32,
    pub end_of_storage_: *mut Float32,
    pub inline_storage_: [i8; 20],
}

impl rt::Destroy for SmallVector_Float32_5 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_Float32_5) { SmallVector_Float32_5::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_Float32_9 {
    pub begin_: *mut Float32,
    pub end_: *mut Float32,
    pub end_of_storage_: *mut Float32,
    pub inline_storage_: [i8; 36],
}

impl rt::Destroy for SmallVector_Float32_9 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_Float32_9) { SmallVector_Float32_9::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_RegisterRepresentation_1 {
    pub begin_: *mut RegisterRepresentation,
    pub end_: *mut RegisterRepresentation,
    pub end_of_storage_: *mut RegisterRepresentation,
    pub inline_storage_: [i8; 1],
}

impl rt::Destroy for SmallVector_RegisterRepresentation_1 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_RegisterRepresentation_1) {
        SmallVector_RegisterRepresentation_1::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_RegisterRepresentation_3 {
    pub begin_: *mut RegisterRepresentation,
    pub end_: *mut RegisterRepresentation,
    pub end_of_storage_: *mut RegisterRepresentation,
    pub inline_storage_: [i8; 3],
}

impl rt::Destroy for SmallVector_RegisterRepresentation_3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_RegisterRepresentation_3) {
        SmallVector_RegisterRepresentation_3::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_RegisterRepresentation_9 {
    pub begin_: *mut RegisterRepresentation,
    pub end_: *mut RegisterRepresentation,
    pub end_of_storage_: *mut RegisterRepresentation,
    pub inline_storage_: [i8; 9],
}

impl rt::Destroy for SmallVector_RegisterRepresentation_9 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_RegisterRepresentation_9) {
        SmallVector_RegisterRepresentation_9::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_SmallVector_LeafNode_ptr_64_b6966 {
    pub begin_: *mut *mut KnaMap_i32_i32_4_LeafNode,
    pub end_: *mut *mut KnaMap_i32_i32_4_LeafNode,
    pub end_of_storage_: *mut *mut KnaMap_i32_i32_4_LeafNode,
    pub inline_storage_: [i8; 512],
}

impl rt::Destroy for base_SmallVector_LeafNode_ptr_64_b6966 {
    #[inline(always)]
    unsafe fn destroy(this: *mut base_SmallVector_LeafNode_ptr_64_b6966) {
        base_SmallVector_LeafNode_ptr_64_b6966::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_SmallVector_TreeNodeBase_ptr_64_d8f32 {
    pub begin_: *mut *mut KnaMap_i32_i32_4_TreeNodeBase,
    pub end_: *mut *mut KnaMap_i32_i32_4_TreeNodeBase,
    pub end_of_storage_: *mut *mut KnaMap_i32_i32_4_TreeNodeBase,
    pub inline_storage_: [i8; 512],
}

impl rt::Destroy for base_SmallVector_TreeNodeBase_ptr_64_d8f32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut base_SmallVector_TreeNodeBase_ptr_64_d8f32) {
        base_SmallVector_TreeNodeBase_ptr_64_d8f32::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_SmallVector_LeafNode_ptr_64_24642 {
    pub begin_: *mut *mut KnaMap_i32_i32_LeafNode,
    pub end_: *mut *mut KnaMap_i32_i32_LeafNode,
    pub end_of_storage_: *mut *mut KnaMap_i32_i32_LeafNode,
    pub inline_storage_: [i8; 512],
}

impl rt::Destroy for base_SmallVector_LeafNode_ptr_64_24642 {
    #[inline(always)]
    unsafe fn destroy(this: *mut base_SmallVector_LeafNode_ptr_64_24642) {
        base_SmallVector_LeafNode_ptr_64_24642::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_SmallVector_TreeNodeBase_ptr_64_eb64c {
    pub begin_: *mut *mut KnaMap_i32_i32_TreeNodeBase,
    pub end_: *mut *mut KnaMap_i32_i32_TreeNodeBase,
    pub end_of_storage_: *mut *mut KnaMap_i32_i32_TreeNodeBase,
    pub inline_storage_: [i8; 512],
}

impl rt::Destroy for base_SmallVector_TreeNodeBase_ptr_64_eb64c {
    #[inline(always)]
    unsafe fn destroy(this: *mut base_SmallVector_TreeNodeBase_ptr_64_eb64c) {
        base_SmallVector_TreeNodeBase_ptr_64_eb64c::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_SmallVector_LeafNode_ptr_64_3618c {
    pub begin_: *mut *mut KnaMap_i32_MockNodeInfo_4_LeafNode,
    pub end_: *mut *mut KnaMap_i32_MockNodeInfo_4_LeafNode,
    pub end_of_storage_: *mut *mut KnaMap_i32_MockNodeInfo_4_LeafNode,
    pub inline_storage_: [i8; 512],
}

impl rt::Destroy for base_SmallVector_LeafNode_ptr_64_3618c {
    #[inline(always)]
    unsafe fn destroy(this: *mut base_SmallVector_LeafNode_ptr_64_3618c) {
        base_SmallVector_LeafNode_ptr_64_3618c::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_SmallVector_TreeNodeBase_ptr_64_05fec {
    pub begin_: *mut *mut KnaMap_i32_MockNodeInfo_4_TreeNodeBase,
    pub end_: *mut *mut KnaMap_i32_MockNodeInfo_4_TreeNodeBase,
    pub end_of_storage_: *mut *mut KnaMap_i32_MockNodeInfo_4_TreeNodeBase,
    pub inline_storage_: [i8; 512],
}

impl rt::Destroy for base_SmallVector_TreeNodeBase_ptr_64_05fec {
    #[inline(always)]
    unsafe fn destroy(this: *mut base_SmallVector_TreeNodeBase_ptr_64_05fec) {
        base_SmallVector_TreeNodeBase_ptr_64_05fec::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_SmallVector_LeafNode_ptr_64_b2964 {
    pub begin_: *mut *mut KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode,
    pub end_: *mut *mut KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode,
    pub end_of_storage_: *mut *mut KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode,
    pub inline_storage_: [i8; 512],
}

impl rt::Destroy for base_SmallVector_LeafNode_ptr_64_b2964 {
    #[inline(always)]
    unsafe fn destroy(this: *mut base_SmallVector_LeafNode_ptr_64_b2964) {
        base_SmallVector_LeafNode_ptr_64_b2964::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_SmallVector_TreeNodeBase_ptr_64_2ee1f {
    pub begin_: *mut *mut KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase,
    pub end_: *mut *mut KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase,
    pub end_of_storage_: *mut *mut KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase,
    pub inline_storage_: [i8; 512],
}

impl rt::Destroy for base_SmallVector_TreeNodeBase_ptr_64_2ee1f {
    #[inline(always)]
    unsafe fn destroy(this: *mut base_SmallVector_TreeNodeBase_ptr_64_2ee1f) {
        base_SmallVector_TreeNodeBase_ptr_64_2ee1f::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_SmallVector_LeafNode_ptr_64_e3e59 {
    pub begin_: *mut *mut KnaMap_u32_MockAvailableExpression_4_LeafNode,
    pub end_: *mut *mut KnaMap_u32_MockAvailableExpression_4_LeafNode,
    pub end_of_storage_: *mut *mut KnaMap_u32_MockAvailableExpression_4_LeafNode,
    pub inline_storage_: [i8; 512],
}

impl rt::Destroy for base_SmallVector_LeafNode_ptr_64_e3e59 {
    #[inline(always)]
    unsafe fn destroy(this: *mut base_SmallVector_LeafNode_ptr_64_e3e59) {
        base_SmallVector_LeafNode_ptr_64_e3e59::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct base_SmallVector_TreeNodeBase_ptr_64_f4281 {
    pub begin_: *mut *mut KnaMap_u32_MockAvailableExpression_4_TreeNodeBase,
    pub end_: *mut *mut KnaMap_u32_MockAvailableExpression_4_TreeNodeBase,
    pub end_of_storage_: *mut *mut KnaMap_u32_MockAvailableExpression_4_TreeNodeBase,
    pub inline_storage_: [i8; 512],
}

impl rt::Destroy for base_SmallVector_TreeNodeBase_ptr_64_f4281 {
    #[inline(always)]
    unsafe fn destroy(this: *mut base_SmallVector_TreeNodeBase_ptr_64_f4281) {
        base_SmallVector_TreeNodeBase_ptr_64_f4281::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallVector_GenericKind_8 {
    pub begin_: *mut GenericKind,
    pub end_: *mut GenericKind,
    pub end_of_storage_: *mut GenericKind,
    pub inline_storage_: [i8; 32],
}

impl rt::Destroy for SmallVector_GenericKind_8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallVector_GenericKind_8) { SmallVector_GenericKind_8::dtor(this) }
}

impl SmallVector_i32_0 {
    pub const kInlineSize: usize = 0;
}

impl SmallVector_i32_10 {
    pub const kInlineSize: usize = 10;
}

impl SmallVector_u8_10 {
    pub const kInlineSize: usize = 10;
}

impl SmallVector_u8_16 {
    pub const kInlineSize: usize = 16;
}

impl SmallVector_u8_220 {
    pub const kInlineSize: usize = 220;
}

impl SmallVector_u8_232 {
    pub const kInlineSize: usize = 232;
}

impl SmallVector_u8_255 {
    pub const kInlineSize: usize = 255;
}

impl SmallVector_u8_402 {
    pub const kInlineSize: usize = 402;
}

impl SmallVector_u8_652 {
    pub const kInlineSize: usize = 652;
}

impl SmallVector_e194 {
    pub const kInlineSize: usize = 0;
}

impl SmallVector_e044 {
    pub const kInlineSize: usize = 4;
}

impl SmallVector_NonTrivial_i32_0 {
    pub const kInlineSize: usize = 0;
}

impl SmallVector_NonTrivial_i32_10 {
    pub const kInlineSize: usize = 10;
}

impl SmallVector_cae6 {
    pub const kInlineSize: usize = 10;
}

impl SmallVector_DirectHandleUnchecked_String__10 {
    pub const kInlineSize: usize = 10;
}

impl SmallVector_Float32_5 {
    pub const kInlineSize: usize = 5;
}

impl SmallVector_Float32_9 {
    pub const kInlineSize: usize = 9;
}

impl SmallVector_RegisterRepresentation_1 {
    pub const kInlineSize: usize = 1;
}

impl SmallVector_RegisterRepresentation_3 {
    pub const kInlineSize: usize = 3;
}

impl SmallVector_RegisterRepresentation_9 {
    pub const kInlineSize: usize = 9;
}

impl base_SmallVector_LeafNode_ptr_64_b6966 {
    pub const kInlineSize: usize = 64;
}

impl base_SmallVector_TreeNodeBase_ptr_64_d8f32 {
    pub const kInlineSize: usize = 64;
}

impl base_SmallVector_LeafNode_ptr_64_24642 {
    pub const kInlineSize: usize = 64;
}

impl base_SmallVector_TreeNodeBase_ptr_64_eb64c {
    pub const kInlineSize: usize = 64;
}

impl base_SmallVector_LeafNode_ptr_64_3618c {
    pub const kInlineSize: usize = 64;
}

impl base_SmallVector_TreeNodeBase_ptr_64_05fec {
    pub const kInlineSize: usize = 64;
}

impl base_SmallVector_LeafNode_ptr_64_b2964 {
    pub const kInlineSize: usize = 64;
}

impl base_SmallVector_TreeNodeBase_ptr_64_2ee1f {
    pub const kInlineSize: usize = 64;
}

impl base_SmallVector_LeafNode_ptr_64_e3e59 {
    pub const kInlineSize: usize = 64;
}

impl base_SmallVector_TreeNodeBase_ptr_64_f4281 {
    pub const kInlineSize: usize = 64;
}

impl SmallVector_GenericKind_8 {
    pub const kInlineSize: usize = 8;
}

impl SmallVector_i32_0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_i32_10 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_u8_10 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_u8_16 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_u8_220 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_u8_232 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_u8_255 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_u8_402 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_u8_652 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_NonTrivial_i32_0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_NonTrivial_i32_10 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_cae6 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_DirectHandleUnchecked_String__10 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_RegisterRepresentation_9 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl base_SmallVector_LeafNode_ptr_64_b6966 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_d8f32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl base_SmallVector_LeafNode_ptr_64_24642 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_eb64c {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl base_SmallVector_LeafNode_ptr_64_3618c {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_05fec {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl base_SmallVector_LeafNode_ptr_64_b2964 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_2ee1f {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl base_SmallVector_LeafNode_ptr_64_e3e59 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_f4281 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_GenericKind_8 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_i32_10 {
    // Constructs a SmallVector with `size` elements. These elements will be
    // default-initialized(!), differently to e.g. `std::vector`. If
    // value-initialization is desired, use the constructor overload with an
    // explicit `initial_value` instead.
    #[inline(always)]
    pub unsafe fn ctor_usize_allocator_i32_ref(this: *mut Self, size: usize, allocator: allocator_i32) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
        Self::resize(this, size);
    }
}

impl SmallVector_e194 {
    #[inline(always)]
    pub unsafe fn ctor(this: *mut Self, size: usize, allocator: allocator_7622) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
        Self::resize(this, size);
    }
}

impl SmallVector_e044 {
    #[inline(always)]
    pub unsafe fn ctor(this: *mut Self, size: usize, allocator: allocator_7622) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
        Self::resize(this, size);
    }
}

impl SmallVector_NonTrivial_i32_10 {
    #[inline(always)]
    pub unsafe fn ctor_usize_allocator_NonTrivial_i32_ref(
        this: *mut Self,
        size: usize,
        allocator: allocator_NonTrivial_i32,
    ) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
        Self::resize(this, size);
    }
}

impl SmallVector_i32_10 {
    #[inline(always)]
    pub unsafe fn ctor_usize_i32_ref_allocator_i32_ref(
        this: *mut Self,
        size: usize,
        initial_value: *const i32,
        allocator: allocator_i32,
    ) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
        Self::resize_i32_ref(this, size, initial_value);
    }
}

impl SmallVector_NonTrivial_i32_10 {
    #[inline(always)]
    pub unsafe fn ctor_usize_NonTrivial_i32_ref_allocator_NonTrivial_i(
        this: *mut Self,
        size: usize,
        initial_value: *const NonTrivial_i32,
        allocator: allocator_NonTrivial_i32,
    ) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
        Self::resize_NonTrivial_i32_ref(this, size, initial_value);
    }
}

impl SmallVector_i32_10 {
    #[inline]
    pub unsafe fn base_ctor_SmallVector_i32_10_ref_42af0(this: *mut Self, other: *const Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
        Self::base_op_assign_SmallVector_i32_10_ref_53145(this, other);
    }
}

impl SmallVector_NonTrivial_i32_10 {
    #[inline]
    pub unsafe fn base_ctor_SmallVector_NonTrivial_i32_10_ref_605e7(this: *mut Self, other: *const Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
        Self::base_op_assign_SmallVector_NonTrivial_i32_10_ref_ed2f1(this, other);
    }
}

impl SmallVector_i32_10 {
    #[inline]
    pub unsafe fn base_ctor_SmallVector_i32_10_ref_d407f(this: *mut Self, other: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
        Self::base_op_assign_SmallVector_i32_10_ref_72a4b(this, other);
    }
}

impl SmallVector_NonTrivial_i32_10 {
    #[inline]
    pub unsafe fn base_ctor_SmallVector_NonTrivial_i32_10_ref_7c50c(this: *mut Self, other: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
        Self::base_op_assign_SmallVector_NonTrivial_i32_10_ref_e9999(this, other);
    }
}

impl SmallVector_i32_0 {
    #[inline(always)]
    pub unsafe fn ctor_initializer_list_i32(this: *mut Self, init: initializer_list_i32, allocator: allocator_i32) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
        if init.size() > Self::capacity(this) {
            Self::Grow_usize(this, init.size());
        }
        uninitialized_move_const_i32_ptr_i32_ptr(init.begin(), init.end(), (*this).begin_);
        (*this).end_ = (*this).begin_.add(init.size());
    }
}

impl SmallVector_i32_10 {
    #[inline(always)]
    pub unsafe fn ctor_initializer_list_i32(this: *mut Self, init: initializer_list_i32, allocator: allocator_i32) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
        if init.size() > Self::capacity(this) {
            Self::Grow_usize(this, init.size());
        }
        uninitialized_move_const_i32_ptr_i32_ptr(init.begin(), init.end(), (*this).begin_);
        (*this).end_ = (*this).begin_.add(init.size());
    }
}

impl SmallVector_u32_16 {
    #[inline(always)]
    pub unsafe fn ctor_initializer_list_u32(this: *mut Self, init: initializer_list_u32, allocator: allocator_u32) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
        if init.size() > Self::capacity(this) {
            Self::Grow_usize(this, init.size());
        }
        uninitialized_move_const_u32_ptr_u32_ptr(init.begin(), init.end(), (*this).begin_);
        (*this).end_ = (*this).begin_.add(init.size());
    }
}

impl SmallVector_usize_16 {
    #[inline(always)]
    pub unsafe fn ctor_initializer_list_usize(
        this: *mut Self,
        init: initializer_list_usize,
        allocator: allocator_usize,
    ) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
        if init.size() > Self::capacity(this) {
            Self::Grow_usize(this, init.size());
        }
        uninitialized_move_const_usize_ptr_usize_ptr(init.begin(), init.end(), (*this).begin_);
        (*this).end_ = (*this).begin_.add(init.size());
    }
}

impl SmallVector_NonTrivial_i32_10 {
    #[inline(always)]
    pub unsafe fn ctor_initializer_list_NonTrivial_i32(
        this: *mut Self,
        init: initializer_list_NonTrivial_i32,
        allocator: allocator_NonTrivial_i32,
    ) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
        if init.size() > Self::capacity(this) {
            Self::Grow_usize(this, init.size());
        }
        uninitialized_move_0e3d(init.begin(), init.end(), (*this).begin_);
        (*this).end_ = (*this).begin_.add(init.size());
    }
}

impl SmallVector_Float32_5 {
    #[inline(always)]
    pub unsafe fn ctor(this: *mut Self, init: initializer_list_Float32, allocator: allocator_Float32) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
        if init.size() > Self::capacity(this) {
            Self::Grow_usize(this, init.size());
        }
        uninitialized_move_const_Float32_ptr_Float32_ptr(init.begin(), init.end(), (*this).begin_);
        (*this).end_ = (*this).begin_.add(init.size());
    }
}

impl SmallVector_Float32_9 {
    #[inline(always)]
    pub unsafe fn ctor(this: *mut Self, init: initializer_list_Float32, allocator: allocator_Float32) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
        if init.size() > Self::capacity(this) {
            Self::Grow_usize(this, init.size());
        }
        uninitialized_move_const_Float32_ptr_Float32_ptr(init.begin(), init.end(), (*this).begin_);
        (*this).end_ = (*this).begin_.add(init.size());
    }
}

impl SmallVector_RegisterRepresentation_1 {
    #[inline(always)]
    pub unsafe fn ctor(
        this: *mut Self,
        init: initializer_list_RegisterRepresentation,
        allocator: allocator_RegisterRepresentation,
    ) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
        if init.size() > Self::capacity(this) {
            Self::Grow(this, init.size());
        }
        uninitialized_move_3200(init.begin(), init.end(), (*this).begin_);
        (*this).end_ = (*this).begin_.add(init.size());
    }
}

impl SmallVector_RegisterRepresentation_2 {
    #[inline(always)]
    pub unsafe fn ctor_initializer_list_RegisterRepresentation(
        this: *mut Self,
        init: initializer_list_RegisterRepresentation,
        allocator: allocator_RegisterRepresentation,
    ) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
        if init.size() > Self::capacity(this) {
            Self::Grow_usize(this, init.size());
        }
        uninitialized_move_3200(init.begin(), init.end(), (*this).begin_);
        (*this).end_ = (*this).begin_.add(init.size());
    }
}

impl SmallVector_RegisterRepresentation_3 {
    #[inline(always)]
    pub unsafe fn ctor(
        this: *mut Self,
        init: initializer_list_RegisterRepresentation,
        allocator: allocator_RegisterRepresentation,
    ) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
        if init.size() > Self::capacity(this) {
            Self::Grow(this, init.size());
        }
        uninitialized_move_3200(init.begin(), init.end(), (*this).begin_);
        (*this).end_ = (*this).begin_.add(init.size());
    }
}

impl SmallVector_i32_10 {
    #[inline(always)]
    pub unsafe fn ctor_span_const_i32(this: *mut Self, init: span_const_i32, allocator: allocator_i32) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
        if init.size() > Self::capacity(this) {
            Self::Grow_usize(this, init.size());
        }
        uninitialized_copy_90f7(init.begin(), init.end(), (*this).begin_);
        (*this).end_ = (*this).begin_.add(init.size());
    }
}

impl SmallVector_NonTrivial_i32_0 {
    #[inline(always)]
    pub unsafe fn ctor_span_const_NonTrivial_i32(
        this: *mut Self,
        init: span_const_NonTrivial_i32,
        allocator: allocator_NonTrivial_i32,
    ) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
        if init.size() > Self::capacity(this) {
            Self::Grow_usize(this, init.size());
        }
        uninitialized_copy_d539(init.begin(), init.end(), (*this).begin_);
        (*this).end_ = (*this).begin_.add(init.size());
    }
}

impl SmallVector_NonTrivial_i32_10 {
    #[inline(always)]
    pub unsafe fn ctor_span_const_NonTrivial_i32(
        this: *mut Self,
        init: span_const_NonTrivial_i32,
        allocator: allocator_NonTrivial_i32,
    ) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
        if init.size() > Self::capacity(this) {
            Self::Grow_usize(this, init.size());
        }
        uninitialized_copy_d539(init.begin(), init.end(), (*this).begin_);
        (*this).end_ = (*this).begin_.add(init.size());
    }
}

impl SmallVector_i32_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_i32_10 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_u8_10 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_u8_16 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_u8_220 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_u8_232 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_u8_255 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_u8_402 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_u8_652 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_e194 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_e044 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_NonTrivial_i32_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_NonTrivial_i32_10 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_cae6 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_DirectHandleUnchecked_String__10 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_Float32_5 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_Float32_9 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_RegisterRepresentation_1 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_RegisterRepresentation_3 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_RegisterRepresentation_9 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl base_SmallVector_LeafNode_ptr_64_b6966 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl base_SmallVector_TreeNodeBase_ptr_64_d8f32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl base_SmallVector_LeafNode_ptr_64_24642 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl base_SmallVector_TreeNodeBase_ptr_64_eb64c {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl base_SmallVector_LeafNode_ptr_64_3618c {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl base_SmallVector_TreeNodeBase_ptr_64_05fec {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl base_SmallVector_LeafNode_ptr_64_b2964 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl base_SmallVector_TreeNodeBase_ptr_64_2ee1f {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl base_SmallVector_LeafNode_ptr_64_e3e59 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl base_SmallVector_TreeNodeBase_ptr_64_f4281 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_GenericKind_8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::FreeStorage(this); }
}

impl SmallVector_i32_0 {
    #[inline]
    pub unsafe fn base_op_assign_SmallVector_i32_0_ref_b9d30(this: *mut Self, other: *const Self) -> *mut Self {
        if this as *const Self == other {
            return this;
        }
        let other_size = Self::size(other);
        if Self::capacity(this) < other_size {
            // Create large-enough heap-allocated storage.
            Self::FreeStorage(this);
            (*this).begin_ = Self::AllocateDynamicStorage(this, other_size);
            (*this).end_of_storage_ = (*this).begin_.add(other_size);
            uninitialized_copy_i32_ptr_i32_ptr((*other).begin_, (*other).end_, (*this).begin_);
        } else {
            copy_i32_ptr_i32_ptr((*other).begin_, (*other).end_, (*this).begin_);
        }
        (*this).end_ = (*this).begin_.add(other_size);
        this
    }
}

impl SmallVector_i32_10 {
    #[inline]
    pub unsafe fn base_op_assign_SmallVector_i32_10_ref_53145(this: *mut Self, other: *const Self) -> *mut Self {
        if this as *const Self == other {
            return this;
        }
        let other_size = Self::size(other);
        if Self::capacity(this) < other_size {
            // Create large-enough heap-allocated storage.
            Self::FreeStorage(this);
            (*this).begin_ = Self::AllocateDynamicStorage(this, other_size);
            (*this).end_of_storage_ = (*this).begin_.add(other_size);
            uninitialized_copy_i32_ptr_i32_ptr((*other).begin_, (*other).end_, (*this).begin_);
        } else {
            copy_i32_ptr_i32_ptr((*other).begin_, (*other).end_, (*this).begin_);
        }
        (*this).end_ = (*this).begin_.add(other_size);
        this
    }
}

impl SmallVector_NonTrivial_i32_0 {
    #[inline]
    pub unsafe fn base_op_assign_SmallVector_NonTrivial_i32_0_ref_97d97(
        this: *mut Self,
        other: *const Self,
    ) -> *mut Self {
        if this as *const Self == other {
            return this;
        }
        let other_size = Self::size(other);
        if Self::capacity(this) < other_size {
            // Create large-enough heap-allocated storage.
            Self::FreeStorage(this);
            (*this).begin_ = Self::AllocateDynamicStorage(this, other_size);
            (*this).end_of_storage_ = (*this).begin_.add(other_size);
            uninitialized_copy_c1fb((*other).begin_, (*other).end_, (*this).begin_);
        } else {
            let to_copy: isize = (other_size as isize).min(rt::ptr_diff((*this).end_, (*this).begin_));
            copy_1018((*other).begin_, (*other).begin_.offset(to_copy), (*this).begin_);
            if (*other).begin_.offset(to_copy) < (*other).end_ {
                uninitialized_copy_c1fb((*other).begin_.offset(to_copy), (*other).end_, (*this).begin_.offset(to_copy));
            } else {
                destroy_n_NonTrivial_i32_ptr_usize(
                    (*this).begin_.offset(to_copy),
                    Self::size(this).wrapping_sub(to_copy as usize),
                );
            }
        }
        (*this).end_ = (*this).begin_.add(other_size);
        this
    }
}

impl SmallVector_NonTrivial_i32_10 {
    #[inline]
    pub unsafe fn base_op_assign_SmallVector_NonTrivial_i32_10_ref_ed2f1(
        this: *mut Self,
        other: *const Self,
    ) -> *mut Self {
        if this as *const Self == other {
            return this;
        }
        let other_size = Self::size(other);
        if Self::capacity(this) < other_size {
            // Create large-enough heap-allocated storage.
            Self::FreeStorage(this);
            (*this).begin_ = Self::AllocateDynamicStorage(this, other_size);
            (*this).end_of_storage_ = (*this).begin_.add(other_size);
            uninitialized_copy_c1fb((*other).begin_, (*other).end_, (*this).begin_);
        } else {
            let to_copy: isize = (other_size as isize).min(rt::ptr_diff((*this).end_, (*this).begin_));
            copy_1018((*other).begin_, (*other).begin_.offset(to_copy), (*this).begin_);
            if (*other).begin_.offset(to_copy) < (*other).end_ {
                uninitialized_copy_c1fb((*other).begin_.offset(to_copy), (*other).end_, (*this).begin_.offset(to_copy));
            } else {
                destroy_n_NonTrivial_i32_ptr_usize(
                    (*this).begin_.offset(to_copy),
                    Self::size(this).wrapping_sub(to_copy as usize),
                );
            }
        }
        (*this).end_ = (*this).begin_.add(other_size);
        this
    }
}

impl SmallVector_i32_0 {
    #[inline]
    pub unsafe fn base_op_assign_SmallVector_i32_0_ref_5e60a(this: *mut Self, other: *mut Self) -> *mut Self {
        if this == other {
            return this;
        }
        if Self::is_big(other) {
            Self::FreeStorage(this);
            (*this).begin_ = (*other).begin_;
            (*this).end_ = (*other).end_;
            (*this).end_of_storage_ = (*other).end_of_storage_;
        } else {
            let other_size = Self::size(other);
            // Ranges cannot overlap and we can just emit a trivial memcpy. There is
            // always room for as much as fits inline, and a few words are copied
            // faster than counted.
            rt::memcpy_inline(
                (*this).begin_ as *mut rt::c_void,
                (*other).begin_ as *const rt::c_void,
                size_of::<[i8; 0]>(),
            );
            (*this).end_ = (*this).begin_.add(other_size);
        }
        Self::reset_to_inline_storage(other);
        this
    }
}

impl SmallVector_i32_10 {
    #[inline]
    pub unsafe fn base_op_assign_SmallVector_i32_10_ref_72a4b(this: *mut Self, other: *mut Self) -> *mut Self {
        if this == other {
            return this;
        }
        if Self::is_big(other) {
            Self::FreeStorage(this);
            (*this).begin_ = (*other).begin_;
            (*this).end_ = (*other).end_;
            (*this).end_of_storage_ = (*other).end_of_storage_;
        } else {
            let other_size = Self::size(other);
            // Ranges cannot overlap and we can just emit a trivial memcpy. There is
            // always room for as much as fits inline, and a few words are copied
            // faster than counted.
            MemCopy(
                (*this).begin_ as *mut rt::c_void,
                (*other).begin_ as *const rt::c_void,
                other_size.wrapping_mul(size_of::<i32>()),
            );
            (*this).end_ = (*this).begin_.add(other_size);
        }
        Self::reset_to_inline_storage(other);
        this
    }
}

impl SmallVector_NonTrivial_i32_0 {
    #[inline]
    pub unsafe fn base_op_assign_SmallVector_NonTrivial_i32_0_ref_e1283(
        this: *mut Self,
        other: *mut Self,
    ) -> *mut Self {
        if this == other {
            return this;
        }
        if Self::is_big(other) {
            Self::FreeStorage(this);
            (*this).begin_ = (*other).begin_;
            (*this).end_ = (*other).end_;
            (*this).end_of_storage_ = (*other).end_of_storage_;
        } else {
            let other_size = Self::size(other);
            let to_move: isize = (other_size as isize).min(rt::ptr_diff((*this).end_, (*this).begin_));
            move__49fa((*other).begin_, (*other).begin_.offset(to_move), (*this).begin_);
            if (*other).begin_.offset(to_move) < (*other).end_ {
                uninitialized_move_f2a0((*other).begin_.offset(to_move), (*other).end_, (*this).begin_.offset(to_move));
            } else {
                destroy_n_NonTrivial_i32_ptr_usize(
                    (*this).begin_.offset(to_move),
                    Self::size(this).wrapping_sub(to_move as usize),
                );
            }
            (*this).end_ = (*this).begin_.add(other_size);
        }
        Self::reset_to_inline_storage(other);
        this
    }
}

impl SmallVector_NonTrivial_i32_10 {
    #[inline]
    pub unsafe fn base_op_assign_SmallVector_NonTrivial_i32_10_ref_e9999(
        this: *mut Self,
        other: *mut Self,
    ) -> *mut Self {
        if this == other {
            return this;
        }
        if Self::is_big(other) {
            Self::FreeStorage(this);
            (*this).begin_ = (*other).begin_;
            (*this).end_ = (*other).end_;
            (*this).end_of_storage_ = (*other).end_of_storage_;
        } else {
            let other_size = Self::size(other);
            let to_move: isize = (other_size as isize).min(rt::ptr_diff((*this).end_, (*this).begin_));
            move__49fa((*other).begin_, (*other).begin_.offset(to_move), (*this).begin_);
            if (*other).begin_.offset(to_move) < (*other).end_ {
                uninitialized_move_f2a0((*other).begin_.offset(to_move), (*other).end_, (*this).begin_.offset(to_move));
            } else {
                destroy_n_NonTrivial_i32_ptr_usize(
                    (*this).begin_.offset(to_move),
                    Self::size(this).wrapping_sub(to_move as usize),
                );
            }
            (*this).end_ = (*this).begin_.add(other_size);
        }
        Self::reset_to_inline_storage(other);
        this
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_d8f32 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *mut Self) -> *mut Self {
        if this == other {
            return this;
        }
        if Self::is_big(other) {
            Self::FreeStorage(this);
            (*this).begin_ = (*other).begin_;
            (*this).end_ = (*other).end_;
            (*this).end_of_storage_ = (*other).end_of_storage_;
        } else {
            let other_size = Self::size(other);
            // Ranges cannot overlap and we can just emit a trivial memcpy. There is
            // always room for as much as fits inline, and a few words are copied
            // faster than counted.
            MemCopy(
                (*this).begin_ as *mut rt::c_void,
                (*other).begin_ as *const rt::c_void,
                other_size.wrapping_mul(size_of::<*mut KnaMap_i32_i32_4_TreeNodeBase>()),
            );
            (*this).end_ = (*this).begin_.add(other_size);
        }
        Self::reset_to_inline_storage(other);
        this
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_eb64c {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *mut Self) -> *mut Self {
        if this == other {
            return this;
        }
        if Self::is_big(other) {
            Self::FreeStorage(this);
            (*this).begin_ = (*other).begin_;
            (*this).end_ = (*other).end_;
            (*this).end_of_storage_ = (*other).end_of_storage_;
        } else {
            let other_size = Self::size(other);
            // Ranges cannot overlap and we can just emit a trivial memcpy. There is
            // always room for as much as fits inline, and a few words are copied
            // faster than counted.
            MemCopy(
                (*this).begin_ as *mut rt::c_void,
                (*other).begin_ as *const rt::c_void,
                other_size.wrapping_mul(size_of::<*mut KnaMap_i32_i32_TreeNodeBase>()),
            );
            (*this).end_ = (*this).begin_.add(other_size);
        }
        Self::reset_to_inline_storage(other);
        this
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_05fec {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *mut Self) -> *mut Self {
        if this == other {
            return this;
        }
        if Self::is_big(other) {
            Self::FreeStorage(this);
            (*this).begin_ = (*other).begin_;
            (*this).end_ = (*other).end_;
            (*this).end_of_storage_ = (*other).end_of_storage_;
        } else {
            let other_size = Self::size(other);
            // Ranges cannot overlap and we can just emit a trivial memcpy. There is
            // always room for as much as fits inline, and a few words are copied
            // faster than counted.
            MemCopy(
                (*this).begin_ as *mut rt::c_void,
                (*other).begin_ as *const rt::c_void,
                other_size.wrapping_mul(size_of::<*mut KnaMap_i32_MockNodeInfo_4_TreeNodeBase>()),
            );
            (*this).end_ = (*this).begin_.add(other_size);
        }
        Self::reset_to_inline_storage(other);
        this
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_2ee1f {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *mut Self) -> *mut Self {
        if this == other {
            return this;
        }
        if Self::is_big(other) {
            Self::FreeStorage(this);
            (*this).begin_ = (*other).begin_;
            (*this).end_ = (*other).end_;
            (*this).end_of_storage_ = (*other).end_of_storage_;
        } else {
            let other_size = Self::size(other);
            // Ranges cannot overlap and we can just emit a trivial memcpy. There is
            // always room for as much as fits inline, and a few words are copied
            // faster than counted.
            MemCopy(
                (*this).begin_ as *mut rt::c_void,
                (*other).begin_ as *const rt::c_void,
                other_size.wrapping_mul(size_of::<*mut KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase>()),
            );
            (*this).end_ = (*this).begin_.add(other_size);
        }
        Self::reset_to_inline_storage(other);
        this
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_f4281 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *mut Self) -> *mut Self {
        if this == other {
            return this;
        }
        if Self::is_big(other) {
            Self::FreeStorage(this);
            (*this).begin_ = (*other).begin_;
            (*this).end_ = (*other).end_;
            (*this).end_of_storage_ = (*other).end_of_storage_;
        } else {
            let other_size = Self::size(other);
            // Ranges cannot overlap and we can just emit a trivial memcpy. There is
            // always room for as much as fits inline, and a few words are copied
            // faster than counted.
            MemCopy(
                (*this).begin_ as *mut rt::c_void,
                (*other).begin_ as *const rt::c_void,
                other_size.wrapping_mul(size_of::<*mut KnaMap_u32_MockAvailableExpression_4_TreeNodeBase>()),
            );
            (*this).end_ = (*this).begin_.add(other_size);
        }
        Self::reset_to_inline_storage(other);
        this
    }
}

impl SmallVector_u8_10 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut u8 { (*this).begin_ }
}

impl SmallVector_u8_16 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut u8 { (*this).begin_ }
}

impl SmallVector_u8_220 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut u8 { (*this).begin_ }
}

impl SmallVector_u8_232 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut u8 { (*this).begin_ }
}

impl SmallVector_u8_255 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut u8 { (*this).begin_ }
}

impl SmallVector_u8_402 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut u8 { (*this).begin_ }
}

impl SmallVector_u8_652 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut u8 { (*this).begin_ }
}

impl SmallVector_Float32_5 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut Float32 { (*this).begin_ }
}

impl SmallVector_Float32_9 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut Float32 { (*this).begin_ }
}

impl SmallVector_RegisterRepresentation_1 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut RegisterRepresentation { (*this).begin_ }
}

impl SmallVector_RegisterRepresentation_3 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut RegisterRepresentation { (*this).begin_ }
}

impl SmallVector_RegisterRepresentation_9 {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut RegisterRepresentation { (*this).begin_ }
}

impl SmallVector_i32_0 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut i32 { (*this).begin_ }
}

impl SmallVector_i32_10 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut i32 { (*this).begin_ }
}

impl SmallVector_NonTrivial_i32_0 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut NonTrivial_i32 { (*this).begin_ }
}

impl SmallVector_NonTrivial_i32_10 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut NonTrivial_i32 { (*this).begin_ }
}

impl SmallVector_cae6 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut DirectHandleUnchecked_HeapNumber { (*this).begin_ }
}

impl SmallVector_DirectHandleUnchecked_Map_4 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut DirectHandleUnchecked_Map { (*this).begin_ }
}

impl SmallVector_DirectHandleUnchecked_String__10 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut DirectHandleUnchecked_String_ { (*this).begin_ }
}

impl base_SmallVector_LeafNode_ptr_64_b6966 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut *mut KnaMap_i32_i32_4_LeafNode { (*this).begin_ }
}

impl base_SmallVector_LeafNode_ptr_64_24642 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut *mut KnaMap_i32_i32_LeafNode { (*this).begin_ }
}

impl base_SmallVector_LeafNode_ptr_64_3618c {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut *mut KnaMap_i32_MockNodeInfo_4_LeafNode { (*this).begin_ }
}

impl base_SmallVector_LeafNode_ptr_64_b2964 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut *mut KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode { (*this).begin_ }
}

impl base_SmallVector_LeafNode_ptr_64_e3e59 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut *mut KnaMap_u32_MockAvailableExpression_4_LeafNode { (*this).begin_ }
}

impl SmallVector_i32_0 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut i32 { (*this).end_ }
}

impl SmallVector_i32_10 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut i32 { (*this).end_ }
}

impl SmallVector_u8_10 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut u8 { (*this).end_ }
}

impl SmallVector_u8_16 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut u8 { (*this).end_ }
}

impl SmallVector_u8_220 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut u8 { (*this).end_ }
}

impl SmallVector_u8_232 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut u8 { (*this).end_ }
}

impl SmallVector_u8_255 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut u8 { (*this).end_ }
}

impl SmallVector_u8_402 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut u8 { (*this).end_ }
}

impl SmallVector_u8_652 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut u8 { (*this).end_ }
}

impl SmallVector_NonTrivial_i32_0 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut NonTrivial_i32 { (*this).end_ }
}

impl SmallVector_NonTrivial_i32_10 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut NonTrivial_i32 { (*this).end_ }
}

impl SmallVector_cae6 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut DirectHandleUnchecked_HeapNumber { (*this).end_ }
}

impl SmallVector_DirectHandleUnchecked_Map_4 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut DirectHandleUnchecked_Map { (*this).end_ }
}

impl SmallVector_DirectHandleUnchecked_String__10 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut DirectHandleUnchecked_String_ { (*this).end_ }
}

impl base_SmallVector_LeafNode_ptr_64_b6966 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut *mut KnaMap_i32_i32_4_LeafNode { (*this).end_ }
}

impl base_SmallVector_LeafNode_ptr_64_24642 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut *mut KnaMap_i32_i32_LeafNode { (*this).end_ }
}

impl base_SmallVector_LeafNode_ptr_64_3618c {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut *mut KnaMap_i32_MockNodeInfo_4_LeafNode { (*this).end_ }
}

impl base_SmallVector_LeafNode_ptr_64_b2964 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut *mut KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode { (*this).end_ }
}

impl base_SmallVector_LeafNode_ptr_64_e3e59 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut *mut KnaMap_u32_MockAvailableExpression_4_LeafNode { (*this).end_ }
}

impl SmallVector_i32_0 {
    #[inline]
    pub unsafe fn rbegin(this: *mut Self) -> reverse_iterator_i32_ptr { make_reverse_iterator_i32_ptr((*this).end_) }
}

impl SmallVector_i32_10 {
    #[inline]
    pub unsafe fn rbegin(this: *mut Self) -> reverse_iterator_i32_ptr { make_reverse_iterator_i32_ptr((*this).end_) }
}

impl SmallVector_NonTrivial_i32_0 {
    #[inline]
    pub unsafe fn rbegin(this: *mut Self) -> reverse_iterator_NonTrivial_i32_ptr {
        make_reverse_iterator_NonTrivial_i32_ptr((*this).end_)
    }
}

impl SmallVector_NonTrivial_i32_10 {
    #[inline]
    pub unsafe fn rbegin(this: *mut Self) -> reverse_iterator_NonTrivial_i32_ptr {
        make_reverse_iterator_NonTrivial_i32_ptr((*this).end_)
    }
}

impl SmallVector_i32_0 {
    #[inline]
    pub unsafe fn rend(this: *mut Self) -> reverse_iterator_i32_ptr { make_reverse_iterator_i32_ptr((*this).begin_) }
}

impl SmallVector_i32_10 {
    #[inline]
    pub unsafe fn rend(this: *mut Self) -> reverse_iterator_i32_ptr { make_reverse_iterator_i32_ptr((*this).begin_) }
}

impl SmallVector_NonTrivial_i32_0 {
    #[inline]
    pub unsafe fn rend(this: *mut Self) -> reverse_iterator_NonTrivial_i32_ptr {
        make_reverse_iterator_NonTrivial_i32_ptr((*this).begin_)
    }
}

impl SmallVector_NonTrivial_i32_10 {
    #[inline]
    pub unsafe fn rend(this: *mut Self) -> reverse_iterator_NonTrivial_i32_ptr {
        make_reverse_iterator_NonTrivial_i32_ptr((*this).begin_)
    }
}

impl SmallVector_i32_0 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl SmallVector_i32_10 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl SmallVector_u8_10 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl SmallVector_u8_16 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl SmallVector_u8_220 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl SmallVector_u8_232 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl SmallVector_u8_255 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl SmallVector_u8_402 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl SmallVector_u8_652 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl SmallVector_NonTrivial_i32_0 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl SmallVector_NonTrivial_i32_10 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl SmallVector_cae6 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl SmallVector_DirectHandleUnchecked_String__10 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl SmallVector_Float32_5 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl SmallVector_Float32_9 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl SmallVector_RegisterRepresentation_1 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl SmallVector_RegisterRepresentation_3 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl SmallVector_RegisterRepresentation_9 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl base_SmallVector_LeafNode_ptr_64_b6966 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl base_SmallVector_TreeNodeBase_ptr_64_d8f32 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl base_SmallVector_LeafNode_ptr_64_24642 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl base_SmallVector_TreeNodeBase_ptr_64_eb64c {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl base_SmallVector_LeafNode_ptr_64_3618c {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl base_SmallVector_TreeNodeBase_ptr_64_05fec {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl base_SmallVector_LeafNode_ptr_64_b2964 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl base_SmallVector_TreeNodeBase_ptr_64_2ee1f {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl base_SmallVector_LeafNode_ptr_64_e3e59 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl base_SmallVector_TreeNodeBase_ptr_64_f4281 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl SmallVector_GenericKind_8 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).end_, (*this).begin_) as usize }
}

impl SmallVector_i32_0 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).end_ == (*this).begin_ }
}

impl SmallVector_i32_10 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).end_ == (*this).begin_ }
}

impl SmallVector_u32_8 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).end_ == (*this).begin_ }
}

impl SmallVector_NonTrivial_i32_0 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).end_ == (*this).begin_ }
}

impl SmallVector_NonTrivial_i32_10 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).end_ == (*this).begin_ }
}

impl SmallVector_OpIndex_32 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).end_ == (*this).begin_ }
}

impl base_SmallVector_LeafNode_ptr_64_b6966 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).end_ == (*this).begin_ }
}

impl base_SmallVector_LeafNode_ptr_64_24642 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).end_ == (*this).begin_ }
}

impl base_SmallVector_LeafNode_ptr_64_3618c {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).end_ == (*this).begin_ }
}

impl base_SmallVector_LeafNode_ptr_64_b2964 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).end_ == (*this).begin_ }
}

impl base_SmallVector_LeafNode_ptr_64_e3e59 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).end_ == (*this).begin_ }
}

impl SmallVector_i32_0 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_i32_10 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_u8_10 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_u8_16 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_u8_220 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_u8_232 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_u8_255 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_u8_402 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_u8_652 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_e194 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_e044 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_NonTrivial_i32_0 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_NonTrivial_i32_10 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_cae6 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_DirectHandleUnchecked_String__10 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_Float32_5 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_Float32_9 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_RegisterRepresentation_1 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_RegisterRepresentation_3 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_RegisterRepresentation_9 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl base_SmallVector_LeafNode_ptr_64_b6966 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_d8f32 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl base_SmallVector_LeafNode_ptr_64_24642 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_eb64c {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl base_SmallVector_LeafNode_ptr_64_3618c {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_05fec {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl base_SmallVector_LeafNode_ptr_64_b2964 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_2ee1f {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl base_SmallVector_LeafNode_ptr_64_e3e59 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_f4281 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_GenericKind_8 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize
    }
}

impl SmallVector_i32_0 {
    #[inline]
    pub unsafe fn front(this: *mut Self) -> *mut i32 { (*this).begin_.add(0) }
}

impl SmallVector_i32_10 {
    #[inline]
    pub unsafe fn front(this: *mut Self) -> *mut i32 { (*this).begin_.add(0) }
}

impl SmallVector_NonTrivial_i32_0 {
    #[inline]
    pub unsafe fn front(this: *mut Self) -> *mut NonTrivial_i32 { (*this).begin_.add(0) }
}

impl SmallVector_NonTrivial_i32_10 {
    #[inline]
    pub unsafe fn front(this: *mut Self) -> *mut NonTrivial_i32 { (*this).begin_.add(0) }
}

impl SmallVector_i32_0 {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut i32 { (*this).end_.offset(-1) }
}

impl SmallVector_i32_10 {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut i32 { (*this).end_.offset(-1) }
}

impl SmallVector_i32_2 {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut i32 { (*this).end_.offset(-1) }
}

impl SmallVector_NonTrivial_i32_0 {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut NonTrivial_i32 { (*this).end_.offset(-1) }
}

impl SmallVector_NonTrivial_i32_10 {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut NonTrivial_i32 { (*this).end_.offset(-1) }
}

impl SmallVector_OpIndex_32 {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut OpIndex { (*this).end_.offset(-1) }
}

impl base_SmallVector_LeafNode_ptr_64_b6966 {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut *mut KnaMap_i32_i32_4_LeafNode { (*this).end_.offset(-1) }
}

impl base_SmallVector_LeafNode_ptr_64_24642 {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut *mut KnaMap_i32_i32_LeafNode { (*this).end_.offset(-1) }
}

impl base_SmallVector_LeafNode_ptr_64_3618c {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut *mut KnaMap_i32_MockNodeInfo_4_LeafNode { (*this).end_.offset(-1) }
}

impl base_SmallVector_LeafNode_ptr_64_b2964 {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut *mut KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode { (*this).end_.offset(-1) }
}

impl base_SmallVector_LeafNode_ptr_64_e3e59 {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut *mut KnaMap_u32_MockAvailableExpression_4_LeafNode {
        (*this).end_.offset(-1)
    }
}

impl SmallVector_i32_0 {
    #[inline]
    pub unsafe fn at(this: *mut Self, index: usize) -> *mut i32 { (*this).begin_.add(index) }
}

impl SmallVector_i32_10 {
    #[inline]
    pub unsafe fn at(this: *mut Self, index: usize) -> *mut i32 { (*this).begin_.add(index) }
}

impl SmallVector_e194 {
    #[inline]
    pub unsafe fn at(this: *mut Self, index: usize) -> *mut ImplicitLifetimeNonTrivialConstructor {
        (*this).begin_.add(index)
    }
}

impl SmallVector_e044 {
    #[inline]
    pub unsafe fn at(this: *mut Self, index: usize) -> *mut ImplicitLifetimeNonTrivialConstructor {
        (*this).begin_.add(index)
    }
}

impl SmallVector_NonTrivial_i32_0 {
    #[inline]
    pub unsafe fn at(this: *mut Self, index: usize) -> *mut NonTrivial_i32 { (*this).begin_.add(index) }
}

impl SmallVector_NonTrivial_i32_10 {
    #[inline]
    pub unsafe fn at(this: *mut Self, index: usize) -> *mut NonTrivial_i32 { (*this).begin_.add(index) }
}

impl SmallVector_i32_0 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: usize) -> *mut i32 { (*this).begin_.add(index) }
}

impl SmallVector_i32_10 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: usize) -> *mut i32 { (*this).begin_.add(index) }
}

impl SmallVector_u32_8 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: usize) -> *mut u32 { (*this).begin_.add(index) }
}

impl SmallVector_NonTrivial_i32_0 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: usize) -> *mut NonTrivial_i32 { (*this).begin_.add(index) }
}

impl SmallVector_NonTrivial_i32_10 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: usize) -> *mut NonTrivial_i32 { (*this).begin_.add(index) }
}

impl SmallVector_cae6 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: usize) -> *mut DirectHandleUnchecked_HeapNumber {
        (*this).begin_.add(index)
    }
}

impl SmallVector_DirectHandleUnchecked_String__10 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: usize) -> *mut DirectHandleUnchecked_String_ {
        (*this).begin_.add(index)
    }
}

impl SmallVector_Float32_5 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: usize) -> *mut Float32 { (*this).begin_.add(index) }
}

impl SmallVector_Float32_9 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: usize) -> *mut Float32 { (*this).begin_.add(index) }
}

impl SmallVector_OpIndex_4 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: usize) -> *mut OpIndex { (*this).begin_.add(index) }
}

impl base_SmallVector_LeafNode_ptr_64_b6966 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: usize) -> *mut *mut KnaMap_i32_i32_4_LeafNode {
        (*this).begin_.add(index)
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_d8f32 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: usize) -> *mut *mut KnaMap_i32_i32_4_TreeNodeBase {
        (*this).begin_.add(index)
    }
}

impl base_SmallVector_LeafNode_ptr_64_24642 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: usize) -> *mut *mut KnaMap_i32_i32_LeafNode {
        (*this).begin_.add(index)
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_eb64c {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: usize) -> *mut *mut KnaMap_i32_i32_TreeNodeBase {
        (*this).begin_.add(index)
    }
}

impl base_SmallVector_LeafNode_ptr_64_3618c {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: usize) -> *mut *mut KnaMap_i32_MockNodeInfo_4_LeafNode {
        (*this).begin_.add(index)
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_05fec {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: usize) -> *mut *mut KnaMap_i32_MockNodeInfo_4_TreeNodeBase {
        (*this).begin_.add(index)
    }
}

impl base_SmallVector_LeafNode_ptr_64_b2964 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: usize) -> *mut *mut KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode {
        (*this).begin_.add(index)
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_2ee1f {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: usize) -> *mut *mut KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase {
        (*this).begin_.add(index)
    }
}

impl base_SmallVector_LeafNode_ptr_64_e3e59 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: usize) -> *mut *mut KnaMap_u32_MockAvailableExpression_4_LeafNode {
        (*this).begin_.add(index)
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_f4281 {
    #[inline]
    pub unsafe fn op_index(
        this: *mut Self,
        index: usize,
    ) -> *mut *mut KnaMap_u32_MockAvailableExpression_4_TreeNodeBase {
        (*this).begin_.add(index)
    }
}

impl SmallVector_GenericKind_8 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: usize) -> *mut GenericKind { (*this).begin_.add(index) }
}

impl CallTargetVector {
    #[inline]
    pub unsafe fn at(this: *const Self, index: usize) -> *const CallTarget { (*this).begin_.add(index) }

    #[inline]
    pub unsafe fn op_index_const(this: *const Self, index: usize) -> *const CallTarget { Self::at(this, index) }
}

impl SmallVector_i32_0 {
    #[inline]
    pub unsafe fn emplace_back_i32(this: *mut Self, args: *mut i32) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_emplace_back_i32(this, args);
            return;
        }
        Self::emplace_back_unchecked_i32(this, args);
    }
}

impl SmallVector_i32_10 {
    #[inline]
    pub unsafe fn emplace_back_i32(this: *mut Self, args: *mut i32) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_emplace_back_i32(this, args);
            return;
        }
        Self::emplace_back_unchecked_i32(this, args);
    }
}

impl SmallVector_NonTrivial_i32_0 {
    #[inline]
    pub unsafe fn emplace_back_i32(this: *mut Self, args: *mut i32) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_emplace_back_i32(this, args);
            return;
        }
        Self::emplace_back_unchecked_i32(this, args);
    }
}

impl SmallVector_NonTrivial_i32_10 {
    #[inline]
    pub unsafe fn emplace_back_i32(this: *mut Self, args: *mut i32) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_emplace_back_i32(this, args);
            return;
        }
        Self::emplace_back_unchecked_i32(this, args);
    }
}

impl SmallVector_i32_0 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: i32) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_i32(this, &raw mut x);
    }
}

impl SmallVector_i32_10 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: i32) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_i32(this, &raw mut x);
    }
}

impl SmallVector_u8_10 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: u8) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_u8(this, &raw mut x);
    }
}

impl SmallVector_u8_16 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: u8) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_u8(this, &raw mut x);
    }
}

impl SmallVector_u8_220 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: u8) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_u8(this, &raw mut x);
    }
}

impl SmallVector_u8_232 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: u8) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_u8(this, &raw mut x);
    }
}

impl SmallVector_u8_255 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: u8) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_u8(this, &raw mut x);
    }
}

impl SmallVector_u8_402 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: u8) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_u8(this, &raw mut x);
    }
}

impl SmallVector_u8_652 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: u8) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_u8(this, &raw mut x);
    }
}

impl SmallVector_NonTrivial_i32_0 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, x: *mut NonTrivial_i32) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, &mut rt::scoped(NonTrivial_i32::local_new_NonTrivial_i32_ref_3a5f8(x)).0);
            return;
        }
        Self::emplace_back_unchecked_NonTrivial_i32(this, x);
    }
}

impl SmallVector_NonTrivial_i32_10 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, x: *mut NonTrivial_i32) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, &mut rt::scoped(NonTrivial_i32::local_new_NonTrivial_i32_ref_3a5f8(x)).0);
            return;
        }
        Self::emplace_back_unchecked_NonTrivial_i32(this, x);
    }
}

impl SmallVector_cae6 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: DirectHandleUnchecked_HeapNumber) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_DirectHandleUnchecked_HeapNumber(this, &raw mut x);
    }
}

impl SmallVector_DirectHandleUnchecked_String__10 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: DirectHandleUnchecked_String_) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_DirectHandleUnchecked_String_(this, &raw mut x);
    }
}

impl SmallVector_Float32_5 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: Float32) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_Float32(this, &raw mut x);
    }
}

impl SmallVector_Float32_9 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: Float32) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_Float32(this, &raw mut x);
    }
}

impl SmallVector_RegisterRepresentation_9 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: RegisterRepresentation) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_RegisterRepresentation(this, &raw mut x);
    }
}

impl base_SmallVector_LeafNode_ptr_64_b6966 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: *mut KnaMap_i32_i32_4_LeafNode) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_LeafNode_ptr(this, &raw mut x);
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_d8f32 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: *mut KnaMap_i32_i32_4_TreeNodeBase) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_TreeNodeBase_ptr(this, &raw mut x);
    }
}

impl base_SmallVector_LeafNode_ptr_64_24642 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: *mut KnaMap_i32_i32_LeafNode) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_LeafNode_ptr(this, &raw mut x);
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_eb64c {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: *mut KnaMap_i32_i32_TreeNodeBase) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_TreeNodeBase_ptr(this, &raw mut x);
    }
}

impl base_SmallVector_LeafNode_ptr_64_3618c {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: *mut KnaMap_i32_MockNodeInfo_4_LeafNode) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_LeafNode_ptr(this, &raw mut x);
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_05fec {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: *mut KnaMap_i32_MockNodeInfo_4_TreeNodeBase) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_TreeNodeBase_ptr(this, &raw mut x);
    }
}

impl base_SmallVector_LeafNode_ptr_64_b2964 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: *mut KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_LeafNode_ptr(this, &raw mut x);
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_2ee1f {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: *mut KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_TreeNodeBase_ptr(this, &raw mut x);
    }
}

impl base_SmallVector_LeafNode_ptr_64_e3e59 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: *mut KnaMap_u32_MockAvailableExpression_4_LeafNode) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_LeafNode_ptr(this, &raw mut x);
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_f4281 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: *mut KnaMap_u32_MockAvailableExpression_4_TreeNodeBase) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_TreeNodeBase_ptr(this, &raw mut x);
    }
}

impl SmallVector_GenericKind_8 {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, mut x: GenericKind) {
        if (*this).end_ == (*this).end_of_storage_ {
            Self::grow_and_push_back(this, x);
            return;
        }
        Self::emplace_back_unchecked_GenericKind(this, &raw mut x);
    }
}

impl SmallVector_i32_0 {
    #[inline]
    pub unsafe fn pop_back(this: *mut Self, count: usize) {
        (*this).end_ = (*this).end_.offset((count as isize).wrapping_neg());
    }
}

impl SmallVector_i32_10 {
    #[inline]
    pub unsafe fn pop_back(this: *mut Self, count: usize) {
        (*this).end_ = (*this).end_.offset((count as isize).wrapping_neg());
    }
}

impl SmallVector_i32_2 {
    #[inline]
    pub unsafe fn pop_back(this: *mut Self, count: usize) {
        (*this).end_ = (*this).end_.offset((count as isize).wrapping_neg());
    }
}

impl SmallVector_NonTrivial_i32_0 {
    #[inline]
    pub unsafe fn pop_back(this: *mut Self, count: usize) {
        (*this).end_ = (*this).end_.offset((count as isize).wrapping_neg());
        destroy_n_NonTrivial_i32_ptr_usize((*this).end_, count);
    }
}

impl SmallVector_NonTrivial_i32_10 {
    #[inline]
    pub unsafe fn pop_back(this: *mut Self, count: usize) {
        (*this).end_ = (*this).end_.offset((count as isize).wrapping_neg());
        destroy_n_NonTrivial_i32_ptr_usize((*this).end_, count);
    }
}

impl SmallVector_OpIndex_32 {
    #[inline]
    pub unsafe fn pop_back(this: *mut Self, count: usize) {
        (*this).end_ = (*this).end_.offset((count as isize).wrapping_neg());
    }
}

impl SmallVector_i32_0 {
    #[inline]
    pub unsafe fn insert(this: *mut Self, pos: *mut i32, value: *const i32) -> *mut i32 {
        Self::insert_usize(this, pos, 1, value)
    }
}

impl SmallVector_i32_10 {
    #[inline]
    pub unsafe fn insert(this: *mut Self, pos: *mut i32, value: *const i32) -> *mut i32 {
        Self::insert_usize(this, pos, 1, value)
    }
}

impl SmallVector_NonTrivial_i32_0 {
    #[inline]
    pub unsafe fn insert(
        this: *mut Self,
        pos: *mut NonTrivial_i32,
        value: *const NonTrivial_i32,
    ) -> *mut NonTrivial_i32 {
        Self::insert_usize(this, pos, 1, value)
    }
}

impl SmallVector_NonTrivial_i32_10 {
    #[inline]
    pub unsafe fn insert(
        this: *mut Self,
        pos: *mut NonTrivial_i32,
        value: *const NonTrivial_i32,
    ) -> *mut NonTrivial_i32 {
        Self::insert_usize(this, pos, 1, value)
    }
}

impl SmallVector_i32_0 {
    #[inline]
    pub unsafe fn insert_usize(this: *mut Self, mut pos: *mut i32, count: usize, value: *const i32) -> *mut i32 {
        let offset = rt::ptr_diff(pos, (*this).begin_) as usize;
        let old_size = Self::size(this);
        Self::resize(this, old_size.wrapping_add(count));
        pos = (*this).begin_.add(offset);
        let old_end: *mut i32 = (*this).begin_.add(old_size);
        move_backward_i32_ptr_i32_ptr(pos, old_end, (*this).end_);
        fill_n_i32_ptr_usize_i32(pos, count, value);
        pos
    }
}

impl SmallVector_i32_10 {
    #[inline]
    pub unsafe fn insert_usize(this: *mut Self, mut pos: *mut i32, count: usize, value: *const i32) -> *mut i32 {
        let offset = rt::ptr_diff(pos, (*this).begin_) as usize;
        let old_size = Self::size(this);
        Self::resize(this, old_size.wrapping_add(count));
        pos = (*this).begin_.add(offset);
        let old_end: *mut i32 = (*this).begin_.add(old_size);
        move_backward_i32_ptr_i32_ptr(pos, old_end, (*this).end_);
        fill_n_i32_ptr_usize_i32(pos, count, value);
        pos
    }
}

impl SmallVector_NonTrivial_i32_0 {
    #[inline]
    pub unsafe fn insert_usize(
        this: *mut Self,
        mut pos: *mut NonTrivial_i32,
        count: usize,
        value: *const NonTrivial_i32,
    ) -> *mut NonTrivial_i32 {
        let offset = rt::ptr_diff(pos, (*this).begin_) as usize;
        let old_size = Self::size(this);
        Self::resize(this, old_size.wrapping_add(count));
        pos = (*this).begin_.add(offset);
        let old_end: *mut NonTrivial_i32 = (*this).begin_.add(old_size);
        move_backward_63c3(pos, old_end, (*this).end_);
        fill_n_e446(pos, count, value);
        pos
    }
}

impl SmallVector_NonTrivial_i32_10 {
    #[inline]
    pub unsafe fn insert_usize(
        this: *mut Self,
        mut pos: *mut NonTrivial_i32,
        count: usize,
        value: *const NonTrivial_i32,
    ) -> *mut NonTrivial_i32 {
        let offset = rt::ptr_diff(pos, (*this).begin_) as usize;
        let old_size = Self::size(this);
        Self::resize(this, old_size.wrapping_add(count));
        pos = (*this).begin_.add(offset);
        let old_end: *mut NonTrivial_i32 = (*this).begin_.add(old_size);
        move_backward_63c3(pos, old_end, (*this).end_);
        fill_n_e446(pos, count, value);
        pos
    }
}

impl SmallVector_i32_0 {
    #[inline]
    pub unsafe fn insert_const_i32_ptr(
        this: *mut Self,
        mut pos: *mut i32,
        begin: *const i32,
        end: *const i32,
    ) -> *mut i32 {
        let offset = rt::ptr_diff(pos, (*this).begin_) as usize;
        let count = distance_const_i32_ptr(begin, end) as usize;
        let old_size = Self::size(this);
        Self::resize(this, old_size.wrapping_add(count));
        pos = (*this).begin_.add(offset);
        let old_end: *mut i32 = (*this).begin_.add(old_size);
        move_backward_i32_ptr_i32_ptr(pos, old_end, (*this).end_);
        copy_const_i32_ptr_i32_ptr(begin, end, pos);
        pos
    }

    #[inline]
    pub unsafe fn insert___wrap_iter_i32_ptr(
        this: *mut Self,
        mut pos: *mut i32,
        begin: __wrap_iter_i32_ptr,
        end: __wrap_iter_i32_ptr,
    ) -> *mut i32 {
        let offset = rt::ptr_diff(pos, (*this).begin_) as usize;
        let count = distance___wrap_iter_i32_ptr(begin, end) as usize;
        let old_size = Self::size(this);
        Self::resize(this, old_size.wrapping_add(count));
        pos = (*this).begin_.add(offset);
        let old_end: *mut i32 = (*this).begin_.add(old_size);
        move_backward_i32_ptr_i32_ptr(pos, old_end, (*this).end_);
        copy___wrap_iter_i32_ptr_i32_ptr(begin, end, pos);
        pos
    }
}

impl SmallVector_i32_10 {
    #[inline]
    pub unsafe fn insert_const_i32_ptr(
        this: *mut Self,
        mut pos: *mut i32,
        begin: *const i32,
        end: *const i32,
    ) -> *mut i32 {
        let offset = rt::ptr_diff(pos, (*this).begin_) as usize;
        let count = distance_const_i32_ptr(begin, end) as usize;
        let old_size = Self::size(this);
        Self::resize(this, old_size.wrapping_add(count));
        pos = (*this).begin_.add(offset);
        let old_end: *mut i32 = (*this).begin_.add(old_size);
        move_backward_i32_ptr_i32_ptr(pos, old_end, (*this).end_);
        copy_const_i32_ptr_i32_ptr(begin, end, pos);
        pos
    }

    #[inline]
    pub unsafe fn insert___wrap_iter_i32_ptr(
        this: *mut Self,
        mut pos: *mut i32,
        begin: __wrap_iter_i32_ptr,
        end: __wrap_iter_i32_ptr,
    ) -> *mut i32 {
        let offset = rt::ptr_diff(pos, (*this).begin_) as usize;
        let count = distance___wrap_iter_i32_ptr(begin, end) as usize;
        let old_size = Self::size(this);
        Self::resize(this, old_size.wrapping_add(count));
        pos = (*this).begin_.add(offset);
        let old_end: *mut i32 = (*this).begin_.add(old_size);
        move_backward_i32_ptr_i32_ptr(pos, old_end, (*this).end_);
        copy___wrap_iter_i32_ptr_i32_ptr(begin, end, pos);
        pos
    }
}

impl SmallVector_u8_10 {
    #[inline]
    pub unsafe fn insert___wrap_iter_const_u8_ptr(
        this: *mut Self,
        mut pos: *mut u8,
        begin: __wrap_iter_const_u8_ptr,
        end: __wrap_iter_const_u8_ptr,
    ) -> *mut u8 {
        let offset = rt::ptr_diff(pos, (*this).begin_) as usize;
        let count = distance___wrap_iter_const_u8_ptr(begin, end) as usize;
        let old_size = Self::size(this);
        Self::resize(this, old_size.wrapping_add(count));
        pos = (*this).begin_.add(offset);
        let old_end: *mut u8 = (*this).begin_.add(old_size);
        move_backward_u8_ptr_u8_ptr(pos, old_end, (*this).end_);
        copy___wrap_iter_const_u8_ptr_u8_ptr(begin, end, pos);
        pos
    }
}

impl SmallVector_u8_16 {
    #[inline]
    pub unsafe fn insert___wrap_iter_const_u8_ptr(
        this: *mut Self,
        mut pos: *mut u8,
        begin: __wrap_iter_const_u8_ptr,
        end: __wrap_iter_const_u8_ptr,
    ) -> *mut u8 {
        let offset = rt::ptr_diff(pos, (*this).begin_) as usize;
        let count = distance___wrap_iter_const_u8_ptr(begin, end) as usize;
        let old_size = Self::size(this);
        Self::resize(this, old_size.wrapping_add(count));
        pos = (*this).begin_.add(offset);
        let old_end: *mut u8 = (*this).begin_.add(old_size);
        move_backward_u8_ptr_u8_ptr(pos, old_end, (*this).end_);
        copy___wrap_iter_const_u8_ptr_u8_ptr(begin, end, pos);
        pos
    }
}

impl SmallVector_u8_220 {
    #[inline]
    pub unsafe fn insert_const_u8_ptr(this: *mut Self, mut pos: *mut u8, begin: *const u8, end: *const u8) -> *mut u8 {
        let offset = rt::ptr_diff(pos, (*this).begin_) as usize;
        let count = distance_const_u8_ptr(begin, end) as usize;
        let old_size = Self::size(this);
        Self::resize(this, old_size.wrapping_add(count));
        pos = (*this).begin_.add(offset);
        let old_end: *mut u8 = (*this).begin_.add(old_size);
        move_backward_u8_ptr_u8_ptr(pos, old_end, (*this).end_);
        copy_const_u8_ptr_u8_ptr(begin, end, pos);
        pos
    }

    #[inline]
    pub unsafe fn insert___wrap_iter_const_u8_ptr(
        this: *mut Self,
        mut pos: *mut u8,
        begin: __wrap_iter_const_u8_ptr,
        end: __wrap_iter_const_u8_ptr,
    ) -> *mut u8 {
        let offset = rt::ptr_diff(pos, (*this).begin_) as usize;
        let count = distance___wrap_iter_const_u8_ptr(begin, end) as usize;
        let old_size = Self::size(this);
        Self::resize(this, old_size.wrapping_add(count));
        pos = (*this).begin_.add(offset);
        let old_end: *mut u8 = (*this).begin_.add(old_size);
        move_backward_u8_ptr_u8_ptr(pos, old_end, (*this).end_);
        copy___wrap_iter_const_u8_ptr_u8_ptr(begin, end, pos);
        pos
    }
}

impl SmallVector_u8_232 {
    #[inline]
    pub unsafe fn insert_const_u8_ptr(this: *mut Self, mut pos: *mut u8, begin: *const u8, end: *const u8) -> *mut u8 {
        let offset = rt::ptr_diff(pos, (*this).begin_) as usize;
        let count = distance_const_u8_ptr(begin, end) as usize;
        let old_size = Self::size(this);
        Self::resize(this, old_size.wrapping_add(count));
        pos = (*this).begin_.add(offset);
        let old_end: *mut u8 = (*this).begin_.add(old_size);
        move_backward_u8_ptr_u8_ptr(pos, old_end, (*this).end_);
        copy_const_u8_ptr_u8_ptr(begin, end, pos);
        pos
    }

    #[inline]
    pub unsafe fn insert___wrap_iter_const_u8_ptr(
        this: *mut Self,
        mut pos: *mut u8,
        begin: __wrap_iter_const_u8_ptr,
        end: __wrap_iter_const_u8_ptr,
    ) -> *mut u8 {
        let offset = rt::ptr_diff(pos, (*this).begin_) as usize;
        let count = distance___wrap_iter_const_u8_ptr(begin, end) as usize;
        let old_size = Self::size(this);
        Self::resize(this, old_size.wrapping_add(count));
        pos = (*this).begin_.add(offset);
        let old_end: *mut u8 = (*this).begin_.add(old_size);
        move_backward_u8_ptr_u8_ptr(pos, old_end, (*this).end_);
        copy___wrap_iter_const_u8_ptr_u8_ptr(begin, end, pos);
        pos
    }
}

impl SmallVector_u8_255 {
    #[inline]
    pub unsafe fn insert_const_u8_ptr(this: *mut Self, mut pos: *mut u8, begin: *const u8, end: *const u8) -> *mut u8 {
        let offset = rt::ptr_diff(pos, (*this).begin_) as usize;
        let count = distance_const_u8_ptr(begin, end) as usize;
        let old_size = Self::size(this);
        Self::resize(this, old_size.wrapping_add(count));
        pos = (*this).begin_.add(offset);
        let old_end: *mut u8 = (*this).begin_.add(old_size);
        move_backward_u8_ptr_u8_ptr(pos, old_end, (*this).end_);
        copy_const_u8_ptr_u8_ptr(begin, end, pos);
        pos
    }

    #[inline]
    pub unsafe fn insert___wrap_iter_const_u8_ptr(
        this: *mut Self,
        mut pos: *mut u8,
        begin: __wrap_iter_const_u8_ptr,
        end: __wrap_iter_const_u8_ptr,
    ) -> *mut u8 {
        let offset = rt::ptr_diff(pos, (*this).begin_) as usize;
        let count = distance___wrap_iter_const_u8_ptr(begin, end) as usize;
        let old_size = Self::size(this);
        Self::resize(this, old_size.wrapping_add(count));
        pos = (*this).begin_.add(offset);
        let old_end: *mut u8 = (*this).begin_.add(old_size);
        move_backward_u8_ptr_u8_ptr(pos, old_end, (*this).end_);
        copy___wrap_iter_const_u8_ptr_u8_ptr(begin, end, pos);
        pos
    }
}

impl SmallVector_u8_402 {
    #[inline]
    pub unsafe fn insert_const_u8_ptr(this: *mut Self, mut pos: *mut u8, begin: *const u8, end: *const u8) -> *mut u8 {
        let offset = rt::ptr_diff(pos, (*this).begin_) as usize;
        let count = distance_const_u8_ptr(begin, end) as usize;
        let old_size = Self::size(this);
        Self::resize(this, old_size.wrapping_add(count));
        pos = (*this).begin_.add(offset);
        let old_end: *mut u8 = (*this).begin_.add(old_size);
        move_backward_u8_ptr_u8_ptr(pos, old_end, (*this).end_);
        copy_const_u8_ptr_u8_ptr(begin, end, pos);
        pos
    }

    #[inline]
    pub unsafe fn insert___wrap_iter_const_u8_ptr(
        this: *mut Self,
        mut pos: *mut u8,
        begin: __wrap_iter_const_u8_ptr,
        end: __wrap_iter_const_u8_ptr,
    ) -> *mut u8 {
        let offset = rt::ptr_diff(pos, (*this).begin_) as usize;
        let count = distance___wrap_iter_const_u8_ptr(begin, end) as usize;
        let old_size = Self::size(this);
        Self::resize(this, old_size.wrapping_add(count));
        pos = (*this).begin_.add(offset);
        let old_end: *mut u8 = (*this).begin_.add(old_size);
        move_backward_u8_ptr_u8_ptr(pos, old_end, (*this).end_);
        copy___wrap_iter_const_u8_ptr_u8_ptr(begin, end, pos);
        pos
    }
}

impl SmallVector_u8_652 {
    #[inline]
    pub unsafe fn insert_const_u8_ptr(this: *mut Self, mut pos: *mut u8, begin: *const u8, end: *const u8) -> *mut u8 {
        let offset = rt::ptr_diff(pos, (*this).begin_) as usize;
        let count = distance_const_u8_ptr(begin, end) as usize;
        let old_size = Self::size(this);
        Self::resize(this, old_size.wrapping_add(count));
        pos = (*this).begin_.add(offset);
        let old_end: *mut u8 = (*this).begin_.add(old_size);
        move_backward_u8_ptr_u8_ptr(pos, old_end, (*this).end_);
        copy_const_u8_ptr_u8_ptr(begin, end, pos);
        pos
    }

    #[inline]
    pub unsafe fn insert___wrap_iter_const_u8_ptr(
        this: *mut Self,
        mut pos: *mut u8,
        begin: __wrap_iter_const_u8_ptr,
        end: __wrap_iter_const_u8_ptr,
    ) -> *mut u8 {
        let offset = rt::ptr_diff(pos, (*this).begin_) as usize;
        let count = distance___wrap_iter_const_u8_ptr(begin, end) as usize;
        let old_size = Self::size(this);
        Self::resize(this, old_size.wrapping_add(count));
        pos = (*this).begin_.add(offset);
        let old_end: *mut u8 = (*this).begin_.add(old_size);
        move_backward_u8_ptr_u8_ptr(pos, old_end, (*this).end_);
        copy___wrap_iter_const_u8_ptr_u8_ptr(begin, end, pos);
        pos
    }

    #[inline]
    pub unsafe fn insert___wrap_iter_u8_ptr(
        this: *mut Self,
        mut pos: *mut u8,
        begin: __wrap_iter_u8_ptr,
        end: __wrap_iter_u8_ptr,
    ) -> *mut u8 {
        let offset = rt::ptr_diff(pos, (*this).begin_) as usize;
        let count = distance___wrap_iter_u8_ptr(begin, end) as usize;
        let old_size = Self::size(this);
        Self::resize(this, old_size.wrapping_add(count));
        pos = (*this).begin_.add(offset);
        let old_end: *mut u8 = (*this).begin_.add(old_size);
        move_backward_u8_ptr_u8_ptr(pos, old_end, (*this).end_);
        copy___wrap_iter_u8_ptr_u8_ptr(begin, end, pos);
        pos
    }
}

impl SmallVector_NonTrivial_i32_0 {
    #[inline]
    pub unsafe fn insert_const_NonTrivial_i32_ptr(
        this: *mut Self,
        mut pos: *mut NonTrivial_i32,
        begin: *const NonTrivial_i32,
        end: *const NonTrivial_i32,
    ) -> *mut NonTrivial_i32 {
        let offset = rt::ptr_diff(pos, (*this).begin_) as usize;
        let count = distance_const_NonTrivial_i32_ptr(begin, end) as usize;
        let old_size = Self::size(this);
        Self::resize(this, old_size.wrapping_add(count));
        pos = (*this).begin_.add(offset);
        let old_end: *mut NonTrivial_i32 = (*this).begin_.add(old_size);
        move_backward_63c3(pos, old_end, (*this).end_);
        copy_aa30(begin, end, pos);
        pos
    }

    #[inline]
    pub unsafe fn insert___wrap_iter_NonTrivial_i32_ptr(
        this: *mut Self,
        mut pos: *mut NonTrivial_i32,
        begin: __wrap_iter_NonTrivial_i32_ptr,
        end: __wrap_iter_NonTrivial_i32_ptr,
    ) -> *mut NonTrivial_i32 {
        let offset = rt::ptr_diff(pos, (*this).begin_) as usize;
        let count = distance___wrap_iter_NonTrivial_i32_ptr(begin, end) as usize;
        let old_size = Self::size(this);
        Self::resize(this, old_size.wrapping_add(count));
        pos = (*this).begin_.add(offset);
        let old_end: *mut NonTrivial_i32 = (*this).begin_.add(old_size);
        move_backward_63c3(pos, old_end, (*this).end_);
        copy_27d7(begin, end, pos);
        pos
    }
}

impl SmallVector_NonTrivial_i32_10 {
    #[inline]
    pub unsafe fn insert_const_NonTrivial_i32_ptr(
        this: *mut Self,
        mut pos: *mut NonTrivial_i32,
        begin: *const NonTrivial_i32,
        end: *const NonTrivial_i32,
    ) -> *mut NonTrivial_i32 {
        let offset = rt::ptr_diff(pos, (*this).begin_) as usize;
        let count = distance_const_NonTrivial_i32_ptr(begin, end) as usize;
        let old_size = Self::size(this);
        Self::resize(this, old_size.wrapping_add(count));
        pos = (*this).begin_.add(offset);
        let old_end: *mut NonTrivial_i32 = (*this).begin_.add(old_size);
        move_backward_63c3(pos, old_end, (*this).end_);
        copy_aa30(begin, end, pos);
        pos
    }

    #[inline]
    pub unsafe fn insert___wrap_iter_NonTrivial_i32_ptr(
        this: *mut Self,
        mut pos: *mut NonTrivial_i32,
        begin: __wrap_iter_NonTrivial_i32_ptr,
        end: __wrap_iter_NonTrivial_i32_ptr,
    ) -> *mut NonTrivial_i32 {
        let offset = rt::ptr_diff(pos, (*this).begin_) as usize;
        let count = distance___wrap_iter_NonTrivial_i32_ptr(begin, end) as usize;
        let old_size = Self::size(this);
        Self::resize(this, old_size.wrapping_add(count));
        pos = (*this).begin_.add(offset);
        let old_end: *mut NonTrivial_i32 = (*this).begin_.add(old_size);
        move_backward_63c3(pos, old_end, (*this).end_);
        copy_27d7(begin, end, pos);
        pos
    }
}

impl SmallVector_u8_220 {
    #[inline]
    pub unsafe fn insert(this: *mut Self, pos: *mut u8, values: initializer_list_const_u8) -> *mut u8 {
        Self::insert_const_u8_ptr(this, pos, values.begin(), values.end())
    }
}

impl SmallVector_u8_232 {
    #[inline]
    pub unsafe fn insert(this: *mut Self, pos: *mut u8, values: initializer_list_const_u8) -> *mut u8 {
        Self::insert_const_u8_ptr(this, pos, values.begin(), values.end())
    }
}

impl SmallVector_u8_255 {
    #[inline]
    pub unsafe fn insert(this: *mut Self, pos: *mut u8, values: initializer_list_const_u8) -> *mut u8 {
        Self::insert_const_u8_ptr(this, pos, values.begin(), values.end())
    }
}

impl SmallVector_u8_402 {
    #[inline]
    pub unsafe fn insert(this: *mut Self, pos: *mut u8, values: initializer_list_const_u8) -> *mut u8 {
        Self::insert_const_u8_ptr(this, pos, values.begin(), values.end())
    }
}

impl SmallVector_u8_652 {
    #[inline]
    pub unsafe fn insert(this: *mut Self, pos: *mut u8, values: initializer_list_const_u8) -> *mut u8 {
        Self::insert_const_u8_ptr(this, pos, values.begin(), values.end())
    }
}

impl SmallVector_i32_0 {
    #[inline]
    pub unsafe fn insert_initializer_list_i32(
        this: *mut Self,
        pos: *mut i32,
        values: initializer_list_i32,
    ) -> *mut i32 {
        Self::insert_const_i32_ptr(this, pos, begin_initializer_list_i32(values), end_initializer_list_i32(values))
    }
}

impl SmallVector_i32_10 {
    #[inline]
    pub unsafe fn insert_initializer_list_i32(
        this: *mut Self,
        pos: *mut i32,
        values: initializer_list_i32,
    ) -> *mut i32 {
        Self::insert_const_i32_ptr(this, pos, begin_initializer_list_i32(values), end_initializer_list_i32(values))
    }
}

impl SmallVector_u8_10 {
    #[inline]
    pub unsafe fn insert_array_u8_0(this: *mut Self, pos: *mut u8, values: array_u8_0) -> *mut u8 {
        Self::insert___wrap_iter_const_u8_ptr(this, pos, begin_array_u8_0(values), end_array_u8_0(values))
    }

    #[inline]
    pub unsafe fn insert_array_u8_1(this: *mut Self, pos: *mut u8, values: *const array_u8_1) -> *mut u8 {
        Self::insert___wrap_iter_const_u8_ptr(this, pos, begin_array_u8_1(values), end_array_u8_1(values))
    }

    #[inline]
    pub unsafe fn insert_array_u8_2(this: *mut Self, pos: *mut u8, values: *const array_u8_2) -> *mut u8 {
        Self::insert___wrap_iter_const_u8_ptr(this, pos, begin_array_u8_2(values), end_array_u8_2(values))
    }

    #[inline]
    pub unsafe fn insert_array_u8_5(this: *mut Self, pos: *mut u8, values: *const array_u8_5) -> *mut u8 {
        Self::insert___wrap_iter_const_u8_ptr(this, pos, begin_array_u8_5(values), end_array_u8_5(values))
    }

    #[inline]
    pub unsafe fn insert_array_u8_6(this: *mut Self, pos: *mut u8, values: *const array_u8_6) -> *mut u8 {
        Self::insert___wrap_iter_const_u8_ptr(this, pos, begin_array_u8_6(values), end_array_u8_6(values))
    }
}

impl SmallVector_u8_16 {
    #[inline]
    pub unsafe fn insert_array_u8_0(this: *mut Self, pos: *mut u8, values: array_u8_0) -> *mut u8 {
        Self::insert___wrap_iter_const_u8_ptr(this, pos, begin_array_u8_0(values), end_array_u8_0(values))
    }

    #[inline]
    pub unsafe fn insert_array_u8_1(this: *mut Self, pos: *mut u8, values: *const array_u8_1) -> *mut u8 {
        Self::insert___wrap_iter_const_u8_ptr(this, pos, begin_array_u8_1(values), end_array_u8_1(values))
    }

    #[inline]
    pub unsafe fn insert_array_u8_2(this: *mut Self, pos: *mut u8, values: *const array_u8_2) -> *mut u8 {
        Self::insert___wrap_iter_const_u8_ptr(this, pos, begin_array_u8_2(values), end_array_u8_2(values))
    }

    #[inline]
    pub unsafe fn insert_array_u8_5(this: *mut Self, pos: *mut u8, values: *const array_u8_5) -> *mut u8 {
        Self::insert___wrap_iter_const_u8_ptr(this, pos, begin_array_u8_5(values), end_array_u8_5(values))
    }

    #[inline]
    pub unsafe fn insert_array_u8_6(this: *mut Self, pos: *mut u8, values: *const array_u8_6) -> *mut u8 {
        Self::insert___wrap_iter_const_u8_ptr(this, pos, begin_array_u8_6(values), end_array_u8_6(values))
    }
}

impl SmallVector_u8_220 {
    #[inline]
    pub unsafe fn insert_array_u8_19(this: *mut Self, pos: *mut u8, values: *const array_u8_19) -> *mut u8 {
        Self::insert___wrap_iter_const_u8_ptr(this, pos, begin_array_u8_19(values), end_array_u8_19(values))
    }

    #[inline]
    pub unsafe fn insert_array_u8_7(this: *mut Self, pos: *mut u8, values: *const array_u8_7) -> *mut u8 {
        Self::insert___wrap_iter_const_u8_ptr(this, pos, begin_array_u8_7(values), end_array_u8_7(values))
    }
}

impl SmallVector_u8_232 {
    #[inline]
    pub unsafe fn insert_array_u8_19(this: *mut Self, pos: *mut u8, values: *const array_u8_19) -> *mut u8 {
        Self::insert___wrap_iter_const_u8_ptr(this, pos, begin_array_u8_19(values), end_array_u8_19(values))
    }

    #[inline]
    pub unsafe fn insert_array_u8_7(this: *mut Self, pos: *mut u8, values: *const array_u8_7) -> *mut u8 {
        Self::insert___wrap_iter_const_u8_ptr(this, pos, begin_array_u8_7(values), end_array_u8_7(values))
    }
}

impl SmallVector_u8_255 {
    #[inline]
    pub unsafe fn insert_array_u8_19(this: *mut Self, pos: *mut u8, values: *const array_u8_19) -> *mut u8 {
        Self::insert___wrap_iter_const_u8_ptr(this, pos, begin_array_u8_19(values), end_array_u8_19(values))
    }

    #[inline]
    pub unsafe fn insert_array_u8_7(this: *mut Self, pos: *mut u8, values: *const array_u8_7) -> *mut u8 {
        Self::insert___wrap_iter_const_u8_ptr(this, pos, begin_array_u8_7(values), end_array_u8_7(values))
    }
}

impl SmallVector_u8_402 {
    #[inline]
    pub unsafe fn insert_array_u8_19(this: *mut Self, pos: *mut u8, values: *const array_u8_19) -> *mut u8 {
        Self::insert___wrap_iter_const_u8_ptr(this, pos, begin_array_u8_19(values), end_array_u8_19(values))
    }

    #[inline]
    pub unsafe fn insert_array_u8_7(this: *mut Self, pos: *mut u8, values: *const array_u8_7) -> *mut u8 {
        Self::insert___wrap_iter_const_u8_ptr(this, pos, begin_array_u8_7(values), end_array_u8_7(values))
    }
}

impl SmallVector_u8_652 {
    #[inline]
    pub unsafe fn insert_array_u8_19(this: *mut Self, pos: *mut u8, values: *const array_u8_19) -> *mut u8 {
        Self::insert___wrap_iter_const_u8_ptr(this, pos, begin_array_u8_19(values), end_array_u8_19(values))
    }

    #[inline]
    pub unsafe fn insert_array_u8_7(this: *mut Self, pos: *mut u8, values: *const array_u8_7) -> *mut u8 {
        Self::insert___wrap_iter_const_u8_ptr(this, pos, begin_array_u8_7(values), end_array_u8_7(values))
    }
}

impl SmallVector_NonTrivial_i32_0 {
    #[inline]
    pub unsafe fn insert_initializer_list_NonTrivial_i32(
        this: *mut Self,
        pos: *mut NonTrivial_i32,
        values: initializer_list_NonTrivial_i32,
    ) -> *mut NonTrivial_i32 {
        Self::insert_const_NonTrivial_i32_ptr(
            this,
            pos,
            begin_initializer_list_NonTrivial_i32(values),
            end_initializer_list_NonTrivial_i32(values),
        )
    }
}

impl SmallVector_NonTrivial_i32_10 {
    #[inline]
    pub unsafe fn insert_initializer_list_NonTrivial_i32(
        this: *mut Self,
        pos: *mut NonTrivial_i32,
        values: initializer_list_NonTrivial_i32,
    ) -> *mut NonTrivial_i32 {
        Self::insert_const_NonTrivial_i32_ptr(
            this,
            pos,
            begin_initializer_list_NonTrivial_i32(values),
            end_initializer_list_NonTrivial_i32(values),
        )
    }
}

impl SmallVector_i32_0 {
    #[inline]
    pub unsafe fn erase_i32_ptr(this: *mut Self, erase_start: *mut i32, erase_end: *mut i32) -> *mut i32 {
        let new_end = move__i32_ptr_i32_ptr(erase_end, (*this).end_, erase_start);
        (*this).end_ = new_end;
        erase_start
    }
}

impl SmallVector_i32_10 {
    #[inline]
    pub unsafe fn erase_i32_ptr(this: *mut Self, erase_start: *mut i32, erase_end: *mut i32) -> *mut i32 {
        let new_end = move__i32_ptr_i32_ptr(erase_end, (*this).end_, erase_start);
        (*this).end_ = new_end;
        erase_start
    }
}

impl SmallVector_NonTrivial_i32_0 {
    #[inline]
    pub unsafe fn erase(
        this: *mut Self,
        erase_start: *mut NonTrivial_i32,
        erase_end: *mut NonTrivial_i32,
    ) -> *mut NonTrivial_i32 {
        let new_end = move__49fa(erase_end, (*this).end_, erase_start);
        destroy_NonTrivial_i32_ptr(new_end, (*this).end_);
        (*this).end_ = new_end;
        erase_start
    }
}

impl SmallVector_NonTrivial_i32_10 {
    #[inline]
    pub unsafe fn erase(
        this: *mut Self,
        erase_start: *mut NonTrivial_i32,
        erase_end: *mut NonTrivial_i32,
    ) -> *mut NonTrivial_i32 {
        let new_end = move__49fa(erase_end, (*this).end_, erase_start);
        destroy_NonTrivial_i32_ptr(new_end, (*this).end_);
        (*this).end_ = new_end;
        erase_start
    }
}

impl SmallVector_i32_0 {
    #[inline]
    pub unsafe fn erase(this: *mut Self, pos: *mut i32) -> *mut i32 { Self::erase_i32_ptr(this, pos, pos.add(1)) }
}

impl SmallVector_i32_10 {
    #[inline]
    pub unsafe fn erase(this: *mut Self, pos: *mut i32) -> *mut i32 { Self::erase_i32_ptr(this, pos, pos.add(1)) }
}

impl SmallVector_i32_0 {
    // Resizes the SmallVector to the provided `new_size`. If `new_size` is larger
    // than the current size, the new elements will be default-initialized.
    #[inline]
    pub unsafe fn resize(this: *mut Self, new_size: usize) {
        if new_size > Self::capacity(this) {
            Self::Grow_usize(this, new_size);
        }
        let new_end: *mut i32 = (*this).begin_.add(new_size);
        if new_end > (*this).end_ {}
        (*this).end_ = new_end;
    }
}

impl SmallVector_i32_10 {
    #[inline]
    pub unsafe fn resize(this: *mut Self, new_size: usize) {
        if new_size > Self::capacity(this) {
            Self::Grow_usize(this, new_size);
        }
        let new_end: *mut i32 = (*this).begin_.add(new_size);
        if new_end > (*this).end_ {}
        (*this).end_ = new_end;
    }
}

impl SmallVector_u8_10 {
    #[inline]
    pub unsafe fn resize(this: *mut Self, new_size: usize) {
        if new_size > Self::capacity(this) {
            Self::Grow_usize(this, new_size);
        }
        let new_end: *mut u8 = (*this).begin_.add(new_size);
        if new_end > (*this).end_ {}
        (*this).end_ = new_end;
    }
}

impl SmallVector_u8_16 {
    #[inline]
    pub unsafe fn resize(this: *mut Self, new_size: usize) {
        if new_size > Self::capacity(this) {
            Self::Grow_usize(this, new_size);
        }
        let new_end: *mut u8 = (*this).begin_.add(new_size);
        if new_end > (*this).end_ {}
        (*this).end_ = new_end;
    }
}

impl SmallVector_u8_220 {
    #[inline]
    pub unsafe fn resize(this: *mut Self, new_size: usize) {
        if new_size > Self::capacity(this) {
            Self::Grow_usize(this, new_size);
        }
        let new_end: *mut u8 = (*this).begin_.add(new_size);
        if new_end > (*this).end_ {}
        (*this).end_ = new_end;
    }
}

impl SmallVector_u8_232 {
    #[inline]
    pub unsafe fn resize(this: *mut Self, new_size: usize) {
        if new_size > Self::capacity(this) {
            Self::Grow_usize(this, new_size);
        }
        let new_end: *mut u8 = (*this).begin_.add(new_size);
        if new_end > (*this).end_ {}
        (*this).end_ = new_end;
    }
}

impl SmallVector_u8_255 {
    #[inline]
    pub unsafe fn resize(this: *mut Self, new_size: usize) {
        if new_size > Self::capacity(this) {
            Self::Grow_usize(this, new_size);
        }
        let new_end: *mut u8 = (*this).begin_.add(new_size);
        if new_end > (*this).end_ {}
        (*this).end_ = new_end;
    }
}

impl SmallVector_u8_402 {
    #[inline]
    pub unsafe fn resize(this: *mut Self, new_size: usize) {
        if new_size > Self::capacity(this) {
            Self::Grow_usize(this, new_size);
        }
        let new_end: *mut u8 = (*this).begin_.add(new_size);
        if new_end > (*this).end_ {}
        (*this).end_ = new_end;
    }
}

impl SmallVector_u8_652 {
    #[inline]
    pub unsafe fn resize(this: *mut Self, new_size: usize) {
        if new_size > Self::capacity(this) {
            Self::Grow_usize(this, new_size);
        }
        let new_end: *mut u8 = (*this).begin_.add(new_size);
        if new_end > (*this).end_ {}
        (*this).end_ = new_end;
    }
}

impl SmallVector_e194 {
    #[inline]
    pub unsafe fn resize(this: *mut Self, new_size: usize) {
        if new_size > Self::capacity(this) {
            Self::Grow(this, new_size);
        }
        let new_end: *mut ImplicitLifetimeNonTrivialConstructor = (*this).begin_.add(new_size);
        if new_end > (*this).end_ {
            uninitialized_default_construct_9030((*this).end_, new_end);
        }
        (*this).end_ = new_end;
    }
}

impl SmallVector_e044 {
    #[inline]
    pub unsafe fn resize(this: *mut Self, new_size: usize) {
        if new_size > Self::capacity(this) {
            Self::Grow(this, new_size);
        }
        let new_end: *mut ImplicitLifetimeNonTrivialConstructor = (*this).begin_.add(new_size);
        if new_end > (*this).end_ {
            uninitialized_default_construct_9030((*this).end_, new_end);
        }
        (*this).end_ = new_end;
    }
}

impl SmallVector_NonTrivial_i32_0 {
    #[inline]
    pub unsafe fn resize(this: *mut Self, new_size: usize) {
        if new_size > Self::capacity(this) {
            Self::Grow_usize(this, new_size);
        }
        let new_end: *mut NonTrivial_i32 = (*this).begin_.add(new_size);
        if new_end > (*this).end_ {
            uninitialized_default_construct_NonTrivial_i32_ptr((*this).end_, new_end);
        } else {
            destroy_NonTrivial_i32_ptr(new_end, (*this).end_);
        }
        (*this).end_ = new_end;
    }
}

impl SmallVector_NonTrivial_i32_10 {
    #[inline]
    pub unsafe fn resize(this: *mut Self, new_size: usize) {
        if new_size > Self::capacity(this) {
            Self::Grow_usize(this, new_size);
        }
        let new_end: *mut NonTrivial_i32 = (*this).begin_.add(new_size);
        if new_end > (*this).end_ {
            uninitialized_default_construct_NonTrivial_i32_ptr((*this).end_, new_end);
        } else {
            destroy_NonTrivial_i32_ptr(new_end, (*this).end_);
        }
        (*this).end_ = new_end;
    }
}

impl SmallVector_i32_0 {
    #[inline]
    pub unsafe fn resize_i32_ref(this: *mut Self, new_size: usize, initial_value: *const i32) {
        if new_size > Self::capacity(this) {
            Self::Grow_usize(this, new_size);
        }
        let new_end: *mut i32 = (*this).begin_.add(new_size);
        if new_end > (*this).end_ {
            uninitialized_fill_i32_ptr_i32((*this).end_, new_end, initial_value);
        }
        (*this).end_ = new_end;
    }
}

impl SmallVector_i32_10 {
    #[inline]
    pub unsafe fn resize_i32_ref(this: *mut Self, new_size: usize, initial_value: *const i32) {
        if new_size > Self::capacity(this) {
            Self::Grow_usize(this, new_size);
        }
        let new_end: *mut i32 = (*this).begin_.add(new_size);
        if new_end > (*this).end_ {
            uninitialized_fill_i32_ptr_i32((*this).end_, new_end, initial_value);
        }
        (*this).end_ = new_end;
    }
}

impl SmallVector_NonTrivial_i32_0 {
    #[inline]
    pub unsafe fn resize_NonTrivial_i32_ref(this: *mut Self, new_size: usize, initial_value: *const NonTrivial_i32) {
        if new_size > Self::capacity(this) {
            Self::Grow_usize(this, new_size);
        }
        let new_end: *mut NonTrivial_i32 = (*this).begin_.add(new_size);
        if new_end > (*this).end_ {
            uninitialized_fill_2e3e((*this).end_, new_end, initial_value);
        } else {
            destroy_NonTrivial_i32_ptr(new_end, (*this).end_);
        }
        (*this).end_ = new_end;
    }
}

impl SmallVector_NonTrivial_i32_10 {
    #[inline]
    pub unsafe fn resize_NonTrivial_i32_ref(this: *mut Self, new_size: usize, initial_value: *const NonTrivial_i32) {
        if new_size > Self::capacity(this) {
            Self::Grow_usize(this, new_size);
        }
        let new_end: *mut NonTrivial_i32 = (*this).begin_.add(new_size);
        if new_end > (*this).end_ {
            uninitialized_fill_2e3e((*this).end_, new_end, initial_value);
        } else {
            destroy_NonTrivial_i32_ptr(new_end, (*this).end_);
        }
        (*this).end_ = new_end;
    }
}

impl SmallVector_i32_0 {
    #[inline]
    pub unsafe fn reserve(this: *mut Self, new_capacity: usize) {
        if new_capacity > Self::capacity(this) {
            Self::Grow_usize(this, new_capacity);
        }
    }
}

impl SmallVector_i32_10 {
    #[inline]
    pub unsafe fn reserve(this: *mut Self, new_capacity: usize) {
        if new_capacity > Self::capacity(this) {
            Self::Grow_usize(this, new_capacity);
        }
    }
}

impl SmallVector_NonTrivial_i32_0 {
    #[inline]
    pub unsafe fn reserve(this: *mut Self, new_capacity: usize) {
        if new_capacity > Self::capacity(this) {
            Self::Grow_usize(this, new_capacity);
        }
    }
}

impl SmallVector_NonTrivial_i32_10 {
    #[inline]
    pub unsafe fn reserve(this: *mut Self, new_capacity: usize) {
        if new_capacity > Self::capacity(this) {
            Self::Grow_usize(this, new_capacity);
        }
    }
}

impl base_SmallVector_LeafNode_ptr_64_b6966 {
    #[inline]
    pub unsafe fn reserve(this: *mut Self, new_capacity: usize) {
        if new_capacity > Self::capacity(this) {
            Self::Grow_usize(this, new_capacity);
        }
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_d8f32 {
    #[inline]
    pub unsafe fn reserve(this: *mut Self, new_capacity: usize) {
        if new_capacity > Self::capacity(this) {
            Self::Grow_usize(this, new_capacity);
        }
    }
}

impl base_SmallVector_LeafNode_ptr_64_24642 {
    #[inline]
    pub unsafe fn reserve(this: *mut Self, new_capacity: usize) {
        if new_capacity > Self::capacity(this) {
            Self::Grow_usize(this, new_capacity);
        }
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_eb64c {
    #[inline]
    pub unsafe fn reserve(this: *mut Self, new_capacity: usize) {
        if new_capacity > Self::capacity(this) {
            Self::Grow_usize(this, new_capacity);
        }
    }
}

impl base_SmallVector_LeafNode_ptr_64_3618c {
    #[inline]
    pub unsafe fn reserve(this: *mut Self, new_capacity: usize) {
        if new_capacity > Self::capacity(this) {
            Self::Grow_usize(this, new_capacity);
        }
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_05fec {
    #[inline]
    pub unsafe fn reserve(this: *mut Self, new_capacity: usize) {
        if new_capacity > Self::capacity(this) {
            Self::Grow_usize(this, new_capacity);
        }
    }
}

impl base_SmallVector_LeafNode_ptr_64_b2964 {
    #[inline]
    pub unsafe fn reserve(this: *mut Self, new_capacity: usize) {
        if new_capacity > Self::capacity(this) {
            Self::Grow_usize(this, new_capacity);
        }
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_2ee1f {
    #[inline]
    pub unsafe fn reserve(this: *mut Self, new_capacity: usize) {
        if new_capacity > Self::capacity(this) {
            Self::Grow_usize(this, new_capacity);
        }
    }
}

impl base_SmallVector_LeafNode_ptr_64_e3e59 {
    #[inline]
    pub unsafe fn reserve(this: *mut Self, new_capacity: usize) {
        if new_capacity > Self::capacity(this) {
            Self::Grow_usize(this, new_capacity);
        }
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_f4281 {
    #[inline]
    pub unsafe fn reserve(this: *mut Self, new_capacity: usize) {
        if new_capacity > Self::capacity(this) {
            Self::Grow_usize(this, new_capacity);
        }
    }
}

impl SmallVector_i32_0 {
    // Clear without reverting back to inline storage.
    #[inline]
    pub unsafe fn clear(this: *mut Self) { (*this).end_ = (*this).begin_; }
}

impl SmallVector_i32_10 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) { (*this).end_ = (*this).begin_; }
}

impl SmallVector_NonTrivial_i32_0 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        destroy_NonTrivial_i32_ptr((*this).begin_, (*this).end_);
        (*this).end_ = (*this).begin_;
    }
}

impl SmallVector_NonTrivial_i32_10 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        destroy_NonTrivial_i32_ptr((*this).begin_, (*this).end_);
        (*this).end_ = (*this).begin_;
    }
}

impl SmallVector_i32_0 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_i32_10 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_u8_10 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_u8_16 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_u8_220 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_u8_232 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_u8_255 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_u8_402 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_u8_652 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_NonTrivial_i32_0 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_NonTrivial_i32_10 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_cae6 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_DirectHandleUnchecked_String__10 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_Float32_5 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_Float32_9 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_RegisterRepresentation_9 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl base_SmallVector_LeafNode_ptr_64_b6966 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl base_SmallVector_TreeNodeBase_ptr_64_d8f32 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl base_SmallVector_LeafNode_ptr_64_24642 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl base_SmallVector_TreeNodeBase_ptr_64_eb64c {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl base_SmallVector_LeafNode_ptr_64_3618c {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl base_SmallVector_TreeNodeBase_ptr_64_05fec {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl base_SmallVector_LeafNode_ptr_64_b2964 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl base_SmallVector_TreeNodeBase_ptr_64_2ee1f {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl base_SmallVector_LeafNode_ptr_64_e3e59 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl base_SmallVector_TreeNodeBase_ptr_64_f4281 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_GenericKind_8 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self) { Self::Grow_usize(this, 0); }
}

impl SmallVector_i32_0 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_i32(this: *mut Self, args: *mut i32) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut i32, *args);
    }
}

impl SmallVector_i32_10 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_i32(this: *mut Self, args: *mut i32) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut i32, *args);
    }
}

impl SmallVector_u8_10 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_u8(this: *mut Self, args: *mut u8) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut u8, *args);
    }
}

impl SmallVector_u8_16 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_u8(this: *mut Self, args: *mut u8) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut u8, *args);
    }
}

impl SmallVector_u8_220 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_u8(this: *mut Self, args: *mut u8) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut u8, *args);
    }
}

impl SmallVector_u8_232 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_u8(this: *mut Self, args: *mut u8) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut u8, *args);
    }
}

impl SmallVector_u8_255 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_u8(this: *mut Self, args: *mut u8) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut u8, *args);
    }
}

impl SmallVector_u8_402 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_u8(this: *mut Self, args: *mut u8) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut u8, *args);
    }
}

impl SmallVector_u8_652 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_u8(this: *mut Self, args: *mut u8) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut u8, *args);
    }
}

impl SmallVector_NonTrivial_i32_0 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_i32(this: *mut Self, args: *mut i32) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut NonTrivial_i32, NonTrivial_i32::new_i32_ref(*args));
    }

    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_NonTrivial_i32(this: *mut Self, args: *mut NonTrivial_i32) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut NonTrivial_i32, NonTrivial_i32::local_new_NonTrivial_i32_ref_3a5f8(args));
    }
}

impl SmallVector_NonTrivial_i32_10 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_i32(this: *mut Self, args: *mut i32) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut NonTrivial_i32, NonTrivial_i32::new_i32_ref(*args));
    }

    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_NonTrivial_i32(this: *mut Self, args: *mut NonTrivial_i32) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut NonTrivial_i32, NonTrivial_i32::local_new_NonTrivial_i32_ref_3a5f8(args));
    }
}

impl SmallVector_cae6 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_DirectHandleUnchecked_HeapNumber(
        this: *mut Self,
        args: *mut DirectHandleUnchecked_HeapNumber,
    ) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut DirectHandleUnchecked_HeapNumber, *args);
    }
}

impl SmallVector_DirectHandleUnchecked_String__10 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_DirectHandleUnchecked_String_(
        this: *mut Self,
        args: *mut DirectHandleUnchecked_String_,
    ) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut DirectHandleUnchecked_String_, *args);
    }
}

impl SmallVector_Float32_5 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_Float32(this: *mut Self, args: *mut Float32) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut Float32, *args);
    }
}

impl SmallVector_Float32_9 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_Float32(this: *mut Self, args: *mut Float32) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut Float32, *args);
    }
}

impl SmallVector_RegisterRepresentation_9 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_RegisterRepresentation(this: *mut Self, args: *mut RegisterRepresentation) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut RegisterRepresentation, *args);
    }
}

impl base_SmallVector_LeafNode_ptr_64_b6966 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_LeafNode_ptr(this: *mut Self, args: *mut *mut KnaMap_i32_i32_4_LeafNode) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut *mut KnaMap_i32_i32_4_LeafNode, *args);
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_d8f32 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_TreeNodeBase_ptr(
        this: *mut Self,
        args: *mut *mut KnaMap_i32_i32_4_TreeNodeBase,
    ) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut *mut KnaMap_i32_i32_4_TreeNodeBase, *args);
    }
}

impl base_SmallVector_LeafNode_ptr_64_24642 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_LeafNode_ptr(this: *mut Self, args: *mut *mut KnaMap_i32_i32_LeafNode) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut *mut KnaMap_i32_i32_LeafNode, *args);
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_eb64c {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_TreeNodeBase_ptr(
        this: *mut Self,
        args: *mut *mut KnaMap_i32_i32_TreeNodeBase,
    ) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut *mut KnaMap_i32_i32_TreeNodeBase, *args);
    }
}

impl base_SmallVector_LeafNode_ptr_64_3618c {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_LeafNode_ptr(
        this: *mut Self,
        args: *mut *mut KnaMap_i32_MockNodeInfo_4_LeafNode,
    ) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut *mut KnaMap_i32_MockNodeInfo_4_LeafNode, *args);
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_05fec {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_TreeNodeBase_ptr(
        this: *mut Self,
        args: *mut *mut KnaMap_i32_MockNodeInfo_4_TreeNodeBase,
    ) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut *mut KnaMap_i32_MockNodeInfo_4_TreeNodeBase, *args);
    }
}

impl base_SmallVector_LeafNode_ptr_64_b2964 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_LeafNode_ptr(
        this: *mut Self,
        args: *mut *mut KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode,
    ) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut *mut KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode, *args);
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_2ee1f {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_TreeNodeBase_ptr(
        this: *mut Self,
        args: *mut *mut KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase,
    ) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut *mut KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase, *args);
    }
}

impl base_SmallVector_LeafNode_ptr_64_e3e59 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_LeafNode_ptr(
        this: *mut Self,
        args: *mut *mut KnaMap_u32_MockAvailableExpression_4_LeafNode,
    ) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut *mut KnaMap_u32_MockAvailableExpression_4_LeafNode, *args);
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_f4281 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_TreeNodeBase_ptr(
        this: *mut Self,
        args: *mut *mut KnaMap_u32_MockAvailableExpression_4_TreeNodeBase,
    ) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut *mut KnaMap_u32_MockAvailableExpression_4_TreeNodeBase, *args);
    }
}

impl SmallVector_GenericKind_8 {
    #[inline(always)]
    pub unsafe fn emplace_back_unchecked_GenericKind(this: *mut Self, args: *mut GenericKind) {
        let storage = (*this).end_ as *mut rt::c_void;
        (*this).end_ = (*this).end_.add(1);
        rt::new_at(storage as *mut GenericKind, *args);
    }
}

impl SmallVector_i32_0 {
    #[inline(never)]
    pub unsafe fn grow_and_emplace_back_i32(this: *mut Self, args: *mut i32) {
        Self::Grow(this);
        Self::emplace_back_unchecked_i32(this, args);
    }
}

impl SmallVector_i32_10 {
    #[inline(never)]
    pub unsafe fn grow_and_emplace_back_i32(this: *mut Self, args: *mut i32) {
        Self::Grow(this);
        Self::emplace_back_unchecked_i32(this, args);
    }
}

impl SmallVector_NonTrivial_i32_0 {
    #[inline(never)]
    pub unsafe fn grow_and_emplace_back_i32(this: *mut Self, args: *mut i32) {
        Self::Grow(this);
        Self::emplace_back_unchecked_i32(this, args);
    }
}

impl SmallVector_NonTrivial_i32_10 {
    #[inline(never)]
    pub unsafe fn grow_and_emplace_back_i32(this: *mut Self, args: *mut i32) {
        Self::Grow(this);
        Self::emplace_back_unchecked_i32(this, args);
    }
}

impl SmallVector_i32_0 {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: i32) {
        Self::Grow(this);
        Self::emplace_back_unchecked_i32(this, &raw mut x);
    }
}

impl SmallVector_i32_10 {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: i32) {
        Self::Grow(this);
        Self::emplace_back_unchecked_i32(this, &raw mut x);
    }
}

impl SmallVector_u8_10 {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: u8) {
        Self::Grow(this);
        Self::emplace_back_unchecked_u8(this, &raw mut x);
    }
}

impl SmallVector_u8_16 {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: u8) {
        Self::Grow(this);
        Self::emplace_back_unchecked_u8(this, &raw mut x);
    }
}

impl SmallVector_u8_220 {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: u8) {
        Self::Grow(this);
        Self::emplace_back_unchecked_u8(this, &raw mut x);
    }
}

impl SmallVector_u8_232 {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: u8) {
        Self::Grow(this);
        Self::emplace_back_unchecked_u8(this, &raw mut x);
    }
}

impl SmallVector_u8_255 {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: u8) {
        Self::Grow(this);
        Self::emplace_back_unchecked_u8(this, &raw mut x);
    }
}

impl SmallVector_u8_402 {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: u8) {
        Self::Grow(this);
        Self::emplace_back_unchecked_u8(this, &raw mut x);
    }
}

impl SmallVector_u8_652 {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: u8) {
        Self::Grow(this);
        Self::emplace_back_unchecked_u8(this, &raw mut x);
    }
}

impl SmallVector_NonTrivial_i32_0 {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, x: *mut NonTrivial_i32) {
        Self::Grow(this);
        Self::emplace_back_unchecked_NonTrivial_i32(this, x);
    }
}

impl SmallVector_NonTrivial_i32_10 {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, x: *mut NonTrivial_i32) {
        Self::Grow(this);
        Self::emplace_back_unchecked_NonTrivial_i32(this, x);
    }
}

impl SmallVector_cae6 {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: DirectHandleUnchecked_HeapNumber) {
        Self::Grow(this);
        Self::emplace_back_unchecked_DirectHandleUnchecked_HeapNumber(this, &raw mut x);
    }
}

impl SmallVector_DirectHandleUnchecked_String__10 {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: DirectHandleUnchecked_String_) {
        Self::Grow(this);
        Self::emplace_back_unchecked_DirectHandleUnchecked_String_(this, &raw mut x);
    }
}

impl SmallVector_Float32_5 {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: Float32) {
        Self::Grow(this);
        Self::emplace_back_unchecked_Float32(this, &raw mut x);
    }
}

impl SmallVector_Float32_9 {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: Float32) {
        Self::Grow(this);
        Self::emplace_back_unchecked_Float32(this, &raw mut x);
    }
}

impl SmallVector_RegisterRepresentation_9 {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: RegisterRepresentation) {
        Self::Grow(this);
        Self::emplace_back_unchecked_RegisterRepresentation(this, &raw mut x);
    }
}

impl base_SmallVector_LeafNode_ptr_64_b6966 {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: *mut KnaMap_i32_i32_4_LeafNode) {
        Self::Grow(this);
        Self::emplace_back_unchecked_LeafNode_ptr(this, &raw mut x);
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_d8f32 {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: *mut KnaMap_i32_i32_4_TreeNodeBase) {
        Self::Grow(this);
        Self::emplace_back_unchecked_TreeNodeBase_ptr(this, &raw mut x);
    }
}

impl base_SmallVector_LeafNode_ptr_64_24642 {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: *mut KnaMap_i32_i32_LeafNode) {
        Self::Grow(this);
        Self::emplace_back_unchecked_LeafNode_ptr(this, &raw mut x);
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_eb64c {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: *mut KnaMap_i32_i32_TreeNodeBase) {
        Self::Grow(this);
        Self::emplace_back_unchecked_TreeNodeBase_ptr(this, &raw mut x);
    }
}

impl base_SmallVector_LeafNode_ptr_64_3618c {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: *mut KnaMap_i32_MockNodeInfo_4_LeafNode) {
        Self::Grow(this);
        Self::emplace_back_unchecked_LeafNode_ptr(this, &raw mut x);
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_05fec {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: *mut KnaMap_i32_MockNodeInfo_4_TreeNodeBase) {
        Self::Grow(this);
        Self::emplace_back_unchecked_TreeNodeBase_ptr(this, &raw mut x);
    }
}

impl base_SmallVector_LeafNode_ptr_64_b2964 {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: *mut KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode) {
        Self::Grow(this);
        Self::emplace_back_unchecked_LeafNode_ptr(this, &raw mut x);
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_2ee1f {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: *mut KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase) {
        Self::Grow(this);
        Self::emplace_back_unchecked_TreeNodeBase_ptr(this, &raw mut x);
    }
}

impl base_SmallVector_LeafNode_ptr_64_e3e59 {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: *mut KnaMap_u32_MockAvailableExpression_4_LeafNode) {
        Self::Grow(this);
        Self::emplace_back_unchecked_LeafNode_ptr(this, &raw mut x);
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_f4281 {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: *mut KnaMap_u32_MockAvailableExpression_4_TreeNodeBase) {
        Self::Grow(this);
        Self::emplace_back_unchecked_TreeNodeBase_ptr(this, &raw mut x);
    }
}

impl SmallVector_GenericKind_8 {
    #[inline(never)]
    pub unsafe fn grow_and_push_back(this: *mut Self, mut x: GenericKind) {
        Self::Grow(this);
        Self::emplace_back_unchecked_GenericKind(this, &raw mut x);
    }
}

impl SmallVector_i32_0 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_i32_ptr_i32_ptr((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_i32_10 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_i32_ptr_i32_ptr((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_u8_10 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_u8_ptr_u8_ptr((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_u8_16 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_u8_ptr_u8_ptr((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_u8_220 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_u8_ptr_u8_ptr((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_u8_232 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_u8_ptr_u8_ptr((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_u8_255 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_u8_ptr_u8_ptr((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_u8_402 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_u8_ptr_u8_ptr((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_u8_652 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_u8_ptr_u8_ptr((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_e194 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_dde2((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_e044 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_dde2((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_NonTrivial_i32_0 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_f2a0((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_NonTrivial_i32_10 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_f2a0((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_cae6 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_f542((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_DirectHandleUnchecked_String__10 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_e4cf((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_Float32_5 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_Float32_ptr_Float32_ptr((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_Float32_9 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_Float32_ptr_Float32_ptr((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_RegisterRepresentation_1 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_1cfd((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_RegisterRepresentation_3 {
    #[inline(never)]
    pub unsafe fn Grow(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_1cfd((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_RegisterRepresentation_9 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_1cfd((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl base_SmallVector_LeafNode_ptr_64_b6966 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_LeafNode_ptr_ptr_cb5e((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_d8f32 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_a745((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl base_SmallVector_LeafNode_ptr_64_24642 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_LeafNode_ptr_ptr_70a6((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_eb64c {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_63e8((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl base_SmallVector_LeafNode_ptr_64_3618c {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_LeafNode_ptr_ptr_b716((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_05fec {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_a98b((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl base_SmallVector_LeafNode_ptr_64_b2964 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_LeafNode_ptr_ptr_0642((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_2ee1f {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_3812((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl base_SmallVector_LeafNode_ptr_64_e3e59 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_LeafNode_ptr_ptr_b98c((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_f4281 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_c5cb((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_GenericKind_8 {
    #[inline(never)]
    pub unsafe fn Grow_usize(this: *mut Self, min_capacity: usize) {
        let in_use = rt::ptr_diff((*this).end_, (*this).begin_) as usize;
        let new_capacity = bit_ceil_usize(min_capacity.max(2usize.wrapping_mul(Self::capacity(this))));
        let new_storage = Self::AllocateDynamicStorage(this, new_capacity);
        if new_storage.is_null() {
            FatalOOM(oom_type::kProcess, c"base::SmallVector::Grow".as_ptr());
        }
        uninitialized_move_GenericKind_ptr_GenericKind_ptr((*this).begin_, (*this).end_, new_storage);
        Self::FreeStorage(this);
        (*this).begin_ = new_storage;
        (*this).end_ = new_storage.add(in_use);
        (*this).end_of_storage_ = new_storage.add(new_capacity);
    }
}

impl SmallVector_i32_0 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut i32 {
        allocator_i32::allocate(this as *mut allocator_i32, number_of_elements)
    }
}

impl SmallVector_i32_10 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut i32 {
        allocator_i32::allocate(this as *mut allocator_i32, number_of_elements)
    }
}

impl SmallVector_u8_10 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut u8 {
        allocator_u8::allocate(this as *mut allocator_u8, number_of_elements)
    }
}

impl SmallVector_u8_16 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut u8 {
        allocator_u8::allocate(this as *mut allocator_u8, number_of_elements)
    }
}

impl SmallVector_u8_220 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut u8 {
        allocator_u8::allocate(this as *mut allocator_u8, number_of_elements)
    }
}

impl SmallVector_u8_232 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut u8 {
        allocator_u8::allocate(this as *mut allocator_u8, number_of_elements)
    }
}

impl SmallVector_u8_255 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut u8 {
        allocator_u8::allocate(this as *mut allocator_u8, number_of_elements)
    }
}

impl SmallVector_u8_402 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut u8 {
        allocator_u8::allocate(this as *mut allocator_u8, number_of_elements)
    }
}

impl SmallVector_u8_652 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut u8 {
        allocator_u8::allocate(this as *mut allocator_u8, number_of_elements)
    }
}

impl SmallVector_e194 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(
        this: *mut Self,
        number_of_elements: usize,
    ) -> *mut ImplicitLifetimeNonTrivialConstructor {
        allocator_7622::allocate(this as *mut allocator_7622, number_of_elements)
    }
}

impl SmallVector_e044 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(
        this: *mut Self,
        number_of_elements: usize,
    ) -> *mut ImplicitLifetimeNonTrivialConstructor {
        allocator_7622::allocate(this as *mut allocator_7622, number_of_elements)
    }
}

impl SmallVector_NonTrivial_i32_0 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut NonTrivial_i32 {
        allocator_NonTrivial_i32::allocate(this as *mut allocator_NonTrivial_i32, number_of_elements)
    }
}

impl SmallVector_NonTrivial_i32_10 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut NonTrivial_i32 {
        allocator_NonTrivial_i32::allocate(this as *mut allocator_NonTrivial_i32, number_of_elements)
    }
}

impl SmallVector_cae6 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(
        this: *mut Self,
        number_of_elements: usize,
    ) -> *mut DirectHandleUnchecked_HeapNumber {
        allocator_DirectHandleUnchecked_HeapNumber::allocate(
            this as *mut allocator_DirectHandleUnchecked_HeapNumber,
            number_of_elements,
        )
    }
}

impl SmallVector_DirectHandleUnchecked_String__10 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(
        this: *mut Self,
        number_of_elements: usize,
    ) -> *mut DirectHandleUnchecked_String_ {
        allocator_DirectHandleUnchecked_String_::allocate(
            this as *mut allocator_DirectHandleUnchecked_String_,
            number_of_elements,
        )
    }
}

impl SmallVector_Float32_5 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut Float32 {
        allocator_Float32::allocate(this as *mut allocator_Float32, number_of_elements)
    }
}

impl SmallVector_Float32_9 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut Float32 {
        allocator_Float32::allocate(this as *mut allocator_Float32, number_of_elements)
    }
}

impl SmallVector_RegisterRepresentation_1 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut RegisterRepresentation {
        allocator_RegisterRepresentation::allocate(this as *mut allocator_RegisterRepresentation, number_of_elements)
    }
}

impl SmallVector_RegisterRepresentation_3 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut RegisterRepresentation {
        allocator_RegisterRepresentation::allocate(this as *mut allocator_RegisterRepresentation, number_of_elements)
    }
}

impl SmallVector_RegisterRepresentation_9 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut RegisterRepresentation {
        allocator_RegisterRepresentation::allocate(this as *mut allocator_RegisterRepresentation, number_of_elements)
    }
}

impl base_SmallVector_LeafNode_ptr_64_b6966 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(
        this: *mut Self,
        number_of_elements: usize,
    ) -> *mut *mut KnaMap_i32_i32_4_LeafNode {
        __Cr_allocator_LeafNode_ptr_e0ec2::allocate(this as *mut __Cr_allocator_LeafNode_ptr_e0ec2, number_of_elements)
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_d8f32 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(
        this: *mut Self,
        number_of_elements: usize,
    ) -> *mut *mut KnaMap_i32_i32_4_TreeNodeBase {
        __Cr_allocator_TreeNodeBase_ptr_84652::allocate(
            this as *mut __Cr_allocator_TreeNodeBase_ptr_84652,
            number_of_elements,
        )
    }
}

impl base_SmallVector_LeafNode_ptr_64_24642 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(
        this: *mut Self,
        number_of_elements: usize,
    ) -> *mut *mut KnaMap_i32_i32_LeafNode {
        __Cr_allocator_LeafNode_ptr_d6e66::allocate(this as *mut __Cr_allocator_LeafNode_ptr_d6e66, number_of_elements)
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_eb64c {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(
        this: *mut Self,
        number_of_elements: usize,
    ) -> *mut *mut KnaMap_i32_i32_TreeNodeBase {
        __Cr_allocator_TreeNodeBase_ptr_220a8::allocate(
            this as *mut __Cr_allocator_TreeNodeBase_ptr_220a8,
            number_of_elements,
        )
    }
}

impl base_SmallVector_LeafNode_ptr_64_3618c {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(
        this: *mut Self,
        number_of_elements: usize,
    ) -> *mut *mut KnaMap_i32_MockNodeInfo_4_LeafNode {
        __Cr_allocator_LeafNode_ptr_24e06::allocate(this as *mut __Cr_allocator_LeafNode_ptr_24e06, number_of_elements)
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_05fec {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(
        this: *mut Self,
        number_of_elements: usize,
    ) -> *mut *mut KnaMap_i32_MockNodeInfo_4_TreeNodeBase {
        __Cr_allocator_TreeNodeBase_ptr_832df::allocate(
            this as *mut __Cr_allocator_TreeNodeBase_ptr_832df,
            number_of_elements,
        )
    }
}

impl base_SmallVector_LeafNode_ptr_64_b2964 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(
        this: *mut Self,
        number_of_elements: usize,
    ) -> *mut *mut KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode {
        __Cr_allocator_LeafNode_ptr_44096::allocate(this as *mut __Cr_allocator_LeafNode_ptr_44096, number_of_elements)
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_2ee1f {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(
        this: *mut Self,
        number_of_elements: usize,
    ) -> *mut *mut KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase {
        __Cr_allocator_TreeNodeBase_ptr_7697b::allocate(
            this as *mut __Cr_allocator_TreeNodeBase_ptr_7697b,
            number_of_elements,
        )
    }
}

impl base_SmallVector_LeafNode_ptr_64_e3e59 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(
        this: *mut Self,
        number_of_elements: usize,
    ) -> *mut *mut KnaMap_u32_MockAvailableExpression_4_LeafNode {
        __Cr_allocator_LeafNode_ptr_30386::allocate(this as *mut __Cr_allocator_LeafNode_ptr_30386, number_of_elements)
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_f4281 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(
        this: *mut Self,
        number_of_elements: usize,
    ) -> *mut *mut KnaMap_u32_MockAvailableExpression_4_TreeNodeBase {
        __Cr_allocator_TreeNodeBase_ptr_0f807::allocate(
            this as *mut __Cr_allocator_TreeNodeBase_ptr_0f807,
            number_of_elements,
        )
    }
}

impl SmallVector_GenericKind_8 {
    #[inline]
    pub unsafe fn AllocateDynamicStorage(this: *mut Self, number_of_elements: usize) -> *mut GenericKind {
        allocator_GenericKind::allocate(this as *mut allocator_GenericKind, number_of_elements)
    }
}

impl SmallVector_i32_0 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_i32_10 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_u8_10 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_u8_16 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_u8_220 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_u8_232 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_u8_255 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_u8_402 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_u8_652 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_e194 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_e044 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_NonTrivial_i32_0 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) || !Self::empty(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_NonTrivial_i32_10 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) || !Self::empty(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_cae6 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_DirectHandleUnchecked_String__10 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_Float32_5 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_Float32_9 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_RegisterRepresentation_1 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_RegisterRepresentation_3 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_RegisterRepresentation_9 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl base_SmallVector_LeafNode_ptr_64_b6966 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_d8f32 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl base_SmallVector_LeafNode_ptr_64_24642 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_eb64c {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl base_SmallVector_LeafNode_ptr_64_3618c {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_05fec {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl base_SmallVector_LeafNode_ptr_64_b2964 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_2ee1f {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl base_SmallVector_LeafNode_ptr_64_e3e59 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_f4281 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_GenericKind_8 {
    #[inline(always)]
    pub unsafe fn FreeStorage(this: *mut Self) {
        if Self::is_big(this) {
            Self::FreeStorageSlow(this);
        }
    }
}

impl SmallVector_i32_0 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_i32::deallocate(
                this as *mut allocator_i32,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_i32_10 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_i32::deallocate(
                this as *mut allocator_i32,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_u8_10 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_u8::deallocate(
                this as *mut allocator_u8,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_u8_16 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_u8::deallocate(
                this as *mut allocator_u8,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_u8_220 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_u8::deallocate(
                this as *mut allocator_u8,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_u8_232 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_u8::deallocate(
                this as *mut allocator_u8,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_u8_255 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_u8::deallocate(
                this as *mut allocator_u8,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_u8_402 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_u8::deallocate(
                this as *mut allocator_u8,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_u8_652 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_u8::deallocate(
                this as *mut allocator_u8,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_e194 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_7622::deallocate(
                this as *mut allocator_7622,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_e044 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_7622::deallocate(
                this as *mut allocator_7622,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_NonTrivial_i32_0 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        destroy_NonTrivial_i32_ptr((*this).begin_, (*this).end_);
        if Self::is_big(this) {
            allocator_NonTrivial_i32::deallocate(
                this as *mut allocator_NonTrivial_i32,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_NonTrivial_i32_10 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        destroy_NonTrivial_i32_ptr((*this).begin_, (*this).end_);
        if Self::is_big(this) {
            allocator_NonTrivial_i32::deallocate(
                this as *mut allocator_NonTrivial_i32,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_cae6 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_DirectHandleUnchecked_HeapNumber::deallocate(
                this as *mut allocator_DirectHandleUnchecked_HeapNumber,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_DirectHandleUnchecked_String__10 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_DirectHandleUnchecked_String_::deallocate(
                this as *mut allocator_DirectHandleUnchecked_String_,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_Float32_5 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_Float32::deallocate(
                this as *mut allocator_Float32,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_Float32_9 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_Float32::deallocate(
                this as *mut allocator_Float32,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_RegisterRepresentation_1 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_RegisterRepresentation::deallocate(
                this as *mut allocator_RegisterRepresentation,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_RegisterRepresentation_3 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_RegisterRepresentation::deallocate(
                this as *mut allocator_RegisterRepresentation,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_RegisterRepresentation_9 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_RegisterRepresentation::deallocate(
                this as *mut allocator_RegisterRepresentation,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl base_SmallVector_LeafNode_ptr_64_b6966 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            __Cr_allocator_LeafNode_ptr_e0ec2::deallocate(
                this as *mut __Cr_allocator_LeafNode_ptr_e0ec2,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_d8f32 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            __Cr_allocator_TreeNodeBase_ptr_84652::deallocate(
                this as *mut __Cr_allocator_TreeNodeBase_ptr_84652,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl base_SmallVector_LeafNode_ptr_64_24642 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            __Cr_allocator_LeafNode_ptr_d6e66::deallocate(
                this as *mut __Cr_allocator_LeafNode_ptr_d6e66,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_eb64c {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            __Cr_allocator_TreeNodeBase_ptr_220a8::deallocate(
                this as *mut __Cr_allocator_TreeNodeBase_ptr_220a8,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl base_SmallVector_LeafNode_ptr_64_3618c {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            __Cr_allocator_LeafNode_ptr_24e06::deallocate(
                this as *mut __Cr_allocator_LeafNode_ptr_24e06,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_05fec {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            __Cr_allocator_TreeNodeBase_ptr_832df::deallocate(
                this as *mut __Cr_allocator_TreeNodeBase_ptr_832df,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl base_SmallVector_LeafNode_ptr_64_b2964 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            __Cr_allocator_LeafNode_ptr_44096::deallocate(
                this as *mut __Cr_allocator_LeafNode_ptr_44096,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_2ee1f {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            __Cr_allocator_TreeNodeBase_ptr_7697b::deallocate(
                this as *mut __Cr_allocator_TreeNodeBase_ptr_7697b,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl base_SmallVector_LeafNode_ptr_64_e3e59 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            __Cr_allocator_LeafNode_ptr_30386::deallocate(
                this as *mut __Cr_allocator_LeafNode_ptr_30386,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_f4281 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            __Cr_allocator_TreeNodeBase_ptr_0f807::deallocate(
                this as *mut __Cr_allocator_TreeNodeBase_ptr_0f807,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_GenericKind_8 {
    #[inline(never)]
    pub unsafe fn FreeStorageSlow(this: *mut Self) {
        if Self::is_big(this) {
            allocator_GenericKind::deallocate(
                this as *mut allocator_GenericKind,
                (*this).begin_,
                rt::ptr_diff((*this).end_of_storage_, (*this).begin_) as usize,
            );
        }
    }
}

impl SmallVector_i32_0 {
    // Clear and go back to inline storage. Dynamic storage is *not* freed. For
    // internal use only.
    #[inline]
    pub unsafe fn reset_to_inline_storage(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_i32_10 {
    #[inline]
    pub unsafe fn reset_to_inline_storage(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_NonTrivial_i32_0 {
    #[inline]
    pub unsafe fn reset_to_inline_storage(this: *mut Self) {
        if !Self::is_big(this) {
            destroy_NonTrivial_i32_ptr((*this).begin_, (*this).end_);
        }
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_NonTrivial_i32_10 {
    #[inline]
    pub unsafe fn reset_to_inline_storage(this: *mut Self) {
        if !Self::is_big(this) {
            destroy_NonTrivial_i32_ptr((*this).begin_, (*this).end_);
        }
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_d8f32 {
    #[inline]
    pub unsafe fn reset_to_inline_storage(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_eb64c {
    #[inline]
    pub unsafe fn reset_to_inline_storage(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_05fec {
    #[inline]
    pub unsafe fn reset_to_inline_storage(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_2ee1f {
    #[inline]
    pub unsafe fn reset_to_inline_storage(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_f4281 {
    #[inline]
    pub unsafe fn reset_to_inline_storage(this: *mut Self) {
        (*this).begin_ = Self::inline_storage_begin(this);
        (*this).end_ = (*this).begin_;
        (*this).end_of_storage_ = (*this).begin_.add(Self::kInlineSize);
    }
}

impl SmallVector_i32_0 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const i32 != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_i32_10 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const i32 != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_u8_10 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const u8 != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_u8_16 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const u8 != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_u8_220 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const u8 != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_u8_232 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const u8 != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_u8_255 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const u8 != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_u8_402 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const u8 != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_u8_652 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const u8 != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_e194 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const ImplicitLifetimeNonTrivialConstructor != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_e044 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const ImplicitLifetimeNonTrivialConstructor != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_NonTrivial_i32_0 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const NonTrivial_i32 != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_NonTrivial_i32_10 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const NonTrivial_i32 != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_cae6 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const DirectHandleUnchecked_HeapNumber != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_DirectHandleUnchecked_String__10 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const DirectHandleUnchecked_String_ != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_Float32_5 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const Float32 != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_Float32_9 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const Float32 != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_RegisterRepresentation_1 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const RegisterRepresentation != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_RegisterRepresentation_3 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const RegisterRepresentation != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_RegisterRepresentation_9 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const RegisterRepresentation != Self::inline_storage_begin_const(this)
    }
}

impl base_SmallVector_LeafNode_ptr_64_b6966 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const *mut KnaMap_i32_i32_4_LeafNode != Self::inline_storage_begin_const(this)
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_d8f32 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const *mut KnaMap_i32_i32_4_TreeNodeBase != Self::inline_storage_begin_const(this)
    }
}

impl base_SmallVector_LeafNode_ptr_64_24642 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const *mut KnaMap_i32_i32_LeafNode != Self::inline_storage_begin_const(this)
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_eb64c {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const *mut KnaMap_i32_i32_TreeNodeBase != Self::inline_storage_begin_const(this)
    }
}

impl base_SmallVector_LeafNode_ptr_64_3618c {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const *mut KnaMap_i32_MockNodeInfo_4_LeafNode != Self::inline_storage_begin_const(this)
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_05fec {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const *mut KnaMap_i32_MockNodeInfo_4_TreeNodeBase != Self::inline_storage_begin_const(this)
    }
}

impl base_SmallVector_LeafNode_ptr_64_b2964 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const *mut KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode != Self::inline_storage_begin_const(this)
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_2ee1f {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const *mut KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase
            != Self::inline_storage_begin_const(this)
    }
}

impl base_SmallVector_LeafNode_ptr_64_e3e59 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const *mut KnaMap_u32_MockAvailableExpression_4_LeafNode
            != Self::inline_storage_begin_const(this)
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_f4281 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const *mut KnaMap_u32_MockAvailableExpression_4_TreeNodeBase
            != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_GenericKind_8 {
    #[inline]
    pub unsafe fn is_big(this: *const Self) -> bool {
        (*this).begin_ as *const GenericKind != Self::inline_storage_begin_const(this)
    }
}

impl SmallVector_i32_0 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut i32 { &raw mut (*this).inline_storage_ as *mut i32 }
}

impl SmallVector_i32_10 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut i32 { &raw mut (*this).inline_storage_ as *mut i32 }
}

impl SmallVector_u8_10 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut u8 { &raw mut (*this).inline_storage_ as *mut u8 }
}

impl SmallVector_u8_16 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut u8 { &raw mut (*this).inline_storage_ as *mut u8 }
}

impl SmallVector_u8_220 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut u8 { &raw mut (*this).inline_storage_ as *mut u8 }
}

impl SmallVector_u8_232 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut u8 { &raw mut (*this).inline_storage_ as *mut u8 }
}

impl SmallVector_u8_255 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut u8 { &raw mut (*this).inline_storage_ as *mut u8 }
}

impl SmallVector_u8_402 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut u8 { &raw mut (*this).inline_storage_ as *mut u8 }
}

impl SmallVector_u8_652 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut u8 { &raw mut (*this).inline_storage_ as *mut u8 }
}

impl SmallVector_e194 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut ImplicitLifetimeNonTrivialConstructor {
        &raw mut (*this).inline_storage_ as *mut ImplicitLifetimeNonTrivialConstructor
    }
}

impl SmallVector_e044 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut ImplicitLifetimeNonTrivialConstructor {
        &raw mut (*this).inline_storage_ as *mut ImplicitLifetimeNonTrivialConstructor
    }
}

impl SmallVector_NonTrivial_i32_0 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut NonTrivial_i32 {
        &raw mut (*this).inline_storage_ as *mut NonTrivial_i32
    }
}

impl SmallVector_NonTrivial_i32_10 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut NonTrivial_i32 {
        &raw mut (*this).inline_storage_ as *mut NonTrivial_i32
    }
}

impl SmallVector_cae6 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut DirectHandleUnchecked_HeapNumber {
        &raw mut (*this).inline_storage_ as *mut DirectHandleUnchecked_HeapNumber
    }
}

impl SmallVector_DirectHandleUnchecked_String__10 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut DirectHandleUnchecked_String_ {
        &raw mut (*this).inline_storage_ as *mut DirectHandleUnchecked_String_
    }
}

impl SmallVector_Float32_5 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut Float32 {
        &raw mut (*this).inline_storage_ as *mut Float32
    }
}

impl SmallVector_Float32_9 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut Float32 {
        &raw mut (*this).inline_storage_ as *mut Float32
    }
}

impl SmallVector_RegisterRepresentation_1 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut RegisterRepresentation {
        &raw mut (*this).inline_storage_ as *mut RegisterRepresentation
    }
}

impl SmallVector_RegisterRepresentation_3 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut RegisterRepresentation {
        &raw mut (*this).inline_storage_ as *mut RegisterRepresentation
    }
}

impl SmallVector_RegisterRepresentation_9 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut RegisterRepresentation {
        &raw mut (*this).inline_storage_ as *mut RegisterRepresentation
    }
}

impl base_SmallVector_LeafNode_ptr_64_b6966 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut *mut KnaMap_i32_i32_4_LeafNode {
        &raw mut (*this).inline_storage_ as *mut *mut KnaMap_i32_i32_4_LeafNode
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_d8f32 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut *mut KnaMap_i32_i32_4_TreeNodeBase {
        &raw mut (*this).inline_storage_ as *mut *mut KnaMap_i32_i32_4_TreeNodeBase
    }
}

impl base_SmallVector_LeafNode_ptr_64_24642 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut *mut KnaMap_i32_i32_LeafNode {
        &raw mut (*this).inline_storage_ as *mut *mut KnaMap_i32_i32_LeafNode
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_eb64c {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut *mut KnaMap_i32_i32_TreeNodeBase {
        &raw mut (*this).inline_storage_ as *mut *mut KnaMap_i32_i32_TreeNodeBase
    }
}

impl base_SmallVector_LeafNode_ptr_64_3618c {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut *mut KnaMap_i32_MockNodeInfo_4_LeafNode {
        &raw mut (*this).inline_storage_ as *mut *mut KnaMap_i32_MockNodeInfo_4_LeafNode
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_05fec {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut *mut KnaMap_i32_MockNodeInfo_4_TreeNodeBase {
        &raw mut (*this).inline_storage_ as *mut *mut KnaMap_i32_MockNodeInfo_4_TreeNodeBase
    }
}

impl base_SmallVector_LeafNode_ptr_64_b2964 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut *mut KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode {
        &raw mut (*this).inline_storage_ as *mut *mut KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_2ee1f {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut *mut KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase {
        &raw mut (*this).inline_storage_ as *mut *mut KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase
    }
}

impl base_SmallVector_LeafNode_ptr_64_e3e59 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut *mut KnaMap_u32_MockAvailableExpression_4_LeafNode {
        &raw mut (*this).inline_storage_ as *mut *mut KnaMap_u32_MockAvailableExpression_4_LeafNode
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_f4281 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut *mut KnaMap_u32_MockAvailableExpression_4_TreeNodeBase {
        &raw mut (*this).inline_storage_ as *mut *mut KnaMap_u32_MockAvailableExpression_4_TreeNodeBase
    }
}

impl SmallVector_GenericKind_8 {
    #[inline]
    pub unsafe fn inline_storage_begin(this: *mut Self) -> *mut GenericKind {
        &raw mut (*this).inline_storage_ as *mut GenericKind
    }
}

impl SmallVector_i32_0 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const i32 {
        &raw const (*this).inline_storage_ as *const i32
    }
}

impl SmallVector_i32_10 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const i32 {
        &raw const (*this).inline_storage_ as *const i32
    }
}

impl SmallVector_u8_10 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const u8 {
        &raw const (*this).inline_storage_ as *const u8
    }
}

impl SmallVector_u8_16 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const u8 {
        &raw const (*this).inline_storage_ as *const u8
    }
}

impl SmallVector_u8_220 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const u8 {
        &raw const (*this).inline_storage_ as *const u8
    }
}

impl SmallVector_u8_232 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const u8 {
        &raw const (*this).inline_storage_ as *const u8
    }
}

impl SmallVector_u8_255 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const u8 {
        &raw const (*this).inline_storage_ as *const u8
    }
}

impl SmallVector_u8_402 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const u8 {
        &raw const (*this).inline_storage_ as *const u8
    }
}

impl SmallVector_u8_652 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const u8 {
        &raw const (*this).inline_storage_ as *const u8
    }
}

impl SmallVector_e194 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const ImplicitLifetimeNonTrivialConstructor {
        &raw const (*this).inline_storage_ as *const ImplicitLifetimeNonTrivialConstructor
    }
}

impl SmallVector_e044 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const ImplicitLifetimeNonTrivialConstructor {
        &raw const (*this).inline_storage_ as *const ImplicitLifetimeNonTrivialConstructor
    }
}

impl SmallVector_NonTrivial_i32_0 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const NonTrivial_i32 {
        &raw const (*this).inline_storage_ as *const NonTrivial_i32
    }
}

impl SmallVector_NonTrivial_i32_10 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const NonTrivial_i32 {
        &raw const (*this).inline_storage_ as *const NonTrivial_i32
    }
}

impl SmallVector_cae6 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const DirectHandleUnchecked_HeapNumber {
        &raw const (*this).inline_storage_ as *const DirectHandleUnchecked_HeapNumber
    }
}

impl SmallVector_DirectHandleUnchecked_String__10 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const DirectHandleUnchecked_String_ {
        &raw const (*this).inline_storage_ as *const DirectHandleUnchecked_String_
    }
}

impl SmallVector_Float32_5 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const Float32 {
        &raw const (*this).inline_storage_ as *const Float32
    }
}

impl SmallVector_Float32_9 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const Float32 {
        &raw const (*this).inline_storage_ as *const Float32
    }
}

impl SmallVector_RegisterRepresentation_1 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const RegisterRepresentation {
        &raw const (*this).inline_storage_ as *const RegisterRepresentation
    }
}

impl SmallVector_RegisterRepresentation_3 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const RegisterRepresentation {
        &raw const (*this).inline_storage_ as *const RegisterRepresentation
    }
}

impl SmallVector_RegisterRepresentation_9 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const RegisterRepresentation {
        &raw const (*this).inline_storage_ as *const RegisterRepresentation
    }
}

impl base_SmallVector_LeafNode_ptr_64_b6966 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const *mut KnaMap_i32_i32_4_LeafNode {
        &raw const (*this).inline_storage_ as *const *mut KnaMap_i32_i32_4_LeafNode
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_d8f32 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const *mut KnaMap_i32_i32_4_TreeNodeBase {
        &raw const (*this).inline_storage_ as *const *mut KnaMap_i32_i32_4_TreeNodeBase
    }
}

impl base_SmallVector_LeafNode_ptr_64_24642 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const *mut KnaMap_i32_i32_LeafNode {
        &raw const (*this).inline_storage_ as *const *mut KnaMap_i32_i32_LeafNode
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_eb64c {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const *mut KnaMap_i32_i32_TreeNodeBase {
        &raw const (*this).inline_storage_ as *const *mut KnaMap_i32_i32_TreeNodeBase
    }
}

impl base_SmallVector_LeafNode_ptr_64_3618c {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const *mut KnaMap_i32_MockNodeInfo_4_LeafNode {
        &raw const (*this).inline_storage_ as *const *mut KnaMap_i32_MockNodeInfo_4_LeafNode
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_05fec {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const *mut KnaMap_i32_MockNodeInfo_4_TreeNodeBase {
        &raw const (*this).inline_storage_ as *const *mut KnaMap_i32_MockNodeInfo_4_TreeNodeBase
    }
}

impl base_SmallVector_LeafNode_ptr_64_b2964 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const *mut KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode {
        &raw const (*this).inline_storage_ as *const *mut KnaMap_i32_KnaMap_i32_i32_4_4_LeafNode
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_2ee1f {
    #[inline]
    pub unsafe fn inline_storage_begin_const(
        this: *const Self,
    ) -> *const *mut KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase {
        &raw const (*this).inline_storage_ as *const *mut KnaMap_i32_KnaMap_i32_i32_4_4_TreeNodeBase
    }
}

impl base_SmallVector_LeafNode_ptr_64_e3e59 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(
        this: *const Self,
    ) -> *const *mut KnaMap_u32_MockAvailableExpression_4_LeafNode {
        &raw const (*this).inline_storage_ as *const *mut KnaMap_u32_MockAvailableExpression_4_LeafNode
    }
}

impl base_SmallVector_TreeNodeBase_ptr_64_f4281 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(
        this: *const Self,
    ) -> *const *mut KnaMap_u32_MockAvailableExpression_4_TreeNodeBase {
        &raw const (*this).inline_storage_ as *const *mut KnaMap_u32_MockAvailableExpression_4_TreeNodeBase
    }
}

impl SmallVector_GenericKind_8 {
    #[inline]
    pub unsafe fn inline_storage_begin_const(this: *const Self) -> *const GenericKind {
        &raw const (*this).inline_storage_ as *const GenericKind
    }
}
