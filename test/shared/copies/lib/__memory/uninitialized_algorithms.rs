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

use crate::src::copies::lib::__memory::allocator::{allocator_HeapEntry_ptr, allocator_vector_u16};
use crate::src::copies::lib::__memory::allocator_traits::allocator_traits_allocator_vector_u16;
use crate::src::copies::lib::__memory::pointer_traits::{__to_address_HeapEntry_ptr, __to_address_vector_u16};
use crate::src::copies::lib::__vector::vector::{__Cr_vector_u16_afb8d, vector_i32};
use crate::src::handles::handles::Handle_Name;
use crate::src::profiler::heap_snapshot_generator::HeapEntry;
use crate::test_::common::collector::Collector_i8_Chunk;
use crate::test_::common::copies::lib::__memory::unique_ptr::unique_ptr_WasmFunctionCompiler;
use crate::test_::common::copies::src::handles::handles::DirectHandleUnchecked_JSFunction;
use crate::test_::shared::copies::lib::__algorithm::unwrap_iter::{
    __rewrap_iter_vector_u16_ptr_e62b, __unwrap_iter_vector_u16_ptr_9cbf,
};
use crate::test_::shared::copies::lib::__algorithm::unwrap_range::__unwrap_range_fdef;
use crate::test_::shared::copies::lib::__memory::allocator::{
    allocator_Chunk, allocator_DirectHandleUnchecked_JSFunction, allocator_Handle_Name,
    allocator_unique_ptr_WasmFunctionCompiler, allocator_vector_i32,
};
use crate::test_::shared::copies::lib::__memory::allocator_traits::allocator_traits_allocator_Chunk;
use crate::test_::shared::copies::lib::__memory::destroy::__allocator_destroy_allocator_Chunk_4e56;
use crate::test_::shared::copies::lib::__memory::pointer_traits::{
    __to_address_Chunk, __to_address_DirectHandleUnchecked_JSFunction, __to_address_Handle_Name,
    __to_address_unique_ptr_WasmFunctionCompiler, __to_address_vector_i32,
};
use crate::test_::shared::copies::lib::__utility::exception_guard::{
    __exception_guard_noexceptions_bf9e, __exception_guard_noexceptions_cfef, __make_exception_guard_b844,
    __make_exception_guard_d183,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_2bd5 {
    pub __alloc_: *mut allocator_vector_u16,
    pub __first_: *mut *mut __Cr_vector_u16_afb8d,
    pub __last_: *mut *mut __Cr_vector_u16_afb8d,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_allocator_Chunk_Chunk_ptr {
    pub __alloc_: *mut allocator_Chunk,
    pub __first_: *mut *mut Collector_i8_Chunk,
    pub __last_: *mut *mut Collector_i8_Chunk,
}

impl _AllocatorDestroyRangeReverse_2bd5 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_vector_u16,
        __first: *mut *mut __Cr_vector_u16_afb8d,
        __last: *mut *mut __Cr_vector_u16_afb8d,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_allocator_Chunk_Chunk_ptr {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_Chunk,
        __first: *mut *mut Collector_i8_Chunk,
        __last: *mut *mut Collector_i8_Chunk,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

// Copy-construct [__first1, __last1) in [__first2, __first2 + N), where N is distance(__first1, __last1).
//
// The caller has to ensure that __first2 can hold at least N uninitialized elements. If an exception is thrown the
// already copied elements are destroyed in reverse order of their construction.
#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_ca5c(
    __alloc: *mut allocator_vector_u16,
    mut __first1: *const __Cr_vector_u16_afb8d,
    __last1: *const __Cr_vector_u16_afb8d,
    mut __first2: *mut __Cr_vector_u16_afb8d,
) -> *mut __Cr_vector_u16_afb8d {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_bf9e);
    __make_exception_guard_d183(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_2bd5::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits_allocator_vector_u16::construct_vector_u16_vector_u16_ref_0(
            *__alloc,
            __to_address_vector_u16(__first2),
            __first1,
        );
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_bf9e::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_bda2(
    __alloc: *mut allocator_vector_u16,
    __first1: *const __Cr_vector_u16_afb8d,
    __last1: *const __Cr_vector_u16_afb8d,
    __first2: *mut __Cr_vector_u16_afb8d,
) -> *mut __Cr_vector_u16_afb8d {
    let unwrapped_range = __unwrap_range_fdef(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_ca5c(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_vector_u16_ptr_9cbf(__first2),
    );
    __rewrap_iter_vector_u16_ptr_e62b(__first2, result)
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
pub unsafe fn __uninitialized_allocator_relocate_3a1d(
    __alloc: *mut allocator_unique_ptr_WasmFunctionCompiler,
    __first: *mut unique_ptr_WasmFunctionCompiler,
    __last: *mut unique_ptr_WasmFunctionCompiler,
    __result: *mut unique_ptr_WasmFunctionCompiler,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_unique_ptr_WasmFunctionCompiler(__result) as *mut rt::c_void,
        __to_address_unique_ptr_WasmFunctionCompiler(__first) as *const rt::c_void,
        size_of::<unique_ptr_WasmFunctionCompiler>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_445b(
    __alloc: *mut allocator_vector_i32,
    __first: *mut vector_i32,
    __last: *mut vector_i32,
    __result: *mut vector_i32,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_vector_i32(__result) as *mut rt::c_void,
        __to_address_vector_i32(__first) as *const rt::c_void,
        size_of::<vector_i32>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_allocator_Chunk_Chunk_ptr(
    __alloc: *mut allocator_Chunk,
    __first: *mut Collector_i8_Chunk,
    __last: *mut Collector_i8_Chunk,
    mut __result: *mut Collector_i8_Chunk,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_cfef);
        __make_exception_guard_b844(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_allocator_Chunk_Chunk_ptr::new(
                __alloc,
                &raw mut destruct_first,
                &raw mut __result,
            ),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_Chunk::construct_Chunk_Chunk_0(*__alloc, __to_address_Chunk(__result), iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_cfef::__complete(&raw mut guard);
        __allocator_destroy_allocator_Chunk_4e56(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_8a0a(
    __alloc: *mut allocator_DirectHandleUnchecked_JSFunction,
    __first: *mut DirectHandleUnchecked_JSFunction,
    __last: *mut DirectHandleUnchecked_JSFunction,
    __result: *mut DirectHandleUnchecked_JSFunction,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_DirectHandleUnchecked_JSFunction(__result) as *mut rt::c_void,
        __to_address_DirectHandleUnchecked_JSFunction(__first) as *const rt::c_void,
        size_of::<DirectHandleUnchecked_JSFunction>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_e2c7(
    __alloc: *mut allocator_Handle_Name,
    __first: *mut Handle_Name,
    __last: *mut Handle_Name,
    __result: *mut Handle_Name,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_Handle_Name(__result) as *mut rt::c_void,
        __to_address_Handle_Name(__first) as *const rt::c_void,
        size_of::<Handle_Name>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_f937(
    __alloc: *mut allocator_HeapEntry_ptr,
    __first: *mut *mut HeapEntry,
    __last: *mut *mut HeapEntry,
    __result: *mut *mut HeapEntry,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_HeapEntry_ptr(__result) as *mut rt::c_void,
        __to_address_HeapEntry_ptr(__first) as *const rt::c_void,
        size_of::<*mut HeapEntry>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}
