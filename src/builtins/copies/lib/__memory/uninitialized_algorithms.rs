// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/uninitialized_algorithms.h

use crate::src::builtins::copies::lib::__algorithm::unwrap_iter::{__rewrap_iter_4470, __unwrap_iter_b348};
use crate::src::builtins::copies::lib::__algorithm::unwrap_range::__unwrap_range_ae0b;
use crate::src::builtins::copies::lib::__memory::allocator::{
    allocator_CodeAssemblerLabel_ptr, allocator_unique_ptr_Block, allocator_unique_ptr_CodeAssemblerLabel,
    allocator_unique_ptr_Handler,
};
use crate::src::builtins::copies::lib::__memory::pointer_traits::{
    __to_address_CodeAssemblerLabel_ptr, __to_address_unique_ptr_Block, __to_address_unique_ptr_CodeAssemblerLabel,
    __to_address_unique_ptr_Handler,
};
use crate::src::builtins::copies::lib::__memory::unique_ptr::{
    unique_ptr_Block, unique_ptr_CodeAssemblerLabel, unique_ptr_Handler,
};
use crate::src::builtins::copies::lib::__utility::exception_guard::{
    __exception_guard_noexceptions_dd57, __make_exception_guard_bf85,
};
use crate::src::codegen::machine_type::MachineRepresentation;
use crate::src::compiler::code_assembler::CodeAssemblerLabel;
use crate::src::copies::lib::__memory::allocator::{allocator_MachineRepresentation, allocator_pair_const_i8_ptr_i32};
use crate::src::copies::lib::__memory::allocator_traits::allocator_traits_allocator_pair_const_i8_ptr_i32;
use crate::src::copies::lib::__memory::pointer_traits::{
    __to_address_MachineRepresentation, __to_address_pair_const_i8_ptr_i32,
};
use crate::src::copies::lib::__utility::pair::pair_const_i8_ptr_i32;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_f62a {
    pub __alloc_: *mut allocator_pair_const_i8_ptr_i32,
    pub __first_: *mut *mut pair_const_i8_ptr_i32,
    pub __last_: *mut *mut pair_const_i8_ptr_i32,
}

impl _AllocatorDestroyRangeReverse_f62a {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_pair_const_i8_ptr_i32,
        __first: *mut *mut pair_const_i8_ptr_i32,
        __last: *mut *mut pair_const_i8_ptr_i32,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

// Copy-construct [__first1, __last1) in [__first2, __first2 + N), where N is distance(__first1, __last1).
//
// The caller has to ensure that __first2 can hold at least N uninitialized elements. If an exception is thrown the
// already copied elements are destroyed in reverse order of their construction.
#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_5fae(
    __alloc: *mut allocator_pair_const_i8_ptr_i32,
    mut __first1: *const pair_const_i8_ptr_i32,
    __last1: *const pair_const_i8_ptr_i32,
    mut __first2: *mut pair_const_i8_ptr_i32,
) -> *mut pair_const_i8_ptr_i32 {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_dd57);
    __make_exception_guard_bf85(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_f62a::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_allocator_pair_const_i8_ptr_i32::construct_62bd(
            *__alloc,
            __to_address_pair_const_i8_ptr_i32(__first2),
            *__first1,
        );
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_dd57::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_3ade(
    __alloc: *mut allocator_pair_const_i8_ptr_i32,
    __first1: *const pair_const_i8_ptr_i32,
    __last1: *const pair_const_i8_ptr_i32,
    __first2: *mut pair_const_i8_ptr_i32,
) -> *mut pair_const_i8_ptr_i32 {
    let unwrapped_range = __unwrap_range_ae0b(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_5fae(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_b348(__first2),
    );
    __rewrap_iter_4470(__first2, result)
}

// __uninitialized_allocator_relocate relocates the objects in [__first, __last) into __result.
// Relocation means that the objects in [__first, __last) are placed into __result as-if by move-construct and destroy,
// except that the move constructor and destructor may never be called if they are known to be equivalent to a memcpy.
//
// Preconditions:  __result doesn't contain any objects and [__first, __last) contains objects
// Postconditions: __result contains the objects from [__first, __last) and
//                 [__first, __last) doesn't contain any objects
//
// The strong exception guarantee is provided if any of the following are true:
// - is_nothrow_move_constructible<_ValueType>
// - is_copy_constructible<_ValueType>
// - __is_trivially_relocatable_v<_ValueType>
#[inline]
pub unsafe fn __uninitialized_allocator_relocate_c012(
    __alloc: *mut allocator_unique_ptr_CodeAssemblerLabel,
    __first: *mut unique_ptr_CodeAssemblerLabel,
    __last: *mut unique_ptr_CodeAssemblerLabel,
    __result: *mut unique_ptr_CodeAssemblerLabel,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_unique_ptr_CodeAssemblerLabel(__result) as *mut rt::c_void,
        __to_address_unique_ptr_CodeAssemblerLabel(__first) as *const rt::c_void,
        size_of::<unique_ptr_CodeAssemblerLabel>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_b0b6(
    __alloc: *mut allocator_unique_ptr_Block,
    __first: *mut unique_ptr_Block,
    __last: *mut unique_ptr_Block,
    __result: *mut unique_ptr_Block,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_unique_ptr_Block(__result) as *mut rt::c_void,
        __to_address_unique_ptr_Block(__first) as *const rt::c_void,
        size_of::<unique_ptr_Block>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_c58e(
    __alloc: *mut allocator_unique_ptr_Handler,
    __first: *mut unique_ptr_Handler,
    __last: *mut unique_ptr_Handler,
    __result: *mut unique_ptr_Handler,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_unique_ptr_Handler(__result) as *mut rt::c_void,
        __to_address_unique_ptr_Handler(__first) as *const rt::c_void,
        size_of::<unique_ptr_Handler>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_f513(
    __alloc: *mut allocator_MachineRepresentation,
    __first: *mut MachineRepresentation,
    __last: *mut MachineRepresentation,
    __result: *mut MachineRepresentation,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_MachineRepresentation(__result) as *mut rt::c_void,
        __to_address_MachineRepresentation(__first) as *const rt::c_void,
        size_of::<MachineRepresentation>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_b3b2(
    __alloc: *mut allocator_CodeAssemblerLabel_ptr,
    __first: *mut *mut CodeAssemblerLabel,
    __last: *mut *mut CodeAssemblerLabel,
    __result: *mut *mut CodeAssemblerLabel,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_CodeAssemblerLabel_ptr(__result) as *mut rt::c_void,
        __to_address_CodeAssemblerLabel_ptr(__first) as *const rt::c_void,
        size_of::<*mut CodeAssemblerLabel>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}
