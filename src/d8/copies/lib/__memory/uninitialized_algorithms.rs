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
use crate::lib::__algorithm::unwrap_range::__Cr___unwrap_range_T_T_35_8a49b;
use crate::lib::__hash_table::{__hash_iterator, __hash_node_53bb};
use crate::lib::__memory::allocator::{allocator, allocator_pair_string_Counter_ptr};
use crate::lib::__memory::allocator_traits::allocator_traits;
use crate::lib::__memory::uninitialized_algorithms::{
    _AllocatorDestroyRangeReverse_50d9, _AllocatorDestroyRangeReverse_673d, _AllocatorDestroyRangeReverse_8ad0,
    _AllocatorDestroyRangeReverse_a10d, _AllocatorDestroyRangeReverse_allocator_Realm_Realm_ptr,
    _AllocatorDestroyRangeReverse_b120,
};
use crate::lib::__utility::exception_guard::{__Cr___make_exception_guard_T_135_366b1, __exception_guard_noexceptions};
use crate::lib::__utility::pair::{pair, pair_Global_String__Global_Module};
use crate::lib::string::string;
use crate::lib::tuple::tuple_Global_Promise_67ea;
use crate::lib::unordered_map::{__Cr_op_eq_T_T_95895, __hash_map_iterator};
use crate::src::d8::copies::lib::__memory::destroy::{
    __allocator_destroy_2d1c, __allocator_destroy_7e2d, __allocator_destroy_allocator_Realm_e938,
    __allocator_destroy_b942, __allocator_destroy_d1cb,
};
use crate::src::d8::d8::{BundlePart, Counter, Realm, TryExecuteBundle_ExecutionItem};

/// Copy-construct [__first1, __last1) in [__first2, __first2 + N), where N is distance(__first1, __last1).
///
/// The caller has to ensure that __first2 can hold at least N uninitialized elements. If an exception is thrown the
/// already copied elements are destroyed in reverse order of their construction.
#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_6892(
    __alloc: *mut allocator_pair_string_Counter_ptr,
    mut __first1: __hash_map_iterator<__hash_iterator<*mut __hash_node_53bb>>,
    __last1: __hash_map_iterator<__hash_iterator<*mut __hash_node_53bb>>,
    mut __first2: *mut pair<string, *mut Counter>,
) -> *mut pair<string, *mut Counter> {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_a10d>);
    __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_a10d>(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_a10d::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while !__Cr_op_eq_T_T_95895::<string, *mut Counter>(__first1, __last1) {
        allocator_traits::<allocator_pair_string_Counter_ptr>::construct_1b25(*__alloc, __first2, __first1.op_deref());
        __hash_map_iterator::<__hash_iterator<*mut __hash_node_53bb>>::op_inc(&raw mut __first1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_a10d>::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_49dd(
    __alloc: *mut allocator_pair_string_Counter_ptr,
    __first1: __hash_map_iterator<__hash_iterator<*mut __hash_node_53bb>>,
    __last1: __hash_map_iterator<__hash_iterator<*mut __hash_node_53bb>>,
    __first2: *mut pair<string, *mut Counter>,
) -> *mut pair<string, *mut Counter> {
    let unwrapped_range = __Cr___unwrap_range_T_T_35_8a49b::<__hash_map_iterator<__hash_iterator<*mut __hash_node_53bb>>>(
        __first1, __last1,
    );
    let result = __uninitialized_allocator_copy_impl_6892(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut pair<string, *mut Counter>>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<pair<string, *mut Counter>>(__first2, result)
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
pub unsafe fn __uninitialized_allocator_relocate_5264(
    __alloc: *mut allocator<TryExecuteBundle_ExecutionItem>,
    __first: *mut TryExecuteBundle_ExecutionItem,
    __last: *mut TryExecuteBundle_ExecutionItem,
    mut __result: *mut TryExecuteBundle_ExecutionItem,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_673d>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_673d>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_673d::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<TryExecuteBundle_ExecutionItem>>::construct_ExecutionItem_ExecutionItem_0(
                *__alloc, __result, iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_673d>::__complete(&raw mut guard);
        __allocator_destroy_b942(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_7cd9(
    __alloc: *mut allocator<pair_Global_String__Global_Module>,
    __first: *mut pair_Global_String__Global_Module,
    __last: *mut pair_Global_String__Global_Module,
    mut __result: *mut pair_Global_String__Global_Module,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_b120>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_b120>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_b120::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<pair_Global_String__Global_Module>>::construct_104f(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_b120>::__complete(&raw mut guard);
        __allocator_destroy_2d1c(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_3945(
    __alloc: *mut allocator<tuple_Global_Promise_67ea>,
    __first: *mut tuple_Global_Promise_67ea,
    __last: *mut tuple_Global_Promise_67ea,
    mut __result: *mut tuple_Global_Promise_67ea,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_8ad0>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_8ad0>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_8ad0::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<tuple_Global_Promise_67ea>>::construct_3221(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_8ad0>::__complete(&raw mut guard);
        __allocator_destroy_7e2d(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_d7f3(
    __alloc: *mut allocator<BundlePart>,
    __first: *mut BundlePart,
    __last: *mut BundlePart,
    mut __result: *mut BundlePart,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_50d9>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_50d9>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_50d9::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<BundlePart>>::construct_BundlePart_BundlePart_0(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_50d9>::__complete(&raw mut guard);
        __allocator_destroy_d1cb(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_allocator_Realm_Realm_ptr(
    __alloc: *mut allocator<Realm>,
    __first: *mut Realm,
    __last: *mut Realm,
    mut __result: *mut Realm,
) {
    {
        let mut destruct_first = __result;
        let mut guard =
            rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_allocator_Realm_Realm_ptr>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_allocator_Realm_Realm_ptr>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_allocator_Realm_Realm_ptr::new(
                __alloc,
                &raw mut destruct_first,
                &raw mut __result,
            ),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<Realm>>::construct_Realm_Realm_0(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_allocator_Realm_Realm_ptr>::__complete(
            &raw mut guard,
        );
        __allocator_destroy_allocator_Realm_e938(__alloc, __first, __last);
    }
}
