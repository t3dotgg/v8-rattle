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

use crate::lib::__algorithm::unwrap_iter::{__Cr___rewrap_iter_T_T_75_3dc93, __Cr___unwrap_iter_T_62_5a597};
use crate::lib::__algorithm::unwrap_range::{__Cr___unwrap_range_T_T_35_8a49b, __Cr___unwrap_range_T_T_35_8c377};
use crate::lib::__filesystem::path::path;
use crate::lib::__memory::allocator::{allocator, allocator_pair_u32_u32};
use crate::lib::__memory::allocator_traits::{allocator_traits, allocator_traits_allocator_string};
use crate::lib::__memory::uninitialized_algorithms::{
    _AllocatorDestroyRangeReverse_414a, _AllocatorDestroyRangeReverse_7fed, _AllocatorDestroyRangeReverse_9157,
    _AllocatorDestroyRangeReverse_allocator_path_path_ptr, _AllocatorDestroyRangeReverse_allocator_string_string_ptr,
    _AllocatorDestroyRangeReverse_fd7b,
};
use crate::lib::__tree::{__tree_iterator_ce59, __tree_node___value_type_u32_u32_void_ptr};
use crate::lib::__utility::exception_guard::{__Cr___make_exception_guard_T_135_366b1, __exception_guard_noexceptions};
use crate::lib::__utility::pair::pair;
use crate::lib::map::{__Cr_op_ne_T_T_c0603, __map_iterator};
use crate::lib::string::basic_string;
use crate::test_::common::copies::lib::__memory::destroy::{
    __allocator_destroy_060a, __allocator_destroy_59b4, __allocator_destroy_allocator_path_path_ptr_path_ptr,
    __allocator_destroy_b0d3,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::TestProperty;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::src::gtest_internal::TraceInfo;

/// Copy-construct [__first1, __last1) in [__first2, __first2 + N), where N is distance(__first1, __last1).
///
/// The caller has to ensure that __first2 can hold at least N uninitialized elements. If an exception is thrown the
/// already copied elements are destroyed in reverse order of their construction.
#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_allocator_path_cdf6(
    __alloc: *mut allocator<path>,
    mut __first1: *const path,
    __last1: *const path,
    mut __first2: *mut path,
) -> *mut path {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_allocator_path_path_ptr>);
    __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_allocator_path_path_ptr>(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_allocator_path_path_ptr::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits::<allocator<path>>::construct_path_path_ref_0(*__alloc, __first2, __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_allocator_path_path_ptr>::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_33c3(
    __alloc: *mut allocator_pair_u32_u32,
    mut __first1: __map_iterator<__tree_iterator_ce59>,
    __last1: __map_iterator<__tree_iterator_ce59>,
    mut __first2: *mut pair<u32, u32>,
) -> *mut pair<u32, u32> {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_fd7b>);
    __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_fd7b>(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_fd7b::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __Cr_op_ne_T_T_c0603::<u32, u32, __tree_node___value_type_u32_u32_void_ptr>(__first1, __last1) {
        allocator_traits::<allocator_pair_u32_u32>::__Cr_construct_T_T_T_361_68acd::<u32>(
            *__alloc,
            __first2,
            *__map_iterator::<__tree_iterator_ce59>::__Cr_op_deref_const_a5d6b(&raw const __first1),
        );
        __map_iterator::<__tree_iterator_ce59>::op_inc(&raw mut __first1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_fd7b>::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_allocator_string_9199(
    __alloc: *mut allocator<basic_string<i8>>,
    mut __first1: *const *const i8,
    __last1: *const *const i8,
    mut __first2: *mut basic_string<i8>,
) -> *mut basic_string<i8> {
    let mut destruct_first = __first2;
    let mut guard =
        rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_allocator_string_string_ptr>);
    __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_allocator_string_string_ptr>(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_allocator_string_string_ptr::new(
            __alloc,
            &raw mut destruct_first,
            &raw mut __first2,
        ),
    );
    while __first1 != __last1 {
        allocator_traits_allocator_string::__Cr_construct_allocator_string_ref_string_ptr_i8_ptr_ref_361_b2953(
            *__alloc, __first2, *__first1,
        );
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_allocator_string_string_ptr>::__complete(
        &raw mut guard,
    );
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_allocator_path_5d47(
    __alloc: *mut allocator<path>,
    __first1: *const path,
    __last1: *const path,
    __first2: *mut path,
) -> *mut path {
    let unwrapped_range = __Cr___unwrap_range_T_T_35_8c377::<*const path>(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_allocator_path_cdf6(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut path>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<path>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_aceb(
    __alloc: *mut allocator_pair_u32_u32,
    __first1: __map_iterator<__tree_iterator_ce59>,
    __last1: __map_iterator<__tree_iterator_ce59>,
    __first2: *mut pair<u32, u32>,
) -> *mut pair<u32, u32> {
    let unwrapped_range = __Cr___unwrap_range_T_T_35_8a49b::<__map_iterator<__tree_iterator_ce59>>(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_33c3(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut pair<u32, u32>>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<pair<u32, u32>>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_allocator_string_4723(
    __alloc: *mut allocator<basic_string<i8>>,
    __first1: *const *const i8,
    __last1: *const *const i8,
    __first2: *mut basic_string<i8>,
) -> *mut basic_string<i8> {
    let unwrapped_range = __Cr___unwrap_range_T_T_35_8c377::<*const *const i8>(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_allocator_string_9199(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut basic_string<i8>>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<basic_string<i8>>(__first2, result)
}

/// __uninitialized_allocator_relocate relocates the objects in [__first, __last) into __result.
/// Relocation means that the objects in [__first, __last) are placed into __result as-if by move-construct and destroy,
/// except that the move constructor and destructor may never be called if they are known to be equivalent to a memcpy.
///
/// Preconditions:  __result doesn't contain any objects and [__first, __last) contains objects
/// Postconditions: __result contains the objects from [__first, __last) and
///                 [__first, __last) doesn't contain any objects
///
/// The strong exception guarantee is provided if any of the following are true:
/// - is_nothrow_move_constructible<_ValueType>
/// - is_copy_constructible<_ValueType>
/// - __is_trivially_relocatable_v<_ValueType>
#[inline]
pub unsafe fn __uninitialized_allocator_relocate_allocator_path_path_ptr(
    __alloc: *mut allocator<path>,
    __first: *mut path,
    __last: *mut path,
    mut __result: *mut path,
) {
    {
        let mut destruct_first = __result;
        let mut guard =
            rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_allocator_path_path_ptr>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_allocator_path_path_ptr>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_allocator_path_path_ptr::new(
                __alloc,
                &raw mut destruct_first,
                &raw mut __result,
            ),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<path>>::construct_path_path_0(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_allocator_path_path_ptr>::__complete(
            &raw mut guard,
        );
        __allocator_destroy_allocator_path_path_ptr_path_ptr(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_ab21(
    __alloc: *mut allocator<TestPartResult>,
    __first: *mut TestPartResult,
    __last: *mut TestPartResult,
    mut __result: *mut TestPartResult,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_414a>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_414a>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_414a::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<TestPartResult>>::construct_TestPartResult_TestPartResult_0(
                *__alloc, __result, iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_414a>::__complete(&raw mut guard);
        __allocator_destroy_59b4(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_3af3(
    __alloc: *mut allocator<TestProperty>,
    __first: *mut TestProperty,
    __last: *mut TestProperty,
    mut __result: *mut TestProperty,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_7fed>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_7fed>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_7fed::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<TestProperty>>::construct_TestProperty_TestProperty_0(
                *__alloc, __result, iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_7fed>::__complete(&raw mut guard);
        __allocator_destroy_060a(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_2d9d(
    __alloc: *mut allocator<TraceInfo>,
    __first: *mut TraceInfo,
    __last: *mut TraceInfo,
    mut __result: *mut TraceInfo,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_9157>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_9157>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_9157::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<TraceInfo>>::construct_TraceInfo_TraceInfo_0(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_9157>::__complete(&raw mut guard);
        __allocator_destroy_b0d3(__alloc, __first, __last);
    }
}
