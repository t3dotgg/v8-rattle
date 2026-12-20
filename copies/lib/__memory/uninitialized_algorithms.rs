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

use crate::lib::__algorithm::unwrap_iter::{__rewrap_iter_usize_ptr_52c7, __unwrap_iter_usize_ptr_4586};
use crate::lib::__algorithm::unwrap_range::__unwrap_range_1f14;
use crate::lib::__hash_table::{
    __hash_const_iterator___hash_node_usize_void_ptr_ptr,
    op_ne___hash_const_iterator___hash_node_usize_void_ptr_ptr_ref,
};
use crate::lib::__memory::allocator::{
    allocator_MemoryRegion, allocator_SharedLibraryAddress, allocator_pair_string_string, allocator_string,
    allocator_usize,
};
use crate::lib::__memory::allocator_traits::{
    allocator_traits_allocator_SharedLibraryAddress, allocator_traits_allocator_usize,
};
use crate::lib::__memory::destroy::__allocator_destroy_b468;
use crate::lib::__memory::pointer_traits::{
    __to_address_MemoryRegion, __to_address_SharedLibraryAddress, __to_address_usize,
};
use crate::lib::__utility::exception_guard::{
    __exception_guard_noexceptions_19c7, __exception_guard_noexceptions_fcbf, __make_exception_guard_3732,
    __make_exception_guard_8a3b,
};
use crate::lib::__utility::pair::pair_string_string;
use crate::lib::string::string;
use crate::src::base::platform::platform::OS_SharedLibraryAddress;
use crate::src::base::platform::platform_linux::MemoryRegion;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_17d7 {
    pub __alloc_: *mut allocator_pair_string_string,
    pub __first_: *mut *mut pair_string_string,
    pub __last_: *mut *mut pair_string_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_allocator_string_string_ptr {
    pub __alloc_: *mut allocator_string,
    pub __first_: *mut *mut string,
    pub __last_: *mut *mut string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_allocator_usize_usize_ptr {
    pub __alloc_: *mut allocator_usize,
    pub __first_: *mut *mut usize,
    pub __last_: *mut *mut usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_184e {
    pub __alloc_: *mut allocator_SharedLibraryAddress,
    pub __first_: *mut *mut OS_SharedLibraryAddress,
    pub __last_: *mut *mut OS_SharedLibraryAddress,
}

impl _AllocatorDestroyRangeReverse_allocator_usize_usize_ptr {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator_usize, __first: *mut *mut usize, __last: *mut *mut usize) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_184e {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_SharedLibraryAddress,
        __first: *mut *mut OS_SharedLibraryAddress,
        __last: *mut *mut OS_SharedLibraryAddress,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

// Copy-construct [__first1, __last1) in [__first2, __first2 + N), where N is distance(__first1, __last1).
//
// The caller has to ensure that __first2 can hold at least N uninitialized elements. If an exception is thrown the
// already copied elements are destroyed in reverse order of their construction.
#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_allocator_usize_e238(
    __alloc: *mut allocator_usize,
    mut __first1: __hash_const_iterator___hash_node_usize_void_ptr_ptr,
    __last1: __hash_const_iterator___hash_node_usize_void_ptr_ptr,
    mut __first2: *mut usize,
) -> *mut usize {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions_19c7);
    __make_exception_guard_3732(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_allocator_usize_usize_ptr::new(
            __alloc,
            &raw mut destruct_first,
            &raw mut __first2,
        ),
    );
    while op_ne___hash_const_iterator___hash_node_usize_void_ptr_ptr_ref(__first1, __last1) {
        allocator_traits_allocator_usize::__Cr_construct_usize_usize_ref_0_allocator_usize_ref_usize_ptr_usize_ref_361_d73a9(*__alloc, __to_address_usize(__first2), *__first1.op_deref());
        __hash_const_iterator___hash_node_usize_void_ptr_ptr::op_inc(&raw mut __first1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions_19c7::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_allocator_usize_fa74(
    __alloc: *mut allocator_usize,
    __first1: __hash_const_iterator___hash_node_usize_void_ptr_ptr,
    __last1: __hash_const_iterator___hash_node_usize_void_ptr_ptr,
    __first2: *mut usize,
) -> *mut usize {
    let unwrapped_range = __unwrap_range_1f14(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_allocator_usize_e238(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_usize_ptr_4586(__first2),
    );
    __rewrap_iter_usize_ptr_52c7(__first2, result)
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
pub unsafe fn __uninitialized_allocator_relocate_allocator_usize_usize_ptr(
    __alloc: *mut allocator_usize,
    __first: *mut usize,
    __last: *mut usize,
    __result: *mut usize,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_usize(__result) as *mut rt::c_void,
        __to_address_usize(__first) as *const rt::c_void,
        size_of::<usize>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_9fb1(
    __alloc: *mut allocator_MemoryRegion,
    __first: *mut MemoryRegion,
    __last: *mut MemoryRegion,
    __result: *mut MemoryRegion,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_MemoryRegion(__result) as *mut rt::c_void,
        __to_address_MemoryRegion(__first) as *const rt::c_void,
        size_of::<MemoryRegion>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_921f(
    __alloc: *mut allocator_SharedLibraryAddress,
    __first: *mut OS_SharedLibraryAddress,
    __last: *mut OS_SharedLibraryAddress,
    mut __result: *mut OS_SharedLibraryAddress,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions_fcbf);
        __make_exception_guard_8a3b(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_184e::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_SharedLibraryAddress::construct_1d10(
                *__alloc,
                __to_address_SharedLibraryAddress(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions_fcbf::__complete(&raw mut guard);
        __allocator_destroy_b468(__alloc, __first, __last);
    }
}
