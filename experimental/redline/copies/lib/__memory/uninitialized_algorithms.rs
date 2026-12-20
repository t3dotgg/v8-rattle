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

use crate::experimental::redline::base::json_parser::JsonValue;
use crate::experimental::redline::copies::lib::__memory::destroy::{
    __allocator_destroy_1db9, __allocator_destroy_2b26, __allocator_destroy_533d, __allocator_destroy_5c9e,
    __allocator_destroy_7ea2, __allocator_destroy_99f0, __allocator_destroy_a0e0, __allocator_destroy_a687,
    __allocator_destroy_abe3, __allocator_destroy_allocator_Hit_Hit_ptr_Hit_ptr,
    __allocator_destroy_allocator_Rule_Rule_ptr_Rule_ptr, __allocator_destroy_allocator_thread_f992,
    __allocator_destroy_e796, __allocator_destroy_f033, __allocator_destroy_f84a,
};
use crate::experimental::redline::core_::environment::{BuiltinGlobal, BuiltinType, DiscoveredApi, EnumList, OptionsBag};
use crate::experimental::redline::core_::tunable::Tunable;
use crate::experimental::redline::engine::amplifier::{AmplifyStrategyInfo, Rule};
use crate::experimental::redline::engine::fuzzer::Fuzzer_TargetFlagEntry;
use crate::experimental::redline::fast::ast::{Node, Statement};
use crate::experimental::redline::generators::generator::GenContext;
use crate::experimental::redline::generators::wasm_module::WasmSignature;
use crate::experimental::redline::mutators::explore::{ExploreArg, ExploreProbe};
use crate::experimental::redline::mutators::probing::Hit;
use crate::lib::__algorithm::unwrap_iter::{__Cr___rewrap_iter_T_T_75_3dc93, __Cr___unwrap_iter_T_62_5a597};
use crate::lib::__algorithm::unwrap_range::{
    __Cr___unwrap_range_T_T_35_4158b, __Cr___unwrap_range_T_T_35_8a49b, __Cr___unwrap_range_T_T_35_8c377,
};
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::allocator_traits::{allocator_traits, allocator_traits_allocator_string};
use crate::lib::__memory::uninitialized_algorithms::{
    _AllocatorDestroyRangeReverse_12e7, _AllocatorDestroyRangeReverse_4647, _AllocatorDestroyRangeReverse_4a8e,
    _AllocatorDestroyRangeReverse_56d6, _AllocatorDestroyRangeReverse_5dd3, _AllocatorDestroyRangeReverse_6b5a,
    _AllocatorDestroyRangeReverse_6b80, _AllocatorDestroyRangeReverse_7114,
    _AllocatorDestroyRangeReverse_allocator_EnumList_EnumList_ptr, _AllocatorDestroyRangeReverse_allocator_Hit_Hit_ptr,
    _AllocatorDestroyRangeReverse_allocator_Node_ptr_Node_ptr_ptr,
    _AllocatorDestroyRangeReverse_allocator_Rule_Rule_ptr, _AllocatorDestroyRangeReverse_allocator_string_string_ptr,
    _AllocatorDestroyRangeReverse_allocator_thread_thread_ptr, _AllocatorDestroyRangeReverse_bae3,
    _AllocatorDestroyRangeReverse_c3c1, _AllocatorDestroyRangeReverse_c6fb, _AllocatorDestroyRangeReverse_e3d9,
    _AllocatorDestroyRangeReverse_ea8d,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__thread::thread::thread;
use crate::lib::__utility::exception_guard::{__Cr___make_exception_guard_T_135_366b1, __exception_guard_noexceptions};
use crate::lib::__utility::pair::pair_string_JsonValue;
use crate::lib::deque::{__Cr_op_eq_T_T_4611b, __deque_iterator_string_8526};
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::copies::lib::__memory::uninitialized_algorithms::__uninitialized_allocator_copy_impl_allocator_string_74e9;

/// Copy-construct [__first1, __last1) in [__first2, __first2 + N), where N is distance(__first1, __last1).
///
/// The caller has to ensure that __first2 can hold at least N uninitialized elements. If an exception is thrown the
/// already copied elements are destroyed in reverse order of their construction.
#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_a64f(
    __alloc: *mut allocator<*const Tunable>,
    mut __first1: *const *mut Tunable,
    __last1: *const *mut Tunable,
    mut __first2: *mut *const Tunable,
) -> *mut *const Tunable {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_6b80>);
    __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_6b80>(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_6b80::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits::<allocator<*const Tunable>>::__Cr_construct_T_T_T_361_66225(*__alloc, __first2, *__first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_6b80>::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_allocator_Rule_d82e(
    __alloc: *mut allocator<Rule>,
    mut __first1: *const Rule,
    __last1: *const Rule,
    mut __first2: *mut Rule,
) -> *mut Rule {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_allocator_Rule_Rule_ptr>);
    __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_allocator_Rule_Rule_ptr>(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_allocator_Rule_Rule_ptr::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits::<allocator<Rule>>::construct_Rule_Rule_ref_0(*__alloc, __first2, __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_allocator_Rule_Rule_ptr>::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_92cd(
    __alloc: *mut allocator<AmplifyStrategyInfo>,
    mut __first1: *const AmplifyStrategyInfo,
    __last1: *const AmplifyStrategyInfo,
    mut __first2: *mut AmplifyStrategyInfo,
) -> *mut AmplifyStrategyInfo {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_4647>);
    __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_4647>(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_4647::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits::<allocator<AmplifyStrategyInfo>>::construct_05dc(*__alloc, __first2, __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_4647>::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_b976(
    __alloc: *mut allocator<BuiltinGlobal>,
    mut __first1: *const BuiltinGlobal,
    __last1: *const BuiltinGlobal,
    mut __first2: *mut BuiltinGlobal,
) -> *mut BuiltinGlobal {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_6b5a>);
    __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_6b5a>(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_6b5a::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits::<allocator<BuiltinGlobal>>::construct_BuiltinGlobal_a1db(*__alloc, __first2, __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_6b5a>::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_9dea(
    __alloc: *mut allocator<BuiltinType>,
    mut __first1: *const BuiltinType,
    __last1: *const BuiltinType,
    mut __first2: *mut BuiltinType,
) -> *mut BuiltinType {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_4a8e>);
    __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_4a8e>(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_4a8e::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits::<allocator<BuiltinType>>::construct_BuiltinType_BuiltinType_ref_0(
            *__alloc, __first2, __first1,
        );
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_4a8e>::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_59df(
    __alloc: *mut allocator<JsonValue>,
    mut __first1: *const JsonValue,
    __last1: *const JsonValue,
    mut __first2: *mut JsonValue,
) -> *mut JsonValue {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_12e7>);
    __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_12e7>(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_12e7::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits::<allocator<JsonValue>>::construct_JsonValue_JsonValue_ref_0(*__alloc, __first2, __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_12e7>::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_1c0a(
    __alloc: *mut allocator<*mut Node>,
    mut __first1: *mut *mut Statement,
    __last1: *mut *mut Statement,
    mut __first2: *mut *mut Node,
) -> *mut *mut Node {
    let mut destruct_first = __first2;
    let mut guard =
        rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_allocator_Node_ptr_Node_ptr_ptr>);
    __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_allocator_Node_ptr_Node_ptr_ptr>(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_allocator_Node_ptr_Node_ptr_ptr::new(
            __alloc,
            &raw mut destruct_first,
            &raw mut __first2,
        ),
    );
    while __first1 != __last1 {
        allocator_traits::<allocator<*mut Node>>::__Cr_construct_T_T_T_361_c8f6d::<allocator<*mut Node>, Node, Statement>(
            *__alloc, __first2, *__first1,
        );
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_allocator_Node_ptr_Node_ptr_ptr>::__complete(
        &raw mut guard,
    );
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_80c3(
    __alloc: *mut allocator<pair_string_JsonValue>,
    mut __first1: *const pair_string_JsonValue,
    __last1: *const pair_string_JsonValue,
    mut __first2: *mut pair_string_JsonValue,
) -> *mut pair_string_JsonValue {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_e3d9>);
    __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_e3d9>(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_e3d9::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    while __first1 != __last1 {
        allocator_traits::<allocator<pair_string_JsonValue>>::construct_429a(*__alloc, __first2, __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_e3d9>::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_allocator_string_7174(
    __alloc: *mut allocator<basic_string<i8>>,
    mut __first1: __deque_iterator_string_8526,
    __last1: __deque_iterator_string_8526,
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
    while !__Cr_op_eq_T_T_4611b::<basic_string<i8>>(__first1, __last1) {
        allocator_traits_allocator_string::__Cr_construct_string_string_ref_0_allocator_string_ref_string_ptr_string_ref_361_19ab0(*__alloc, __first2, __first1.op_deref());
        __deque_iterator_string_8526::__Cr_op_inc_f0405::<21>(&raw mut __first1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_allocator_string_string_ptr>::__complete(
        &raw mut guard,
    );
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_allocator_string_74df(
    __alloc: *mut allocator<basic_string<i8>>,
    mut __first1: *mut basic_string<i8>,
    __last1: *mut basic_string<i8>,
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
        allocator_traits_allocator_string::__Cr_construct_string_string_ref_0_allocator_string_ref_string_ptr_string_ref_361_19ab0(*__alloc, __first2, __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_allocator_string_string_ptr>::__complete(
        &raw mut guard,
    );
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_abe7(
    __alloc: *mut allocator<*const Tunable>,
    __first1: __wrap_iter<*const *mut Tunable>,
    __last1: __wrap_iter<*const *mut Tunable>,
    __first2: *mut *const Tunable,
) -> *mut *const Tunable {
    let unwrapped_range = __Cr___unwrap_range_T_T_35_4158b::<*const *mut Tunable>(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_a64f(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut *const Tunable>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<*const Tunable>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_allocator_Rule_67a7(
    __alloc: *mut allocator<Rule>,
    __first1: *const Rule,
    __last1: *const Rule,
    __first2: *mut Rule,
) -> *mut Rule {
    let unwrapped_range = __Cr___unwrap_range_T_T_35_8c377::<*const Rule>(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_allocator_Rule_d82e(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut Rule>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<Rule>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_61c7(
    __alloc: *mut allocator<AmplifyStrategyInfo>,
    __first1: *const AmplifyStrategyInfo,
    __last1: *const AmplifyStrategyInfo,
    __first2: *mut AmplifyStrategyInfo,
) -> *mut AmplifyStrategyInfo {
    let unwrapped_range = __Cr___unwrap_range_T_T_35_8c377::<*const AmplifyStrategyInfo>(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_92cd(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut AmplifyStrategyInfo>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<AmplifyStrategyInfo>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_3b3c(
    __alloc: *mut allocator<BuiltinGlobal>,
    __first1: *const BuiltinGlobal,
    __last1: *const BuiltinGlobal,
    __first2: *mut BuiltinGlobal,
) -> *mut BuiltinGlobal {
    let unwrapped_range = __Cr___unwrap_range_T_T_35_8c377::<*const BuiltinGlobal>(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_b976(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut BuiltinGlobal>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<BuiltinGlobal>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_796f(
    __alloc: *mut allocator<BuiltinType>,
    __first1: *const BuiltinType,
    __last1: *const BuiltinType,
    __first2: *mut BuiltinType,
) -> *mut BuiltinType {
    let unwrapped_range = __Cr___unwrap_range_T_T_35_8c377::<*const BuiltinType>(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_9dea(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut BuiltinType>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<BuiltinType>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_7f8e(
    __alloc: *mut allocator<JsonValue>,
    __first1: *const JsonValue,
    __last1: *const JsonValue,
    __first2: *mut JsonValue,
) -> *mut JsonValue {
    let unwrapped_range = __Cr___unwrap_range_T_T_35_8c377::<*const JsonValue>(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_59df(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut JsonValue>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<JsonValue>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_d72d(
    __alloc: *mut allocator<*mut Node>,
    __first1: __wrap_iter<*mut *mut Statement>,
    __last1: __wrap_iter<*mut *mut Statement>,
    __first2: *mut *mut Node,
) -> *mut *mut Node {
    let unwrapped_range = __Cr___unwrap_range_T_T_35_4158b::<*mut *mut Statement>(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_1c0a(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut *mut Node>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<*mut Node>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_d9af(
    __alloc: *mut allocator<pair_string_JsonValue>,
    __first1: *const pair_string_JsonValue,
    __last1: *const pair_string_JsonValue,
    __first2: *mut pair_string_JsonValue,
) -> *mut pair_string_JsonValue {
    let unwrapped_range = __Cr___unwrap_range_T_T_35_8c377::<*const pair_string_JsonValue>(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_80c3(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut pair_string_JsonValue>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<pair_string_JsonValue>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_allocator_string_d88b(
    __alloc: *mut allocator<basic_string<i8>>,
    __first1: *const basic_string_view<i8, char_traits_i8>,
    __last1: *const basic_string_view<i8, char_traits_i8>,
    __first2: *mut basic_string<i8>,
) -> *mut basic_string<i8> {
    let unwrapped_range =
        __Cr___unwrap_range_T_T_35_8c377::<*const basic_string_view<i8, char_traits_i8>>(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_allocator_string_74e9(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut basic_string<i8>>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<basic_string<i8>>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_allocator_string_3df8(
    __alloc: *mut allocator<basic_string<i8>>,
    __first1: __deque_iterator_string_8526,
    __last1: __deque_iterator_string_8526,
    __first2: *mut basic_string<i8>,
) -> *mut basic_string<i8> {
    let unwrapped_range = __Cr___unwrap_range_T_T_35_8a49b::<__deque_iterator_string_8526>(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_allocator_string_7174(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut basic_string<i8>>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<basic_string<i8>>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_allocator_string_623a(
    __alloc: *mut allocator<basic_string<i8>>,
    __first1: __wrap_iter<*mut basic_string<i8>>,
    __last1: __wrap_iter<*mut basic_string<i8>>,
    __first2: *mut basic_string<i8>,
) -> *mut basic_string<i8> {
    let unwrapped_range = __Cr___unwrap_range_T_T_35_4158b::<*mut basic_string<i8>>(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_allocator_string_74df(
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
pub unsafe fn __uninitialized_allocator_relocate_allocator_Hit_Hit_ptr(
    __alloc: *mut allocator<Hit>,
    __first: *mut Hit,
    __last: *mut Hit,
    mut __result: *mut Hit,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_allocator_Hit_Hit_ptr>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_allocator_Hit_Hit_ptr>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_allocator_Hit_Hit_ptr::new(
                __alloc,
                &raw mut destruct_first,
                &raw mut __result,
            ),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<Hit>>::construct_Hit_Hit_0(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_allocator_Hit_Hit_ptr>::__complete(
            &raw mut guard,
        );
        __allocator_destroy_allocator_Hit_Hit_ptr_Hit_ptr(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_allocator_Rule_Rule_ptr(
    __alloc: *mut allocator<Rule>,
    __first: *mut Rule,
    __last: *mut Rule,
    mut __result: *mut Rule,
) {
    {
        let mut destruct_first = __result;
        let mut guard =
            rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_allocator_Rule_Rule_ptr>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_allocator_Rule_Rule_ptr>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_allocator_Rule_Rule_ptr::new(
                __alloc,
                &raw mut destruct_first,
                &raw mut __result,
            ),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<Rule>>::construct_Rule_Rule_0(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_allocator_Rule_Rule_ptr>::__complete(
            &raw mut guard,
        );
        __allocator_destroy_allocator_Rule_Rule_ptr_Rule_ptr(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_6eef(
    __alloc: *mut allocator<BuiltinGlobal>,
    __first: *mut BuiltinGlobal,
    __last: *mut BuiltinGlobal,
    mut __result: *mut BuiltinGlobal,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_6b5a>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_6b5a>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_6b5a::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<BuiltinGlobal>>::construct_BuiltinGlobal_BuiltinGlobal_0(
                *__alloc, __result, iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_6b5a>::__complete(&raw mut guard);
        __allocator_destroy_abe3(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_8f2f(
    __alloc: *mut allocator<BuiltinType>,
    __first: *mut BuiltinType,
    __last: *mut BuiltinType,
    mut __result: *mut BuiltinType,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_4a8e>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_4a8e>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_4a8e::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<BuiltinType>>::construct_BuiltinType_BuiltinType_0(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_4a8e>::__complete(&raw mut guard);
        __allocator_destroy_f84a(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_adb7(
    __alloc: *mut allocator<DiscoveredApi>,
    __first: *mut DiscoveredApi,
    __last: *mut DiscoveredApi,
    mut __result: *mut DiscoveredApi,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_ea8d>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_ea8d>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_ea8d::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<DiscoveredApi>>::construct_DiscoveredApi_DiscoveredApi_0(
                *__alloc, __result, iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_ea8d>::__complete(&raw mut guard);
        __allocator_destroy_533d(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_allocator_EnumList_EnumList_ptr(
    __alloc: *mut allocator<EnumList>,
    __first: *mut EnumList,
    __last: *mut EnumList,
    mut __result: *mut EnumList,
) {
    {
        let mut destruct_first = __result;
        let mut guard =
            rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_allocator_EnumList_EnumList_ptr>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_allocator_EnumList_EnumList_ptr>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_allocator_EnumList_EnumList_ptr::new(
                __alloc,
                &raw mut destruct_first,
                &raw mut __result,
            ),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<EnumList>>::construct_EnumList_EnumList_0(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_allocator_EnumList_EnumList_ptr>::__complete(
            &raw mut guard,
        );
        __allocator_destroy_99f0(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_0d8d(
    __alloc: *mut allocator<ExploreArg>,
    __first: *mut ExploreArg,
    __last: *mut ExploreArg,
    mut __result: *mut ExploreArg,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_c6fb>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_c6fb>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_c6fb::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<ExploreArg>>::construct_ExploreArg_ExploreArg_0(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_c6fb>::__complete(&raw mut guard);
        __allocator_destroy_a687(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_0b42(
    __alloc: *mut allocator<ExploreProbe>,
    __first: *mut ExploreProbe,
    __last: *mut ExploreProbe,
    mut __result: *mut ExploreProbe,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_bae3>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_bae3>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_bae3::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<ExploreProbe>>::construct_ExploreProbe_ExploreProbe_0(
                *__alloc, __result, iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_bae3>::__complete(&raw mut guard);
        __allocator_destroy_f033(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_4306(
    __alloc: *mut allocator<Fuzzer_TargetFlagEntry>,
    __first: *mut Fuzzer_TargetFlagEntry,
    __last: *mut Fuzzer_TargetFlagEntry,
    mut __result: *mut Fuzzer_TargetFlagEntry,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_5dd3>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_5dd3>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_5dd3::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<Fuzzer_TargetFlagEntry>>::construct_TargetFlagEntry_e58d(
                *__alloc, __result, iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_5dd3>::__complete(&raw mut guard);
        __allocator_destroy_5c9e(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_9f6f(
    __alloc: *mut allocator<GenContext>,
    __first: *mut GenContext,
    __last: *mut GenContext,
    mut __result: *mut GenContext,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_56d6>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_56d6>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_56d6::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<GenContext>>::construct_GenContext_GenContext_0(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_56d6>::__complete(&raw mut guard);
        __allocator_destroy_e796(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_78e6(
    __alloc: *mut allocator<JsonValue>,
    __first: *mut JsonValue,
    __last: *mut JsonValue,
    mut __result: *mut JsonValue,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_12e7>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_12e7>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_12e7::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<JsonValue>>::__Cr_construct_JsonValue_JsonValue_0_allocator_JsonValue_ref_JsonValue_ptr_JsonValue_f92fd(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_12e7>::__complete(&raw mut guard);
        __allocator_destroy_1db9(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_a757(
    __alloc: *mut allocator<OptionsBag>,
    __first: *mut OptionsBag,
    __last: *mut OptionsBag,
    mut __result: *mut OptionsBag,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_7114>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_7114>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_7114::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<OptionsBag>>::construct_OptionsBag_OptionsBag_0(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_7114>::__complete(&raw mut guard);
        __allocator_destroy_7ea2(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_30df(
    __alloc: *mut allocator<WasmSignature>,
    __first: *mut WasmSignature,
    __last: *mut WasmSignature,
    mut __result: *mut WasmSignature,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_c3c1>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_c3c1>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_c3c1::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<WasmSignature>>::construct_WasmSignature_WasmSignature_0(
                *__alloc, __result, iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_c3c1>::__complete(&raw mut guard);
        __allocator_destroy_2b26(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_3c60(
    __alloc: *mut allocator<pair_string_JsonValue>,
    __first: *mut pair_string_JsonValue,
    __last: *mut pair_string_JsonValue,
    mut __result: *mut pair_string_JsonValue,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_e3d9>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_e3d9>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_e3d9::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<pair_string_JsonValue>>::construct_4761(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_e3d9>::__complete(&raw mut guard);
        __allocator_destroy_a0e0(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_allocator_thread_thread_ptr(
    __alloc: *mut allocator<thread>,
    __first: *mut thread,
    __last: *mut thread,
    mut __result: *mut thread,
) {
    {
        let mut destruct_first = __result;
        let mut guard =
            rt::room!(__exception_guard_noexceptions<_AllocatorDestroyRangeReverse_allocator_thread_thread_ptr>);
        __Cr___make_exception_guard_T_135_366b1::<_AllocatorDestroyRangeReverse_allocator_thread_thread_ptr>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_allocator_thread_thread_ptr::new(
                __alloc,
                &raw mut destruct_first,
                &raw mut __result,
            ),
        );
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<thread>>::construct_thread_thread_0(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_noexceptions::<_AllocatorDestroyRangeReverse_allocator_thread_thread_ptr>::__complete(
            &raw mut guard,
        );
        __allocator_destroy_allocator_thread_f992(__alloc, __first, __last);
    }
}
