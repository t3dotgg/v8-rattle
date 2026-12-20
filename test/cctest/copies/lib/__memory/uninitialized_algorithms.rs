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
use crate::lib::__algorithm::unwrap_range::__Cr___unwrap_range_T_T_35_8c377;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::allocator_traits::allocator_traits;
use crate::lib::__memory::uninitialized_algorithms::{
    _AllocatorDestroyRangeReverse_3178, _AllocatorDestroyRangeReverse_c261, _AllocatorDestroyRangeReverse_d007,
    _AllocatorDestroyRangeReverse_fe83,
};
use crate::lib::__utility::exception_guard::{__Cr___make_exception_guard_T_135_366b1, __exception_guard_noexceptions};
use crate::test_::cctest::copies::lib::__memory::destroy::{
    __allocator_destroy_8c10, __allocator_destroy_d15f, __allocator_destroy_ed3e,
};
use crate::test_::cctest::test_api_interceptors::DefineNamedOwnICInterceptorConfig;
use crate::test_::cctest::test_api_stack_traces::{DynamicScriptCompiledEvent, PersistentScriptData};
use crate::test_::cctest::test_disasm_regex_helper::RegexParser_SymbolVectorElem;

/// Copy-construct [__first1, __last1) in [__first2, __first2 + N), where N is distance(__first1, __last1).
///
/// The caller has to ensure that __first2 can hold at least N uninitialized elements. If an exception is thrown the
/// already copied elements are destroyed in reverse order of their construction.
#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_817f(
    __alloc: *mut allocator<DefineNamedOwnICInterceptorConfig>,
    mut __first1: *const DefineNamedOwnICInterceptorConfig,
    __last1: *const DefineNamedOwnICInterceptorConfig,
    mut __first2: *mut DefineNamedOwnICInterceptorConfig,
) -> *mut DefineNamedOwnICInterceptorConfig {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_3178>);
    __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_3178>(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_3178::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits::<allocator<DefineNamedOwnICInterceptorConfig>>::construct_fdb7(*__alloc, __first2, __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_3178>::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_a4ca(
    __alloc: *mut allocator<DefineNamedOwnICInterceptorConfig>,
    __first1: *const DefineNamedOwnICInterceptorConfig,
    __last1: *const DefineNamedOwnICInterceptorConfig,
    __first2: *mut DefineNamedOwnICInterceptorConfig,
) -> *mut DefineNamedOwnICInterceptorConfig {
    let unwrapped_range =
        __Cr___unwrap_range_T_T_35_8c377::<*const DefineNamedOwnICInterceptorConfig>(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_817f(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut DefineNamedOwnICInterceptorConfig>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<DefineNamedOwnICInterceptorConfig>(__first2, result)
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
pub unsafe fn __uninitialized_allocator_relocate_c296(
    __alloc: *mut allocator<DynamicScriptCompiledEvent>,
    __first: *mut DynamicScriptCompiledEvent,
    __last: *mut DynamicScriptCompiledEvent,
    mut __result: *mut DynamicScriptCompiledEvent,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_d007>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_d007>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_d007::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<DynamicScriptCompiledEvent>>::construct_ecf2(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_d007>::__complete(&raw mut guard);
        __allocator_destroy_8c10(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_c3f0(
    __alloc: *mut allocator<PersistentScriptData>,
    __first: *mut PersistentScriptData,
    __last: *mut PersistentScriptData,
    mut __result: *mut PersistentScriptData,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_c261>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_c261>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_c261::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<PersistentScriptData>>::construct_2897(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_c261>::__complete(&raw mut guard);
        __allocator_destroy_d15f(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_318b(
    __alloc: *mut allocator<RegexParser_SymbolVectorElem>,
    __first: *mut RegexParser_SymbolVectorElem,
    __last: *mut RegexParser_SymbolVectorElem,
    mut __result: *mut RegexParser_SymbolVectorElem,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_fe83>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_fe83>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_fe83::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<RegexParser_SymbolVectorElem>>::construct_SymbolVectorElem_deb2(
                *__alloc, __result, iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_fe83>::__complete(&raw mut guard);
        __allocator_destroy_ed3e(__alloc, __first, __last);
    }
}
