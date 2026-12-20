// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/adjacent_find.h, third_party/libc++/src/include/__algorithm/all_of.h, third_party/libc++/src/include/__algorithm/any_of.h, third_party/libc++/src/include/__algorithm/comp.h, third_party/libc++/src/include/__algorithm/copy.h, third_party/libc++/src/include/__algorithm/copy_if.h, third_party/libc++/src/include/__algorithm/copy_move_common.h, third_party/libc++/src/include/__algorithm/copy_n.h, third_party/libc++/src/include/__algorithm/count.h, third_party/libc++/src/include/__algorithm/count_if.h, third_party/libc++/src/include/__algorithm/equal.h, third_party/libc++/src/include/__algorithm/fill.h, third_party/libc++/src/include/__algorithm/fill_n.h, third_party/libc++/src/include/__algorithm/find.h, third_party/libc++/src/include/__algorithm/find_if.h, third_party/libc++/src/include/__algorithm/generate.h, third_party/libc++/src/include/__algorithm/inplace_merge.h, third_party/libc++/src/include/__algorithm/is_sorted.h, third_party/libc++/src/include/__algorithm/is_sorted_until.h, third_party/libc++/src/include/__algorithm/iter_swap.h, third_party/libc++/src/include/__algorithm/iterator_operations.h, third_party/libc++/src/include/__algorithm/lexicographical_compare.h, third_party/libc++/src/include/__algorithm/lower_bound.h, third_party/libc++/src/include/__algorithm/make_heap.h, third_party/libc++/src/include/__algorithm/min.h, third_party/libc++/src/include/__algorithm/mismatch.h, third_party/libc++/src/include/__algorithm/move.h, third_party/libc++/src/include/__algorithm/move_backward.h, third_party/libc++/src/include/__algorithm/partial_sort.h, third_party/libc++/src/include/__algorithm/pop_heap.h, third_party/libc++/src/include/__algorithm/push_heap.h, third_party/libc++/src/include/__algorithm/ranges_equal.h, third_party/libc++/src/include/__algorithm/search.h, third_party/libc++/src/include/__algorithm/set_intersection.h, third_party/libc++/src/include/__algorithm/sift_down.h, third_party/libc++/src/include/__algorithm/simd_utils.h, third_party/libc++/src/include/__algorithm/sort.h, third_party/libc++/src/include/__algorithm/sort_heap.h, third_party/libc++/src/include/__algorithm/stable_sort.h, third_party/libc++/src/include/__algorithm/transform.h, third_party/libc++/src/include/__algorithm/unique.h, third_party/libc++/src/include/__algorithm/upper_bound.h

use crate::imports::{__libcpp_verbose_abort, __sort_i8, assign_move_value};
use crate::include::cppgc::internal::pointer_policies::NoWriteBarrierPolicy;
use crate::include::cppgc::member::BasicMember;
use crate::include::v8_unwinder::MemoryRange;
use crate::lib::{algorithm, deque, tree};
use crate::lib::absl::time::time::{Time, lt};
use crate::lib::algorithm::{
    FindGenericClosureGCed, InOutResultBoolPtr, InOutResultI32PtrWrapIter, InOutResultStr, InOutResultStrWrapIterI8,
    InOutResultStrWrapIterU8, InOutResultU32WrapIter, IterOpsClassicAlgPolicy, LessVoid, LoadVectorClosure,
    SetIntersectionResultUsize, UnwrapIterImplFalse, UnwrapIterImplGCed, UnwrapIterImplU8BackInsertIterator,
    __buffered_inplace_merge, __copy_3, __copy_6, __copy_impl, __equal, __equal_impl_ptr, __equal_impl_ptr_equal_to_2,
    __equal_impl_str, __equal_iter_impl, __equal_to, __find_ptr_5, __half_positive, __in_out_result, __invert, __less,
    __load_vector, __make_heap, __move_backward_impl, __move_impl, __move_ptr_pair, __partial_sort, __rewrap_iter,
    __rewrap_range, __rotate, __sort_heap_ptr, __unwrap_iter, __unwrap_iter_2, __unwrap_iter_impl, __unwrap_range,
    __unwrap_range_2, for_each, lower_bound_with_comp, mismatch,
};
use crate::lib::bit::__bit_log2;
use crate::lib::bit_reference::{__bit_iterator, __bit_reference};
use crate::lib::deque::__deque_iterator;
use crate::lib::functional::{RangesEqualTo, __identity, identity};
use crate::lib::iterator::{
    __wrap_iter, back_insert_iterator, bidirectional_iterator_tag, eq_reverse_iterator, eq_wrap_iter,
    eq_wrap_iter_wrap_iter, forward_iterator_tag, ne, ne_wrap_iter, reverse_iterator, sub_wrap_iter,
    sub_wrap_iter_ptr_ptr,
};
use crate::lib::json::value::Value;
use crate::lib::map::{
    MapConstIteratorI32MachineRepresentation, MapConstIteratorInterpreterStateKey, ne_tree_const_iterator,
};
use crate::lib::memory::{
    __assume_valid_range, __assume_valid_range_ref, __construct_at, __destruct_n, allocator, unique_ptr_2,
};
use crate::lib::ranges::{BEGIN, END, SIZE};
use crate::lib::span::span;
use crate::lib::string::string;
use crate::lib::tree::{
    TreeNodeI32MachineRepresentation, TreeNodeInterpreterStateKey, __tree_const_iterator, __tree_node,
    eq_tree_const_iterator,
};
use crate::lib::type_traits::{
    __invoke_19, __invoke_closure_2, __invoke_closure_3, __invoke_closure_5, __invoke_closure_6, __invoke_equal_to,
    __invoke_equal_to_2, __invoke_float32, __invoke_fn_ref_2, __invoke_i8, __invoke_identity, __invoke_memory_range,
    __invoke_pair, __invoke_simd128, __invoke_void, __to_unsigned_like,
};
use crate::lib::utility::{PairU8SpanTestObject, make_pair, pair, swap_mut, swap_mut_4};
use crate::lib::vector::vector;
use crate::opaque::UntracedMemberTag;
use crate::src::codegen::machine_type::MachineRepresentation;
use crate::src::common::simd128::Simd128;
use crate::src::compiler::backend::instruction::{AllocatedOperand, InstructionOperand, LocationOperand};
use crate::src::compiler::turboshaft::graph::{Graph, OperationIterator};
use crate::src::compiler::turboshaft::operations::Operation;
use crate::src::copies::lib::algorithm::{__all_of_i8, __copy_u8_ptr, __find_first_not_set_i8};
use crate::src::copies::lib::type_traits::__invoke_usize;
use crate::src::copies::lib::utility::integer_sequence_32;
use crate::src::copies::lib::vector::VectorBool;
use crate::src::objects::intl_objects::NumberFormatSpan;
use crate::src::objects::tagged::TaggedObject;
use crate::src::utils::boxed_float::Float32;
use crate::src::wasm::wasm_code_manager::WasmCode;
use crate::src::wasm::wasm_debug::EntryValue;
use crate::test_::unittests::base::logging_unittest::TestClass1;
use crate::test_::unittests::compiler::gap_resolver_unittest::InterpreterStateKey;
use crate::test_::unittests::copies::base::small_vector_unittest::NonTrivial;
use crate::test_::unittests::copies::include::cppgc::member::eq_member_g_ced;
use crate::test_::unittests::copies::lib::type_traits::{
    __invoke_closure_allocated_operand, __invoke_closure_i32, __invoke_closure_location_operand,
    __invoke_closure_machine_representation, __invoke_closure_operation, __invoke_closure_regexp,
    __invoke_closure_wasm_code, __invoke_closure_wasm_code_2, __invoke_g_ced, __invoke_number_format_span,
    __invoke_string, __invoke_u8_span,
};
use crate::test_::unittests::heap::cppgc::member_unittest::GCed;
use crate::test_::unittests::objects::intl_unittest::eq;
use crate::test_::unittests::profiler::heap_snapshot_scopes_unittest::SnapshotScopeId;
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::FieldType;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::regexp_dfa::StateTransition;
use crate::third_party::fuzztest::src::fuzztest::internal::runtime::{
    FuzzTestFuzzerImplInput, HandleCrashClosure, OldSignalHandler,
};
use crate::third_party::fuzztest::src::fuzztest::internal::seed_seq::MakeSeedMaterialClosure;
use crate::third_party::re2::src::re2::regexp::Regexp;

#[inline]
pub unsafe fn __adjacent_find(
    mut __first: __wrap_iter<*mut string>,
    __last: __wrap_iter<*mut string>,
    __pred: __equal_to,
    __proj: __identity,
) -> __wrap_iter<*mut string> {
    if eq_wrap_iter::<string>(__first, __last) {
        return __first;
    }
    let mut i = __first;
    while !eq_wrap_iter::<string>(*__wrap_iter::<*mut string>::inc(&raw mut i), __last) {
        if __invoke_string(
            __pred,
            __invoke_identity::<*mut string>(__proj, __first.deref()),
            __invoke_identity::<*mut string>(__proj, i.deref()),
        ) {
            return __first;
        }
        __first = i;
    }
    i
}

#[inline]
pub unsafe fn adjacent_find_with_pred(
    __first: __wrap_iter<*mut usize>,
    __last: __wrap_iter<*mut usize>,
    __pred: __equal_to,
) -> __wrap_iter<*mut usize> {
    let proj = rt::room!(__identity);
    algorithm::__adjacent_find::<usize>(__first, __last, __pred, proj)
}

#[inline]
pub unsafe fn adjacent_find(
    __first: __wrap_iter<*mut usize>,
    __last: __wrap_iter<*mut usize>,
) -> __wrap_iter<*mut usize> {
    adjacent_find_with_pred(__first, __last, rt::zeroed!(__equal_to))
}

#[inline]
pub unsafe fn __all_of_i32(
    __first: *const i32,
    __last: *const i32,
    __pred: impl Fn(i32) -> bool + Copy,
    __proj: __identity,
) -> bool {
    let __negated_pred = move |__arg: i32| !__invoke_closure_6(__pred, __arg);
    !__any_of_i32(__first, __last, __negated_pred, __proj)
}

#[inline]
pub unsafe fn __all_of_float32(
    __first: *const Float32,
    __last: *const Float32,
    __pred: impl Fn(Float32) -> bool + Copy,
    __proj: __identity,
) -> bool {
    let __negated_pred = move |__arg: Float32| !__invoke_float32(__pred, __arg);
    !__any_of_float32(__first, __last, __negated_pred, __proj)
}

#[inline]
pub unsafe fn __all_of_simd128(
    __first: *const Simd128,
    __last: *const Simd128,
    __pred: impl Fn(Simd128) -> bool + Copy,
    __proj: __identity,
) -> bool {
    let __negated_pred = move |__arg: Simd128| !__invoke_simd128(__pred, __arg);
    !__any_of_simd128(__first, __last, __negated_pred, __proj)
}

#[inline]
pub unsafe fn __all_of_regexp(
    __first: *mut *mut Regexp,
    __last: *mut *mut Regexp,
    __pred: *mut Option<unsafe fn(*mut Regexp) -> bool>,
    __proj: *mut __identity,
) -> bool {
    let __negated_pred = move |__arg: *mut Regexp| !__invoke_fn_ref_2::<*mut Regexp>(*__pred, __arg);
    !__any_of_regexp(__first, __last, __negated_pred, __proj)
}

#[inline]
pub unsafe fn __all_of_wasm_code(
    __first: __wrap_iter<*mut *mut WasmCode>,
    __last: __wrap_iter<*mut *mut WasmCode>,
    __pred: impl Fn(*const WasmCode) -> bool + Copy,
    __proj: __identity,
) -> bool {
    let __negated_pred = move |__arg: *mut WasmCode| !__invoke_closure_wasm_code(__pred, __arg);
    !__any_of_wasm_code(__first, __last, __negated_pred, __proj)
}

#[inline]
pub unsafe fn all_of_i32(__first: *const i32, __last: *const i32, __pred: impl Fn(i32) -> bool + Copy) -> bool {
    let proj = rt::room!(__identity);
    __all_of_i32(__first, __last, __pred, proj)
}

#[inline]
pub unsafe fn all_of_float32(
    __first: *const Float32,
    __last: *const Float32,
    __pred: impl Fn(Float32) -> bool + Copy,
) -> bool {
    let proj = rt::room!(__identity);
    __all_of_float32(__first, __last, __pred, proj)
}

#[inline]
pub unsafe fn all_of_simd128(
    __first: *const Simd128,
    __last: *const Simd128,
    __pred: impl Fn(Simd128) -> bool + Copy,
) -> bool {
    let proj = rt::room!(__identity);
    __all_of_simd128(__first, __last, __pred, proj)
}

#[inline]
pub unsafe fn all_of_wasm_code(
    __first: __wrap_iter<*mut *mut WasmCode>,
    __last: __wrap_iter<*mut *mut WasmCode>,
    __pred: impl Fn(*const WasmCode) -> bool + Copy,
) -> bool {
    let proj = rt::room!(__identity);
    __all_of_wasm_code(__first, __last, __pred, proj)
}

#[inline]
pub unsafe fn __any_of_i32(
    __first: *const i32,
    __last: *const i32,
    __pred: impl Fn(i32) -> bool + Copy,
    __proj: __identity,
) -> bool {
    __find_if_i32_ptr_ref(__first, __last, __pred, __proj) != __last
}

#[inline]
pub unsafe fn __any_of_float32(
    __first: *const Float32,
    __last: *const Float32,
    __pred: impl Fn(Float32) -> bool + Copy,
    __proj: __identity,
) -> bool {
    __find_if_float32(__first, __last, __pred, __proj) != __last
}

#[inline]
pub unsafe fn __any_of_simd128(
    __first: *const Simd128,
    __last: *const Simd128,
    __pred: impl Fn(Simd128) -> bool + Copy,
    __proj: __identity,
) -> bool {
    __find_if_simd128(__first, __last, __pred, __proj) != __last
}

#[inline]
pub unsafe fn __any_of_regexp(
    __first: *mut *mut Regexp,
    __last: *mut *mut Regexp,
    __pred: impl Fn(*mut Regexp) -> bool + Copy,
    __proj: *mut __identity,
) -> bool {
    __find_if_regexp(__first, __last, __pred, __proj) != __last
}

#[inline]
pub unsafe fn __any_of_machine_representation(
    __first: MapConstIteratorI32MachineRepresentation,
    __last: MapConstIteratorI32MachineRepresentation,
    __pred: impl Fn(pair<MachineRepresentation, i32>) -> bool + Copy,
    __proj: __identity,
) -> bool {
    ne_tree_const_iterator::<MachineRepresentation, i32, TreeNodeI32MachineRepresentation>(
        __find_if_machine_representation(__first, __last, __pred, __proj),
        __last,
    )
}

#[inline]
pub unsafe fn __any_of_wasm_code(
    __first: __wrap_iter<*mut *mut WasmCode>,
    __last: __wrap_iter<*mut *mut WasmCode>,
    __pred: impl Fn(*mut WasmCode) -> bool + Copy,
    __proj: __identity,
) -> bool {
    !eq_wrap_iter::<*mut WasmCode>(__find_if_wasm_code(__first, __last, __pred, __proj), __last)
}

#[inline]
pub unsafe fn any_of(
    __first: MapConstIteratorI32MachineRepresentation,
    __last: MapConstIteratorI32MachineRepresentation,
    __pred: impl Fn(pair<MachineRepresentation, i32>) -> bool + Copy,
) -> bool {
    let proj = rt::room!(__identity);
    __any_of_machine_representation(__first, __last, __pred, proj)
}

impl __equal_to {
    #[inline]
    pub unsafe fn call_u8_u8(self, __x: u8, __y: u8) -> bool { __x == __y }

    #[inline]
    pub unsafe fn call_test_class1(self, __x: TestClass1, __y: TestClass1) -> bool { __x.eq(__y) }

    #[inline]
    pub unsafe fn call_number_format_span(self, __x: *const NumberFormatSpan, __y: *const NumberFormatSpan) -> bool {
        eq(__x, __y)
    }

    #[inline]
    pub unsafe fn call_object(self, __x: TaggedObject, __y: TaggedObject) -> bool { __x.base.eq(__y.base) }
}

impl LessVoid {
    #[inline]
    pub unsafe fn call_time(self, __lhs: Time, __rhs: Time) -> bool { lt(__lhs, __rhs) }

    #[inline]
    pub unsafe fn call_snapshot_scope_id(self, __lhs: SnapshotScopeId, __rhs: SnapshotScopeId) -> bool {
        __lhs.lt(__rhs)
    }

    #[inline]
    pub unsafe fn call_object(self, __lhs: TaggedObject, __rhs: TaggedObject) -> bool { __lhs.base.lt(__rhs.base) }
}

impl __copy_impl {
    #[inline]
    pub unsafe fn call_bool(
        self,
        mut __first: *const bool,
        __last: *const bool,
        mut __result: __bit_iterator<VectorBool, false, *mut usize>,
    ) -> InOutResultBoolPtr {
        while __first != __last {
            __bit_reference::<VectorBool>::assign(&mut __result.deref(), *__first);
            __first = __first.add(1);
            __bit_iterator::<VectorBool, false, *mut usize>::inc(&raw mut __result);
        }
        InOutResultBoolPtr { __in: __first, __out: __result }
    }

    #[inline]
    pub unsafe fn call_u16(
        self,
        mut __first: *const i8,
        __last: *const i8,
        mut __result: *mut u16,
    ) -> __in_out_result<*const i8, *mut u16> {
        while __first != __last {
            *__result = *__first as u16;
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result::<*const i8, *mut u16> { __in: __first, __out: __result }
    }

    #[inline]
    pub unsafe fn call_u8_back_insert_iterator(
        self,
        mut __first: *const u8,
        __last: *const u8,
        mut __result: back_insert_iterator<vector<u8, allocator<u8>>>,
    ) -> InOutResultStr {
        while __first != __last {
            back_insert_iterator::<vector<u8, allocator<u8>>>::assign_copy_3(
                back_insert_iterator::<vector<u8, allocator<u8>>>::deref(&raw mut __result),
                *__first,
            );
            __first = __first.add(1);
        }
        InOutResultStr { __in: __first, __out: __result }
    }
}

#[inline]
pub unsafe fn __copy_u16(
    __first: *const i8,
    __last: *const i8,
    __result: *mut u16,
) -> __in_out_result<*const i8, *mut u16> {
    __copy_move_unwrap_iters_u16(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_u8(
    __first: *const u8,
    __last: *const u8,
    __result: back_insert_iterator<vector<u8, allocator<u8>>>,
) -> InOutResultStr {
    __copy_move_unwrap_iters_u8(__first, __last, __result)
}

#[inline]
pub unsafe fn copy_u16(__first: *const i8, __last: *const i8, __result: *mut u16) -> *mut u16 {
    __copy_u16(__first, __last, __result).__out
}

#[inline]
pub unsafe fn copy_u8_vector(
    __first: *const u8,
    __last: *const u8,
    __result: back_insert_iterator<vector<u8, allocator<u8>>>,
) -> back_insert_iterator<vector<u8, allocator<u8>>> {
    __copy_u8(__first, __last, __result).__out
}

#[inline]
pub unsafe fn copy_i32(
    __first: *const NonTrivial,
    __last: *const NonTrivial,
    __result: *mut NonTrivial,
) -> *mut NonTrivial {
    __copy_3::<*const NonTrivial, NonTrivial>(__first, __last, __result).__out
}

#[inline]
pub unsafe fn copy_u8_ptr(
    __first: __wrap_iter<*mut u8>,
    __last: __wrap_iter<*mut u8>,
    __result: __wrap_iter<*mut u8>,
) -> __wrap_iter<*mut u8> {
    __copy_u8_ptr(__first, __last, __result).__out
}

#[inline]
pub unsafe fn __copy_if_i8(
    mut __first: __wrap_iter<*const i8>,
    __last: __wrap_iter<*const i8>,
    mut __result: back_insert_iterator<vector<i8, allocator<i8>>>,
    __pred: impl Fn(i8) -> bool + Copy,
    __proj: *mut __identity,
) -> InOutResultStrWrapIterI8 {
    while !eq_wrap_iter_wrap_iter::<i8>(__first, __last) {
        if __invoke_closure_5(__pred, *__invoke_identity::<*const i8>(*__proj, __first.deref())) {
            back_insert_iterator::<vector<i8, allocator<i8>>>::assign_copy_3(
                back_insert_iterator::<vector<i8, allocator<i8>>>::deref(&raw mut __result),
                *__first.deref(),
            );
        }
        __wrap_iter::<*const i8>::inc(&raw mut __first);
    }
    InOutResultStrWrapIterI8 { __in: __first, __out: __result }
}

#[inline]
pub unsafe fn __copy_if_i32(
    mut __first: __wrap_iter<*const i32>,
    __last: __wrap_iter<*const i32>,
    mut __result: back_insert_iterator<vector<i32, allocator<i32>>>,
    __pred: impl Fn(i32) -> bool + Copy,
    __proj: *mut __identity,
) -> InOutResultI32PtrWrapIter {
    while !eq_wrap_iter_wrap_iter::<i32>(__first, __last) {
        if __invoke_closure_6(__pred, *__invoke_identity::<*const i32>(*__proj, __first.deref())) {
            back_insert_iterator::<vector<i32, allocator<i32>>>::assign_copy_2(
                back_insert_iterator::<vector<i32, allocator<i32>>>::deref(&raw mut __result),
                *__first.deref(),
            );
        }
        __wrap_iter::<*const i32>::inc(&raw mut __first);
    }
    InOutResultI32PtrWrapIter { __in: __first, __out: __result }
}

#[inline]
pub unsafe fn __copy_if_u8(
    mut __first: __wrap_iter<*const u8>,
    __last: __wrap_iter<*const u8>,
    mut __result: back_insert_iterator<vector<u8, allocator<u8>>>,
    __pred: impl Fn(u8) -> bool + Copy,
    __proj: *mut __identity,
) -> InOutResultStrWrapIterU8 {
    while !eq_wrap_iter_wrap_iter::<u8>(__first, __last) {
        if __invoke_closure_2(__pred, *__invoke_identity::<*const u8>(*__proj, __first.deref())) {
            back_insert_iterator::<vector<u8, allocator<u8>>>::assign_copy_3(
                back_insert_iterator::<vector<u8, allocator<u8>>>::deref(&raw mut __result),
                *__first.deref(),
            );
        }
        __wrap_iter::<*const u8>::inc(&raw mut __first);
    }
    InOutResultStrWrapIterU8 { __in: __first, __out: __result }
}

#[inline]
pub unsafe fn __copy_if_u32(
    mut __first: __wrap_iter<*const u32>,
    __last: __wrap_iter<*const u32>,
    mut __result: back_insert_iterator<vector<u32, allocator<u32>>>,
    __pred: impl Fn(u32) -> bool + Copy,
    __proj: *mut __identity,
) -> InOutResultU32WrapIter {
    while !eq_wrap_iter_wrap_iter::<u32>(__first, __last) {
        if __invoke_closure_3(__pred, *__invoke_identity::<*const u32>(*__proj, __first.deref())) {
            back_insert_iterator::<vector<u32, allocator<u32>>>::assign_copy_2(
                back_insert_iterator::<vector<u32, allocator<u32>>>::deref(&raw mut __result),
                *__first.deref(),
            );
        }
        __wrap_iter::<*const u32>::inc(&raw mut __first);
    }
    InOutResultU32WrapIter { __in: __first, __out: __result }
}

#[inline]
pub unsafe fn copy_if_i8(
    __first: __wrap_iter<*const i8>,
    __last: __wrap_iter<*const i8>,
    __result: back_insert_iterator<vector<i8, allocator<i8>>>,
    __pred: impl Fn(i8) -> bool + Copy,
) -> back_insert_iterator<vector<i8, allocator<i8>>> {
    let mut proj = rt::room!(__identity);
    __copy_if_i8(__first, __last, __result, __pred, &raw mut proj).__out
}

#[inline]
pub unsafe fn copy_if_i32(
    __first: __wrap_iter<*const i32>,
    __last: __wrap_iter<*const i32>,
    __result: back_insert_iterator<vector<i32, allocator<i32>>>,
    __pred: impl Fn(i32) -> bool + Copy,
) -> back_insert_iterator<vector<i32, allocator<i32>>> {
    let mut proj = rt::room!(__identity);
    __copy_if_i32(__first, __last, __result, __pred, &raw mut proj).__out
}

#[inline]
pub unsafe fn copy_if_u8(
    __first: __wrap_iter<*const u8>,
    __last: __wrap_iter<*const u8>,
    __result: back_insert_iterator<vector<u8, allocator<u8>>>,
    __pred: impl Fn(u8) -> bool + Copy,
) -> back_insert_iterator<vector<u8, allocator<u8>>> {
    let mut proj = rt::room!(__identity);
    __copy_if_u8(__first, __last, __result, __pred, &raw mut proj).__out
}

#[inline]
pub unsafe fn copy_if_u32(
    __first: __wrap_iter<*const u32>,
    __last: __wrap_iter<*const u32>,
    __result: back_insert_iterator<vector<u32, allocator<u32>>>,
    __pred: impl Fn(u32) -> bool + Copy,
) -> back_insert_iterator<vector<u32, allocator<u32>>> {
    let mut proj = rt::room!(__identity);
    __copy_if_u32(__first, __last, __result, __pred, &raw mut proj).__out
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_bool(
    __first: *const bool,
    __last: *const bool,
    __out_first: __bit_iterator<VectorBool, false, *mut usize>,
) -> InOutResultBoolPtr {
    let range = __unwrap_range::<*const bool>(__first, __last);
    let result = rt::zeroed!(__copy_impl).call_bool(
        range.first,
        range.second,
        __unwrap_iter_2::<
            __bit_iterator<VectorBool, false, *mut usize>,
            __bit_iterator<VectorBool, false, *mut usize>,
            UnwrapIterImplFalse<__bit_iterator<VectorBool, false, *mut usize>>,
        >(__out_first),
    );
    InOutResultBoolPtr {
        __in: __rewrap_range::<*const bool, *const bool, __unwrap_iter_impl<*const bool>>(__first, result.__in),
        __out: __rewrap_iter::<
            __bit_iterator<VectorBool, false, *mut usize>,
            __bit_iterator<VectorBool, false, *mut usize>,
            UnwrapIterImplFalse<__bit_iterator<VectorBool, false, *mut usize>>,
        >(__out_first, result.__out),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_u16(
    __first: *const i8,
    __last: *const i8,
    __out_first: *mut u16,
) -> __in_out_result<*const i8, *mut u16> {
    let range = __unwrap_range::<*const i8>(__first, __last);
    let result = rt::zeroed!(__copy_impl).call_u16(range.first, range.second, __unwrap_iter::<*mut u16>(__out_first));
    __in_out_result::<*const i8, *mut u16> {
        __in: __rewrap_range::<*const i8, *const i8, __unwrap_iter_impl<*const i8>>(__first, result.__in),
        __out: __rewrap_iter::<*mut u16, *mut u16, __unwrap_iter_impl<*mut u16>>(__out_first, result.__out),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_u8(
    __first: *const u8,
    __last: *const u8,
    __out_first: back_insert_iterator<vector<u8, allocator<u8>>>,
) -> InOutResultStr {
    let range = __unwrap_range::<*const u8>(__first, __last);
    let result = rt::zeroed!(__copy_impl).call_u8_back_insert_iterator(
        range.first,
        range.second,
        __unwrap_iter_2::<
            back_insert_iterator<vector<u8, allocator<u8>>>,
            back_insert_iterator<vector<u8, allocator<u8>>>,
            UnwrapIterImplU8BackInsertIterator,
        >(__out_first),
    );
    InOutResultStr {
        __in: __rewrap_range::<*const u8, *const u8, __unwrap_iter_impl<*const u8>>(__first, result.__in),
        __out: __rewrap_iter::<
            back_insert_iterator<vector<u8, allocator<u8>>>,
            back_insert_iterator<vector<u8, allocator<u8>>>,
            UnwrapIterImplU8BackInsertIterator,
        >(__out_first, result.__out),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_value_move_backward_impl(
    __first: *mut Value,
    __last: *mut Value,
    __out_first: *mut Value,
) -> __in_out_result<*mut Value, *mut Value> {
    let range = __unwrap_range::<*mut Value>(__first, __last);
    let result = rt::zeroed!(__move_backward_impl).call_value(
        range.first,
        range.second,
        __unwrap_iter::<*mut Value>(__out_first),
    );
    __in_out_result::<*mut Value, *mut Value> {
        __in: __rewrap_range::<*mut Value, *mut Value, __unwrap_iter_impl<*mut Value>>(__first, result.__in),
        __out: __rewrap_iter::<*mut Value, *mut Value, __unwrap_iter_impl<*mut Value>>(__out_first, result.__out),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_value_move_impl(
    __first: *mut Value,
    __last: *mut Value,
    __out_first: *mut Value,
) -> __in_out_result<*mut Value, *mut Value> {
    let range = __unwrap_range::<*mut Value>(__first, __last);
    let result =
        rt::zeroed!(__move_impl).call_value(range.first, range.second, __unwrap_iter::<*mut Value>(__out_first));
    __in_out_result::<*mut Value, *mut Value> {
        __in: __rewrap_range::<*mut Value, *mut Value, __unwrap_iter_impl<*mut Value>>(__first, result.__in),
        __out: __rewrap_iter::<*mut Value, *mut Value, __unwrap_iter_impl<*mut Value>>(__out_first, result.__out),
    }
}

#[inline]
pub unsafe fn __copy_n(
    __first: __wrap_iter<*const FieldType>,
    __n: isize,
    __result: *mut FieldType,
) -> __in_out_result<__wrap_iter<*const FieldType>, *mut FieldType> {
    if __n <= 0 {
        return __in_out_result::<__wrap_iter<*const FieldType>, *mut FieldType> { __in: __first, __out: __result };
    }
    __copy_6::<__wrap_iter<*const FieldType>, FieldType, 29>(__first, __first.add(__n), __result)
}

/// generic implementation
#[inline]
pub unsafe fn __count_instruction_operand(
    mut __first: *const InstructionOperand,
    __last: *const InstructionOperand,
    __value: *const InstructionOperand,
    __proj: __identity,
) -> isize {
    let mut r: isize = 0;
    while __first != __last {
        if InstructionOperand::eq(__invoke_identity::<*const InstructionOperand>(__proj, __first), __value) {
            r = r.wrapping_add(1);
        }
        __first = __first.add(1);
    }
    r
}

#[inline]
pub unsafe fn __count_i32_deque_iterator(
    mut __first: __deque_iterator<i32, *mut i32, *mut *mut i32>,
    __last: __deque_iterator<i32, *mut i32, *mut *mut i32>,
    __value: *const i32,
    __proj: __identity,
) -> isize {
    let mut r: isize = 0;
    while !deque::eq::<i32>(__first, __last) {
        if *__invoke_identity::<*mut i32>(__proj, __first.deref()) == *__value {
            r = r.wrapping_add(1);
        }
        __deque_iterator::<i32, *mut i32, *mut *mut i32>::inc::<128>(&raw mut __first);
    }
    r
}

#[inline]
pub unsafe fn __count_i8(
    mut __first: __wrap_iter<*mut i8>,
    __last: __wrap_iter<*mut i8>,
    __value: *const i8,
    __proj: __identity,
) -> isize {
    let mut r: isize = 0;
    while !eq_wrap_iter::<i8>(__first, __last) {
        if *__invoke_identity::<*mut i8>(__proj, __first.deref()) == *__value {
            r = r.wrapping_add(1);
        }
        __wrap_iter::<*mut i8>::inc(&raw mut __first);
    }
    r
}

#[inline]
pub unsafe fn __count_i32_ptr(
    mut __first: __wrap_iter<*mut i32>,
    __last: __wrap_iter<*mut i32>,
    __value: *const i32,
    __proj: __identity,
) -> isize {
    let mut r: isize = 0;
    while !eq_wrap_iter::<i32>(__first, __last) {
        if *__invoke_identity::<*mut i32>(__proj, __first.deref()) == *__value {
            r = r.wrapping_add(1);
        }
        __wrap_iter::<*mut i32>::inc(&raw mut __first);
    }
    r
}

#[inline]
pub unsafe fn __count_void(
    mut __first: __wrap_iter<*mut *mut rt::c_void>,
    __last: __wrap_iter<*mut *mut rt::c_void>,
    __value: *const *mut rt::c_void,
    __proj: __identity,
) -> isize {
    let mut r: isize = 0;
    while !eq_wrap_iter::<*mut rt::c_void>(__first, __last) {
        if *__invoke_identity::<*mut *mut rt::c_void>(__proj, __first.deref()) == *__value {
            r = r.wrapping_add(1);
        }
        __wrap_iter::<*mut *mut rt::c_void>::inc(&raw mut __first);
    }
    r
}

#[inline]
pub unsafe fn __count_if(
    mut __first: OperationIterator<*mut Graph>,
    __last: OperationIterator<*mut Graph>,
    __pred: impl Fn(*const Operation) -> bool + Copy,
    __proj: __identity,
) -> isize {
    let mut counter: isize = 0;
    while __first.ne(__last) {
        if __invoke_closure_operation(
            __pred,
            __invoke_identity::<*mut Operation>(__proj, OperationIterator::<*mut Graph>::deref(&raw mut __first)),
        ) {
            counter = counter.wrapping_add(1);
        }
        OperationIterator::<*mut Graph>::inc(&raw mut __first);
    }
    counter
}

#[inline]
pub unsafe fn count_if(
    __first: OperationIterator<*mut Graph>,
    __last: OperationIterator<*mut Graph>,
    __pred: impl Fn(*const Operation) -> bool + Copy,
) -> isize {
    let proj = rt::room!(__identity);
    __count_if(__first, __last, __pred, proj)
}

#[inline]
pub unsafe fn __equal_iter_impl_number_format_span(
    mut __first1: *const NumberFormatSpan,
    __last1: *const NumberFormatSpan,
    mut __first2: *const NumberFormatSpan,
    __pred: *mut __equal_to,
    __proj1: *mut __identity,
    __proj2: *mut __identity,
) -> bool {
    while __first1 != __last1 {
        if !__invoke_number_format_span(
            *__pred,
            __invoke_identity::<*const NumberFormatSpan>(*__proj1, __first1),
            __invoke_identity::<*const NumberFormatSpan>(*__proj2, __first2),
        ) {
            return false;
        }
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    true
}

#[inline]
pub unsafe fn __equal_iter_impl_interpreter_state_key(
    mut __first1: MapConstIteratorInterpreterStateKey,
    __last1: MapConstIteratorInterpreterStateKey,
    mut __first2: MapConstIteratorInterpreterStateKey,
    __pred: __equal_to,
    __proj1: __identity,
    __proj2: __identity,
) -> bool {
    while ne_tree_const_iterator::<InterpreterStateKey, InterpreterStateKey, TreeNodeInterpreterStateKey>(
        __first1, __last1,
    ) {
        if !__invoke_pair::<
            *const pair<InterpreterStateKey, InterpreterStateKey>,
            InterpreterStateKey,
            InterpreterStateKey,
        >(
            __pred,
            __invoke_identity::<*const pair<InterpreterStateKey, InterpreterStateKey>>(
                __proj1,
                MapConstIteratorInterpreterStateKey::deref(&raw const __first1),
            ),
            __invoke_identity::<*const pair<InterpreterStateKey, InterpreterStateKey>>(
                __proj2,
                MapConstIteratorInterpreterStateKey::deref(&raw const __first2),
            ),
        ) {
            return false;
        }
        MapConstIteratorInterpreterStateKey::inc(&raw mut __first1);
        MapConstIteratorInterpreterStateKey::inc(&raw mut __first2);
    }
    true
}

#[inline]
pub unsafe fn equal_with_pred_str(
    __first1: *const u8,
    __last1: *const u8,
    __first2: __wrap_iter<*const u8>,
    __pred: __equal_to,
) -> bool {
    let proj = rt::room!(__identity);
    __equal_iter_impl::<u8, __equal_to, __identity>(
        __unwrap_iter::<*const u8>(__first1),
        __unwrap_iter::<*const u8>(__last1),
        __unwrap_iter_2::<__wrap_iter<*const u8>, *const u8, __unwrap_iter_impl<__wrap_iter<*const u8>>>(__first2),
        __pred,
        proj,
        proj,
    )
}

#[inline]
pub unsafe fn equal_with_pred_interpreter_state_key(
    __first1: MapConstIteratorInterpreterStateKey,
    __last1: MapConstIteratorInterpreterStateKey,
    __first2: MapConstIteratorInterpreterStateKey,
    __pred: __equal_to,
) -> bool {
    let proj = rt::room!(__identity);
    __equal_iter_impl_interpreter_state_key(
        __unwrap_iter_2::<
            MapConstIteratorInterpreterStateKey,
            MapConstIteratorInterpreterStateKey,
            UnwrapIterImplFalse<MapConstIteratorInterpreterStateKey>,
        >(__first1),
        __unwrap_iter_2::<
            MapConstIteratorInterpreterStateKey,
            MapConstIteratorInterpreterStateKey,
            UnwrapIterImplFalse<MapConstIteratorInterpreterStateKey>,
        >(__last1),
        __unwrap_iter_2::<
            MapConstIteratorInterpreterStateKey,
            MapConstIteratorInterpreterStateKey,
            UnwrapIterImplFalse<MapConstIteratorInterpreterStateKey>,
        >(__first2),
        __pred,
        proj,
        proj,
    )
}

#[inline]
pub unsafe fn equal_with_pred_number_format_span(
    __first1: __wrap_iter<*const NumberFormatSpan>,
    __last1: __wrap_iter<*const NumberFormatSpan>,
    __first2: __wrap_iter<*const NumberFormatSpan>,
    mut __pred: __equal_to,
) -> bool {
    let mut proj = rt::room!(__identity);
    __equal_iter_impl_number_format_span(
        __unwrap_iter_2::<
            __wrap_iter<*const NumberFormatSpan>,
            *const NumberFormatSpan,
            __unwrap_iter_impl<__wrap_iter<*const NumberFormatSpan>>,
        >(__first1),
        __unwrap_iter_2::<
            __wrap_iter<*const NumberFormatSpan>,
            *const NumberFormatSpan,
            __unwrap_iter_impl<__wrap_iter<*const NumberFormatSpan>>,
        >(__last1),
        __unwrap_iter_2::<
            __wrap_iter<*const NumberFormatSpan>,
            *const NumberFormatSpan,
            __unwrap_iter_impl<__wrap_iter<*const NumberFormatSpan>>,
        >(__first2),
        &raw mut __pred,
        &raw mut proj,
        &raw mut proj,
    )
}

#[inline]
pub unsafe fn equal_str(__first1: *const u8, __last1: *const u8, __first2: __wrap_iter<*const u8>) -> bool {
    equal_with_pred_str(__first1, __last1, __first2, rt::zeroed!(__equal_to))
}

#[inline]
pub unsafe fn equal_interpreter_state_key(
    __first1: MapConstIteratorInterpreterStateKey,
    __last1: MapConstIteratorInterpreterStateKey,
    __first2: MapConstIteratorInterpreterStateKey,
) -> bool {
    equal_with_pred_interpreter_state_key(__first1, __last1, __first2, rt::zeroed!(__equal_to))
}

#[inline]
pub unsafe fn equal_number_format_span(
    __first1: __wrap_iter<*const NumberFormatSpan>,
    __last1: __wrap_iter<*const NumberFormatSpan>,
    __first2: __wrap_iter<*const NumberFormatSpan>,
) -> bool {
    equal_with_pred_number_format_span(__first1, __last1, __first2, rt::zeroed!(__equal_to))
}

#[inline]
pub unsafe fn equal_ptr_entry_value(
    __first1: *const EntryValue,
    __last1: *const EntryValue,
    __first2: *const EntryValue,
    __last2: *const EntryValue,
    mut __pred: __equal_to,
) -> bool {
    if rt::ptr_diff(__last1, __first1) != rt::ptr_diff(__last2, __first2) {
        return false;
    }
    let mut proj = rt::room!(__identity);
    __equal_impl_ptr::<*const EntryValue, *const EntryValue, *mut __equal_to, *mut __identity, __equal_to>(
        __unwrap_iter::<*const EntryValue>(__first1),
        __unwrap_iter::<*const EntryValue>(__last1),
        __unwrap_iter::<*const EntryValue>(__first2),
        __unwrap_iter::<*const EntryValue>(__last2),
        &raw mut __pred,
        &raw mut proj,
        &raw mut proj,
    )
}

#[inline]
pub unsafe fn equal_ptr_i32(
    __first1: *mut i32,
    __last1: *mut i32,
    __first2: __wrap_iter<*const i32>,
    __last2: __wrap_iter<*const i32>,
    __pred: __equal_to,
) -> bool {
    if rt::ptr_diff(__last1, __first1) != sub_wrap_iter::<i32>(__last2, __first2) {
        return false;
    }
    let proj = rt::room!(__identity);
    __equal_impl_ptr_equal_to_2::<i32>(
        __unwrap_iter::<*mut i32>(__first1),
        __unwrap_iter::<*mut i32>(__last1),
        __unwrap_iter_2::<__wrap_iter<*const i32>, *const i32, __unwrap_iter_impl<__wrap_iter<*const i32>>>(__first2),
        __unwrap_iter_2::<__wrap_iter<*const i32>, *const i32, __unwrap_iter_impl<__wrap_iter<*const i32>>>(__last2),
        __pred,
        proj,
        proj,
    )
}

#[inline]
pub unsafe fn equal_entry_value(
    __first1: *const EntryValue,
    __last1: *const EntryValue,
    __first2: *const EntryValue,
    __last2: *const EntryValue,
) -> bool {
    equal_ptr_entry_value(__first1, __last1, __first2, __last2, rt::zeroed!(__equal_to))
}

#[inline]
pub unsafe fn __fill(__first: *mut u32, __last: *mut u32, __value: *const i32) -> *mut u32 {
    __fill_n(__first, rt::ptr_diff(__last, __first), __value)
}

#[inline]
pub unsafe fn fill(__first: *mut u32, __last: *mut u32, __value: *const i32) { __fill(__first, __last, __value); }

// fill_n isn't specialized for std::memset, because the compiler already optimizes the loop to a call to std::memset.

#[inline]
pub unsafe fn __fill_n(mut __first: *mut u32, mut __n: isize, __value: *const i32) -> *mut u32 {
    while __n > 0 {
        *__first = *__value as u32;
        __first = __first.add(1);
        __n -= 1;
    }
    __first
}

/// generic implementation
#[inline]
pub unsafe fn __find_generic(
    __first: *const BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>,
    __last: *const BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>,
    __value: *const *const GCed,
    __proj: __identity,
) -> *const BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy> {
    __find_if_g_ced(__first, __last, &mut FindGenericClosureGCed { __value, _of: std::marker::PhantomData }, __proj)
}

impl FindGenericClosureGCed {
    #[inline]
    pub unsafe fn call_g_ced(
        this: *const Self,
        __val: *const BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>,
    ) -> bool {
        eq_member_g_ced(__val, *(*this).__value)
    }
}

#[inline]
pub unsafe fn __find(
    __first: *const BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>,
    __last: *const BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>,
    __value: *const *const GCed,
    __proj: __identity,
) -> *const BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy> {
    __find_generic(__first, __last, __value, __proj)
}

/// public API
#[inline]
pub unsafe fn find_i32(__first: *mut i32, __last: *mut i32, __value: i32) -> *mut i32 {
    let proj = rt::room!(__identity);
    __rewrap_iter::<*mut i32, *mut i32, __unwrap_iter_impl<*mut i32>>(
        __first,
        __find_ptr_5::<i32>(__unwrap_iter::<*mut i32>(__first), __unwrap_iter::<*mut i32>(__last), __value, proj),
    )
}

#[inline]
pub unsafe fn find_g_ced(
    __first: __wrap_iter<*const BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>>,
    __last: __wrap_iter<*const BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>>,
    __value: *const *const GCed,
) -> __wrap_iter<*const BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>> {
    let proj = rt::room!(__identity);
    __rewrap_iter::<
        __wrap_iter<*const BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>>,
        *const BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>,
        UnwrapIterImplGCed,
    >(
        __first,
        __find(
            __unwrap_iter_2::<
                __wrap_iter<*const BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>>,
                *const BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>,
                UnwrapIterImplGCed,
            >(__first),
            __unwrap_iter_2::<
                __wrap_iter<*const BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>>,
                *const BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>,
                UnwrapIterImplGCed,
            >(__last),
            __value,
            proj,
        ),
    )
}

#[inline]
pub unsafe fn __find_if_g_ced(
    mut __first: *const BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>,
    mut __last: *const BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>,
    __pred: *mut FindGenericClosureGCed,
    __proj: __identity,
) -> *const BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy> {
    __assume_valid_range_ref::<*const BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>>(
        &raw mut __first,
        &raw mut __last,
    );
    while __first != __last {
        if __invoke_g_ced(
            __pred,
            __invoke_identity::<*const BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>>(__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_i32_ptr_ref(
    mut __first: *const i32,
    mut __last: *const i32,
    __pred: impl Fn(i32) -> bool + Copy,
    __proj: __identity,
) -> *const i32 {
    __assume_valid_range_ref::<*const i32>(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __invoke_closure_6(__pred, *__invoke_identity::<*const i32>(__proj, __first)) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_float32(
    mut __first: *const Float32,
    mut __last: *const Float32,
    __pred: impl Fn(Float32) -> bool + Copy,
    __proj: __identity,
) -> *const Float32 {
    __assume_valid_range_ref::<*const Float32>(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __invoke_float32(__pred, *__invoke_identity::<*const Float32>(__proj, __first)) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_simd128(
    mut __first: *const Simd128,
    mut __last: *const Simd128,
    __pred: impl Fn(Simd128) -> bool + Copy,
    __proj: __identity,
) -> *const Simd128 {
    __assume_valid_range_ref::<*const Simd128>(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __invoke_simd128(__pred, *__invoke_identity::<*const Simd128>(__proj, __first)) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_old_signal_handler(
    mut __first: *mut OldSignalHandler,
    mut __last: *mut OldSignalHandler,
    __pred: *mut HandleCrashClosure,
    __proj: __identity,
) -> *mut OldSignalHandler {
    __assume_valid_range_ref::<*mut OldSignalHandler>(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __invoke_19::<HandleCrashClosure, OldSignalHandler, bool, 0, (), ()>(
            __pred,
            __invoke_identity::<*mut OldSignalHandler>(__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_i32_ptr(
    mut __first: *mut i32,
    mut __last: *mut i32,
    __pred: impl Fn(i32) -> bool + Copy,
    __proj: __identity,
) -> *mut i32 {
    __assume_valid_range_ref::<*mut i32>(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __invoke_closure_6(__pred, *__invoke_identity::<*mut i32>(__proj, __first)) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_regexp(
    mut __first: *mut *mut Regexp,
    mut __last: *mut *mut Regexp,
    __pred: impl Fn(*mut Regexp) -> bool + Copy,
    __proj: *mut __identity,
) -> *mut *mut Regexp {
    __assume_valid_range_ref::<*mut *mut Regexp>(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __invoke_closure_regexp(__pred, *__invoke_identity::<*mut *mut Regexp>(*__proj, __first)) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_machine_representation(
    mut __first: MapConstIteratorI32MachineRepresentation,
    __last: MapConstIteratorI32MachineRepresentation,
    __pred: impl Fn(pair<MachineRepresentation, i32>) -> bool + Copy,
    __proj: __identity,
) -> MapConstIteratorI32MachineRepresentation {
    while ne_tree_const_iterator::<MachineRepresentation, i32, TreeNodeI32MachineRepresentation>(__first, __last) {
        if __invoke_closure_machine_representation(
            __pred,
            *__invoke_identity::<*const pair<MachineRepresentation, i32>>(
                __proj,
                MapConstIteratorI32MachineRepresentation::deref(&raw const __first),
            ),
        ) {
            break;
        }
        MapConstIteratorI32MachineRepresentation::inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_i8(
    mut __first: __wrap_iter<*mut i8>,
    mut __last: __wrap_iter<*mut i8>,
    __pred: impl Fn(u8) -> bool + Copy,
    __proj: __identity,
) -> __wrap_iter<*mut i8> {
    __assume_valid_range::<*mut i8>(&raw mut __first, &raw mut __last);
    while !eq_wrap_iter::<i8>(__first, __last) {
        if __invoke_i8(__pred, *__invoke_identity::<*mut i8>(__proj, __first.deref())) {
            break;
        }
        __wrap_iter::<*mut i8>::inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_allocated_operand(
    mut __first: __wrap_iter<*const AllocatedOperand>,
    mut __last: __wrap_iter<*const AllocatedOperand>,
    __pred: impl Fn(*const AllocatedOperand) -> bool + Copy,
    __proj: __identity,
) -> __wrap_iter<*const AllocatedOperand> {
    __assume_valid_range::<*const AllocatedOperand>(&raw mut __first, &raw mut __last);
    while !eq_wrap_iter_wrap_iter::<AllocatedOperand>(__first, __last) {
        if __invoke_closure_allocated_operand(
            __pred,
            __invoke_identity::<*const AllocatedOperand>(__proj, __first.deref()),
        ) {
            break;
        }
        __wrap_iter::<*const AllocatedOperand>::inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_i32_pair(
    mut __first: __wrap_iter<*mut pair<i32, i32>>,
    mut __last: __wrap_iter<*mut pair<i32, i32>>,
    __pred: impl Fn(pair<i32, i32>) -> bool + Copy,
    __proj: __identity,
) -> __wrap_iter<*mut pair<i32, i32>> {
    __assume_valid_range::<*mut pair<i32, i32>>(&raw mut __first, &raw mut __last);
    while !eq_wrap_iter::<pair<i32, i32>>(__first, __last) {
        if __invoke_closure_i32(__pred, *__invoke_identity::<*mut pair<i32, i32>>(__proj, __first.deref())) {
            break;
        }
        __wrap_iter::<*mut pair<i32, i32>>::inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_location_operand(
    mut __first: __wrap_iter<*mut pair<LocationOperand, LocationOperand>>,
    mut __last: __wrap_iter<*mut pair<LocationOperand, LocationOperand>>,
    __pred: impl Fn(pair<LocationOperand, LocationOperand>) -> bool + Copy,
    __proj: __identity,
) -> __wrap_iter<*mut pair<LocationOperand, LocationOperand>> {
    __assume_valid_range::<*mut pair<LocationOperand, LocationOperand>>(&raw mut __first, &raw mut __last);
    while !eq_wrap_iter::<pair<LocationOperand, LocationOperand>>(__first, __last) {
        if __invoke_closure_location_operand(
            __pred,
            *__invoke_identity::<*mut pair<LocationOperand, LocationOperand>>(__proj, __first.deref()),
        ) {
            break;
        }
        __wrap_iter::<*mut pair<LocationOperand, LocationOperand>>::inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_wasm_code(
    mut __first: __wrap_iter<*mut *mut WasmCode>,
    mut __last: __wrap_iter<*mut *mut WasmCode>,
    __pred: impl Fn(*mut WasmCode) -> bool + Copy,
    __proj: __identity,
) -> __wrap_iter<*mut *mut WasmCode> {
    __assume_valid_range::<*mut *mut WasmCode>(&raw mut __first, &raw mut __last);
    while !eq_wrap_iter::<*mut WasmCode>(__first, __last) {
        if __invoke_closure_wasm_code_2(__pred, *__invoke_identity::<*mut *mut WasmCode>(__proj, __first.deref())) {
            break;
        }
        __wrap_iter::<*mut *mut WasmCode>::inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_i8_reverse_iterator(
    mut __first: reverse_iterator<__wrap_iter<*mut i8>>,
    __last: reverse_iterator<__wrap_iter<*mut i8>>,
    __pred: impl Fn(u8) -> bool + Copy,
    __proj: __identity,
) -> reverse_iterator<__wrap_iter<*mut i8>> {
    while ne_wrap_iter::<*mut i8>(__first, __last) {
        if __invoke_i8(__pred, *__invoke_identity::<*mut i8>(__proj, __first.deref())) {
            break;
        }
        reverse_iterator::<__wrap_iter<*mut i8>>::inc_2(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_memory_range(
    mut __first: *mut MemoryRange,
    mut __last: *mut MemoryRange,
    __pred: impl Fn(MemoryRange) -> bool + Copy,
    __proj: __identity,
) -> *mut MemoryRange {
    __assume_valid_range_ref::<*mut MemoryRange>(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __invoke_memory_range(__pred, *__invoke_identity::<*mut MemoryRange>(__proj, __first)) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn find_if_old_signal_handler(
    __first: *mut OldSignalHandler,
    __last: *mut OldSignalHandler,
    mut __pred: HandleCrashClosure,
) -> *mut OldSignalHandler {
    __find_if_old_signal_handler(__first, __last, &raw mut __pred, rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn find_if_i32_ptr(__first: *mut i32, __last: *mut i32, __pred: impl Fn(i32) -> bool + Copy) -> *mut i32 {
    __find_if_i32_ptr(__first, __last, __pred, rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn find_if_i8(
    __first: __wrap_iter<*mut i8>,
    __last: __wrap_iter<*mut i8>,
    __pred: impl Fn(u8) -> bool + Copy,
) -> __wrap_iter<*mut i8> {
    __find_if_i8(__first, __last, __pred, rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn find_if_allocated_operand(
    __first: __wrap_iter<*const AllocatedOperand>,
    __last: __wrap_iter<*const AllocatedOperand>,
    __pred: impl Fn(*const AllocatedOperand) -> bool + Copy,
) -> __wrap_iter<*const AllocatedOperand> {
    __find_if_allocated_operand(__first, __last, __pred, rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn find_if_i32_pair(
    __first: __wrap_iter<*mut pair<i32, i32>>,
    __last: __wrap_iter<*mut pair<i32, i32>>,
    __pred: impl Fn(pair<i32, i32>) -> bool + Copy,
) -> __wrap_iter<*mut pair<i32, i32>> {
    __find_if_i32_pair(__first, __last, __pred, rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn find_if_location_operand(
    __first: __wrap_iter<*mut pair<LocationOperand, LocationOperand>>,
    __last: __wrap_iter<*mut pair<LocationOperand, LocationOperand>>,
    __pred: impl Fn(pair<LocationOperand, LocationOperand>) -> bool + Copy,
) -> __wrap_iter<*mut pair<LocationOperand, LocationOperand>> {
    __find_if_location_operand(__first, __last, __pred, rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn find_if_i8_reverse_iterator(
    __first: reverse_iterator<__wrap_iter<*mut i8>>,
    __last: reverse_iterator<__wrap_iter<*mut i8>>,
    __pred: impl Fn(u8) -> bool + Copy,
) -> reverse_iterator<__wrap_iter<*mut i8>> {
    __find_if_i8_reverse_iterator(__first, __last, __pred, rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn find_if_memory_range(
    __first: *mut MemoryRange,
    __last: *mut MemoryRange,
    __pred: impl Fn(MemoryRange) -> bool + Copy,
) -> *mut MemoryRange {
    __find_if_memory_range(__first, __last, __pred, rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn generate(
    __first: __wrap_iter<*mut u32>,
    __last: __wrap_iter<*mut u32>,
    mut __gen: MakeSeedMaterialClosure,
) {
    for_each::<__wrap_iter<*mut u32>, GenerateClosure>(__first, __last, GenerateClosure { __gen: &raw mut __gen });
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateClosure {
    pub __gen: *mut MakeSeedMaterialClosure,
}

impl GenerateClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, __element: *mut u32) {
        *__element = MakeSeedMaterialClosure::call((*this).__gen);
    }
}

impl __invert<*mut LessVoid> {
    #[inline]
    pub unsafe fn call_usize(this: *mut Self, __x: pair<usize, i32>, __y: pair<usize, i32>) -> bool {
        (*(*this).__p).call_pair::<pair<usize, i32>, usize, i32>(__y, __x)
    }
}

pub unsafe fn __half_inplace_merge_invert(
    mut __first1: reverse_iterator<*mut pair<usize, i32>>,
    __last1: reverse_iterator<*mut pair<usize, i32>>,
    mut __first2: reverse_iterator<__wrap_iter<*mut pair<usize, i32>>>,
    __last2: reverse_iterator<__wrap_iter<*mut pair<usize, i32>>>,
    mut __result: reverse_iterator<__wrap_iter<*mut pair<usize, i32>>>,
    __comp: *mut __invert<*mut LessVoid>,
) {
    while ne::<pair<usize, i32>>(__first1, __last1) {
        if eq_reverse_iterator::<pair<usize, i32>>(__first2, __last2) {
            algorithm::__move::<
                reverse_iterator<*mut pair<usize, i32>>,
                reverse_iterator<__wrap_iter<*mut pair<usize, i32>>>,
            >(__first1, __last1, __result);
            return;
        }
        if __invert::<*mut LessVoid>::call_usize(__comp, *__first2.deref(), *__first1.deref()) {
            pair::<usize, i32>::assign_move(
                __result.deref(),
                IterOpsClassicAlgPolicy::__iter_move_wrap_iter::<pair<usize, i32>>(__first2),
            );
            reverse_iterator::<__wrap_iter<*mut pair<usize, i32>>>::inc_2(&raw mut __first2);
        } else {
            pair::<usize, i32>::assign_move(
                __result.deref(),
                IterOpsClassicAlgPolicy::__iter_move_reverse_iterator::<pair<usize, i32>>(__first1),
            );
            reverse_iterator::<*mut pair<usize, i32>>::inc(&raw mut __first1);
        }
        reverse_iterator::<__wrap_iter<*mut pair<usize, i32>>>::inc_2(&raw mut __result);
    }
    // __first2 through __last2 are already in the right spot.
}

pub unsafe fn __half_inplace_merge(
    mut __first1: *mut pair<usize, i32>,
    __last1: *mut pair<usize, i32>,
    mut __first2: __wrap_iter<*mut pair<usize, i32>>,
    __last2: __wrap_iter<*mut pair<usize, i32>>,
    mut __result: __wrap_iter<*mut pair<usize, i32>>,
    __comp: *mut LessVoid,
) {
    while __first1 != __last1 {
        if eq_wrap_iter::<pair<usize, i32>>(__first2, __last2) {
            __move_ptr_pair::<usize, i32>(__first1, __last1, __result);
            return;
        }
        if (*__comp).call_pair::<pair<usize, i32>, usize, i32>(*__first2.deref(), *__first1) {
            pair::<usize, i32>::assign_move(
                __result.deref(),
                IterOpsClassicAlgPolicy::__iter_move_2::<pair<usize, i32>>(__first2),
            );
            __wrap_iter::<*mut pair<usize, i32>>::inc(&raw mut __first2);
        } else {
            pair::<usize, i32>::assign_move(
                __result.deref(),
                IterOpsClassicAlgPolicy::__iter_move::<pair<usize, i32>>(__first1),
            );
            __first1 = __first1.add(1);
        }
        __wrap_iter::<*mut pair<usize, i32>>::inc(&raw mut __result);
    }
    // __first2 through __last2 are already in the right spot.
}

pub unsafe fn __inplace_merge(
    mut __first: __wrap_iter<*mut pair<usize, i32>>,
    mut __middle: __wrap_iter<*mut pair<usize, i32>>,
    mut __last: __wrap_iter<*mut pair<usize, i32>>,
    __comp: *mut LessVoid,
    mut __len1: isize,
    mut __len2: isize,
    __buff: *mut pair<usize, i32>,
    __buff_size: isize,
) {
    loop {
        // if __middle == __last, we're done
        if __len2 == 0 {
            return;
        }
        if __len1 <= __buff_size || __len2 <= __buff_size {
            __buffered_inplace_merge::<pair<usize, i32>, LessVoid>(
                __first, __middle, __last, __comp, __len1, __len2, __buff,
            );
            return;
        }
        // shrink [__first, __middle) as much as possible (with no moves), returning if it shrinks to 0
        loop {
            if __len1 == 0 {
                return;
            }
            if (*__comp).call_pair::<pair<usize, i32>, usize, i32>(*__middle.deref(), *__first.deref()) {
                break;
            }
            __wrap_iter::<*mut pair<usize, i32>>::inc(&raw mut __first);
            __len1 = __len1.wrapping_sub(1);
        }
        // __first < __middle < __last
        // *__first > *__middle
        // partition [__first, __m1) [__m1, __middle) [__middle, __m2) [__m2, __last) such that
        //     all elements in:
        //         [__first, __m1)  <= [__middle, __m2)
        //         [__middle, __m2) <  [__m1, __middle)
        //         [__m1, __middle) <= [__m2, __last)
        //     and __m1 or __m2 is in the middle of its range
        // binary search smaller range
        let mut m1: __wrap_iter<*mut pair<usize, i32>>; // "median" of [__first, __middle)
        let mut m2: __wrap_iter<*mut pair<usize, i32>>; // "median" of [__middle, __last)
        let len11: isize; // distance(__first, __m1)
        let len21: isize; // distance(__middle, __m2)
        if __len1 < __len2 {
            // __len >= 1, __len2 >= 2
            len21 = __len2 / 2;
            m2 = __middle;
            IterOpsClassicAlgPolicy::advance::<__wrap_iter<*mut pair<usize, i32>>>(&raw mut m2, len21);
            m1 = __upper_bound(__first, __middle, m2.deref(), __comp, &mut rt::zeroed!(__identity));
            len11 = IterOpsClassicAlgPolicy::distance::<__wrap_iter<*mut pair<usize, i32>>>(__first, m1);
        } else {
            if __len1 == 1 {
                // __len1 >= __len2 && __len2 > 0, therefore __len2 == 1
                // It is known *__first > *__middle
                IterOpsClassicAlgPolicy::iter_swap_pair::<usize, i32>(__first, __middle);
                return;
            }
            // __len1 >= 2, __len2 >= 1
            len11 = __len1 / 2;
            m1 = __first;
            IterOpsClassicAlgPolicy::advance::<__wrap_iter<*mut pair<usize, i32>>>(&raw mut m1, len11);
            m2 = lower_bound_with_comp::<__wrap_iter<*mut pair<usize, i32>>, pair<usize, i32>, LessVoid>(
                __middle,
                __last,
                m1.deref(),
                *__comp,
            );
            len21 = IterOpsClassicAlgPolicy::distance::<__wrap_iter<*mut pair<usize, i32>>>(__middle, m2);
        }
        let len12 = __len1.wrapping_sub(len11); // distance(__m1, __middle)
        let len22 = __len2.wrapping_sub(len21); // distance(__m2, __last)
        // [__first, __m1) [__m1, __middle) [__middle, __m2) [__m2, __last)
        // swap middle two partitions
        __middle = __rotate::<pair<usize, i32>>(m1, __middle, m2).first;
        // __len12 and __len21 now have swapped meanings
        // merge smaller range with recursive call and larger with tail recursion elimination
        if len11.wrapping_add(len21) < len12.wrapping_add(len22) {
            __inplace_merge(__first, m1, __middle, __comp, len11, len21, __buff, __buff_size);
            __first = __middle;
            __middle = m2;
            __len1 = len12;
            __len2 = len22;
        } else {
            __inplace_merge(__middle, m2, __last, __comp, len12, len22, __buff, __buff_size);
            __last = __middle;
            __middle = m1;
            __len1 = len11;
            __len2 = len21;
        }
    }
}

#[inline]
pub unsafe fn is_sorted(
    __first: __wrap_iter<*mut MemoryRange>,
    __last: __wrap_iter<*mut MemoryRange>,
    __comp: impl Fn(MemoryRange, MemoryRange) -> bool + Copy,
) -> bool {
    eq_wrap_iter::<MemoryRange>(__is_sorted_until(__first, __last, __comp), __last)
}

#[inline]
pub unsafe fn __is_sorted_until(
    mut __first: __wrap_iter<*mut MemoryRange>,
    __last: __wrap_iter<*mut MemoryRange>,
    __comp: impl Fn(MemoryRange, MemoryRange) -> bool + Copy,
) -> __wrap_iter<*mut MemoryRange> {
    if !eq_wrap_iter::<MemoryRange>(__first, __last) {
        let mut i = __first;
        while !eq_wrap_iter::<MemoryRange>(*__wrap_iter::<*mut MemoryRange>::inc(&raw mut i), __last) {
            if __comp(*i.deref(), *__first.deref()) {
                return i;
            }
            __first = i;
        }
    }
    __last
}

#[inline]
pub unsafe fn iter_swap_state_transition(__a: *mut StateTransition, __b: *mut StateTransition) {
    swap_mut_4::<StateTransition, (), false, (), ()>(__a, __b);
}

#[inline]
pub unsafe fn iter_swap_fuzz_test_fuzzer_impl_input(
    __a: __wrap_iter<*mut FuzzTestFuzzerImplInput>,
    __b: __wrap_iter<*mut FuzzTestFuzzerImplInput>,
) {
    swap_mut_4::<FuzzTestFuzzerImplInput, (), false, (), ()>(__a.deref(), __b.deref());
}

impl IterOpsClassicAlgPolicy {
    /// iter_swap
    #[inline]
    pub unsafe fn iter_swap_fuzz_test_fuzzer_impl_input(
        __a: __wrap_iter<*mut FuzzTestFuzzerImplInput>,
        __b: __wrap_iter<*mut FuzzTestFuzzerImplInput>,
    ) {
        iter_swap_fuzz_test_fuzzer_impl_input(__a, __b);
    }

    /// advance with sentinel, a la std::ranges::advance -- BidirectionalIterator specialization
    #[inline]
    pub unsafe fn __advance_to_usize(
        __iter: *mut __tree_const_iterator<usize, *mut __tree_node<usize, usize>>,
        mut __count: isize,
        __sentinel: *const __tree_const_iterator<usize, *mut __tree_node<usize, usize>>,
        p4: bidirectional_iterator_tag,
    ) -> isize {
        let mut dist: isize = 0;
        if __count >= 0 {
            while dist < __count
                && tree::ne_tree_const_iterator::<usize, __tree_node<usize, usize>>(*__iter, *__sentinel)
            {
                __tree_const_iterator::<usize, *mut __tree_node<usize, usize>>::inc(__iter);
                dist += 1;
            }
        } else {
            __count = __count.wrapping_neg();
            while dist < __count
                && tree::ne_tree_const_iterator::<usize, __tree_node<usize, usize>>(*__iter, *__sentinel)
            {
                __tree_const_iterator::<usize, *mut __tree_node<usize, usize>>::dec(__iter);
                dist += 1;
            }
        }
        __count.wrapping_sub(dist)
    }
}

/// If the comparison operation is equivalent to < and that is a total order, we know that we can use equality comparison
/// on that type instead to extract some information. Furthermore, if equality comparison on that type is trivial, the
/// user can't observe that we're calling it. So instead of using the user-provided total order, we use std::mismatch,
/// which uses equality comparison (and is vertorized). Additionally, if the type is trivially lexicographically
/// comparable, we can go one step further and use std::memcmp directly instead of calling std::mismatch.
#[inline]
pub unsafe fn __lexicographical_compare(
    __first1: *mut i8,
    __last1: *mut i8,
    __first2: *mut i8,
    __last2: *mut i8,
    p5: LessVoid,
    p6: __identity,
    p7: __identity,
) -> bool {
    // _LIBCPP_HAS_WIDE_CHARACTERS
    let res = mismatch::<*mut i8, i8>(__first1, __last1, __first2, __last2);
    if res.second == __last2 {
        return false;
    }
    if res.first == __last1 {
        return true;
    }
    *res.first < *res.second
}

#[inline]
pub unsafe fn lexicographical_compare(
    __first1: __wrap_iter<*mut i8>,
    __last1: __wrap_iter<*mut i8>,
    __first2: __wrap_iter<*mut i8>,
    __last2: __wrap_iter<*mut i8>,
    __comp: LessVoid,
) -> bool {
    let proj = rt::room!(__identity);
    __lexicographical_compare(
        __unwrap_iter_2::<__wrap_iter<*mut i8>, *mut i8, __unwrap_iter_impl<__wrap_iter<*mut i8>>>(__first1),
        __unwrap_iter_2::<__wrap_iter<*mut i8>, *mut i8, __unwrap_iter_impl<__wrap_iter<*mut i8>>>(__last1),
        __unwrap_iter_2::<__wrap_iter<*mut i8>, *mut i8, __unwrap_iter_impl<__wrap_iter<*mut i8>>>(__first2),
        __unwrap_iter_2::<__wrap_iter<*mut i8>, *mut i8, __unwrap_iter_impl<__wrap_iter<*mut i8>>>(__last2),
        __comp,
        proj,
        proj,
    )
}

#[inline]
pub unsafe fn __lower_bound_bisecting_usize(
    mut __first: __tree_const_iterator<usize, *mut __tree_node<usize, usize>>,
    __value: *const usize,
    mut __len: isize,
    __comp: *mut LessVoid,
    __proj: *mut __identity,
) -> __tree_const_iterator<usize, *mut __tree_node<usize, usize>> {
    while __len != 0 {
        let l2 = __half_positive(__len);
        let mut m = __first;
        IterOpsClassicAlgPolicy::advance::<__tree_const_iterator<usize, *mut __tree_node<usize, usize>>>(
            &raw mut m, l2,
        );
        if __invoke_usize(
            *__comp,
            *__invoke_identity::<*const usize>(
                *__proj,
                __tree_const_iterator::<usize, *mut __tree_node<usize, usize>>::deref::<usize>(&raw const m),
            ),
            *__value,
        ) {
            __first = *__tree_const_iterator::<usize, *mut __tree_node<usize, usize>>::inc(&raw mut m);
            __len = __len.wrapping_sub(l2.wrapping_add(1));
        } else {
            __len = l2;
        }
    }
    __first
}

#[inline]
pub unsafe fn __lower_bound_bisecting_u8(
    mut __first: __wrap_iter<*const PairU8SpanTestObject>,
    __value: *const span<u8, *const u8>,
    mut __len: isize,
    __comp: impl Fn(*const PairU8SpanTestObject, span<u8, *const u8>) -> bool + Copy,
    __proj: *mut __identity,
) -> __wrap_iter<*const PairU8SpanTestObject> {
    while __len != 0 {
        let l2 = __half_positive(__len);
        let mut m = __first;
        IterOpsClassicAlgPolicy::advance::<__wrap_iter<*const PairU8SpanTestObject>>(&raw mut m, l2);
        if __invoke_u8_span(__comp, __invoke_identity::<*const PairU8SpanTestObject>(*__proj, m.deref()), *__value) {
            __first = *__wrap_iter::<*const PairU8SpanTestObject>::inc(&raw mut m);
            __len = __len.wrapping_sub(l2.wrapping_add(1));
        } else {
            __len = l2;
        }
    }
    __first
}

/// One-sided binary search, aka meta binary search, has been in the public domain for decades, and has the general
/// advantage of being \Omega(1) rather than the classic algorithm's \Omega(log(n)), with the downside of executing at
/// most 2*log(n) comparisons vs the classic algorithm's exact log(n). There are two scenarios in which it really shines:
/// the first one is when operating over non-random-access iterators, because the classic algorithm requires knowing the
/// container's size upfront, which adds \Omega(n) iterator increments to the complexity. The second one is when you're
/// traversing the container in order, trying to fast-forward to the next value: in that case, the classic algorithm
/// would yield \Omega(n*log(n)) comparisons and, for non-random-access iterators, \Omega(n^2) iterator increments,
/// whereas the one-sided version will yield O(n) operations on both counts, with a \Omega(log(n)) bound on the number of
/// comparisons.
#[inline]
pub unsafe fn __lower_bound_onesided(
    mut __first: __tree_const_iterator<usize, *mut __tree_node<usize, usize>>,
    __last: __tree_const_iterator<usize, *mut __tree_node<usize, usize>>,
    __value: *const usize,
    __comp: *mut LessVoid,
) -> __tree_const_iterator<usize, *mut __tree_node<usize, usize>> {
    // step = 0, ensuring we can always short-circuit when distance is 1 later on
    if eq_tree_const_iterator::<usize, __tree_node<usize, usize>>(__first, __last)
        || !__invoke_usize(
            *__comp,
            *__tree_const_iterator::<usize, *mut __tree_node<usize, usize>>::deref::<usize>(&raw const __first),
            *__value,
        )
    {
        return __first;
    }
    let mut step: isize = 1;
    while tree::ne_tree_const_iterator::<usize, __tree_node<usize, usize>>(__first, __last) {
        let mut it = __first;
        let dist = step.wrapping_sub(IterOpsClassicAlgPolicy::__advance_to_isize::<
            __tree_const_iterator<usize, *mut __tree_node<usize, usize>>,
            *const __tree_const_iterator<usize, *mut __tree_node<usize, usize>>,
            bidirectional_iterator_tag,
        >(&raw mut it, step, &raw const __last));
        // once we reach the last range where needle can be we must start
        // looking inwards, bisecting that range
        if eq_tree_const_iterator::<usize, __tree_node<usize, usize>>(it, __last)
            || !__invoke_usize(
                *__comp,
                *__tree_const_iterator::<usize, *mut __tree_node<usize, usize>>::deref::<usize>(&raw const it),
                *__value,
            )
        {
            // we've already checked the previous value and it was less, we can save
            // one comparison by skipping bisection
            if dist == 1 {
                return it;
            }
            let mut proj = rt::room!(__identity);
            return __lower_bound_bisecting_usize(__first, __value, dist, __comp, &raw mut proj);
        }
        // range not found, move forward!
        __first = it;
        step <<= 1;
    }
    __first
}

#[inline]
pub unsafe fn __lower_bound(
    __first: __wrap_iter<*const PairU8SpanTestObject>,
    __last: __wrap_iter<*const PairU8SpanTestObject>,
    __value: *const span<u8, *const u8>,
    __comp: impl Fn(*const PairU8SpanTestObject, span<u8, *const u8>) -> bool + Copy,
    __proj: *mut __identity,
) -> __wrap_iter<*const PairU8SpanTestObject> {
    let dist = IterOpsClassicAlgPolicy::distance::<__wrap_iter<*const PairU8SpanTestObject>>(__first, __last);
    __lower_bound_bisecting_u8(__first, __value, dist, __comp, __proj)
}

#[inline]
pub unsafe fn lower_bound(
    __first: __wrap_iter<*const PairU8SpanTestObject>,
    __last: __wrap_iter<*const PairU8SpanTestObject>,
    __value: *const span<u8, *const u8>,
    __comp: impl Fn(*const PairU8SpanTestObject, span<u8, *const u8>) -> bool + Copy,
) -> __wrap_iter<*const PairU8SpanTestObject> {
    let mut proj: __identity = rt::zeroed!(__identity);
    __lower_bound(__first, __last, __value, __comp, &raw mut proj)
}

#[inline]
pub unsafe fn __make_heap_state_transition(
    __first: *mut StateTransition,
    __last: *mut StateTransition,
    __comp: impl Fn(*const StateTransition, *const StateTransition) -> bool + Copy,
) {
    let __comp_ref = __comp;
    let n: isize = rt::ptr_diff(__last, __first);
    let assume_both_children = false;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: isize = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        // start from the first parent, there is no need to consider children

        let mut start = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_state_transition(__first, __comp_ref, sift_down_n, start);
            start -= 1;
        }
    }
}

#[inline]
pub unsafe fn __make_heap_string(
    __first: *mut pair<string, *mut Regexp>,
    __last: *mut pair<string, *mut Regexp>,
    __comp: impl Fn(*const pair<string, *mut Regexp>, *const pair<string, *mut Regexp>) -> bool + Copy,
) {
    let __comp_ref = __comp;
    let n: isize = rt::ptr_diff(__last, __first);
    let assume_both_children = false;
    // While it would be correct to always assume we have both children, in practice we observed this to be a performance
    // improvement only for arithmetic types.
    let sift_down_n: isize = if assume_both_children { if (n & 1) != 0 { n } else { n.wrapping_sub(1) } } else { n };
    if n > 1 {
        // start from the first parent, there is no need to consider children

        let mut start = sift_down_n.wrapping_sub(2) / 2;
        while start >= 0 {
            __sift_down_string(__first, __comp_ref, sift_down_n, start);
            start -= 1;
        }
    }
}

#[inline]
pub unsafe fn min(__a: *const Time, __b: *const Time, __comp: LessVoid) -> *const Time {
    if __comp.call_time(*__b, *__a) { __b } else { __a }
}

#[inline]
pub unsafe fn __mismatch_loop(
    mut __first1: *mut i8,
    __last1: *mut i8,
    mut __first2: *mut i8,
    __pred: __equal_to,
    __proj1: __identity,
    __proj2: __identity,
) -> pair<*mut i8, *mut i8> {
    while __first1 != __last1 {
        if !__invoke_equal_to(
            __pred,
            *__invoke_identity::<*mut i8>(__proj1, __first1),
            *__invoke_identity::<*mut i8>(__proj2, __first2),
        ) {
            break;
        }
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    make_pair::<*mut i8, *mut i8>(__first1, __first2)
}

#[inline]
pub unsafe fn __mismatch_vectorized(
    mut __first1: *mut i8,
    __last1: *mut i8,
    mut __first2: *mut i8,
) -> pair<*mut i8, *mut i8> {
    let unroll_count: usize = 4;
    let vec_size: usize = 32;
    let orig_first1 = __first1;
    let last2 = __first2.offset(rt::ptr_diff(__last1, __first1));
    while rt::ptr_diff(__last1, __first1) as usize >= 4 * 32 {
        {
            let mut lhs = rt::room!([rt::Vector<i8, 32>; 4]);
            let mut rhs = rt::room!([rt::Vector<i8, 32>; 4]);
            let mut i: usize = 0;
            while i != unroll_count {
                *(&raw mut lhs as *mut rt::Vector<i8, 32>).add(i) =
                    __load_vector::<*mut i8>(__first1.add(i.wrapping_mul(vec_size)));
                *(&raw mut rhs as *mut rt::Vector<i8, 32>).add(i) =
                    __load_vector::<*mut i8>(__first2.add(i.wrapping_mul(vec_size)));
                i = i.wrapping_add(1);
            }
            let mut i_2: usize = 0;
            while i_2 != unroll_count {
                {
                    let cmp_res: rt::Vector<i8, 32> = rt::vector::eq(
                        *(&raw mut lhs as *mut rt::Vector<i8, 32>).add(i_2),
                        *(&raw mut rhs as *mut rt::Vector<i8, 32>).add(i_2),
                    );
                    if !__all_of_i8(cmp_res) {
                        let offset = i_2.wrapping_mul(vec_size).wrapping_add(__find_first_not_set_i8(cmp_res));
                        return pair::with_u1(__first1.add(offset), __first2.add(offset));
                    }
                }
                i_2 = i_2.wrapping_add(1);
            }
            __first1 = __first1.add(4 * 32);
            __first2 = __first2.add(4 * 32);
        }
    }
    // check the remaining 0-3 vectors
    while rt::ptr_diff(__last1, __first1) as usize >= vec_size {
        {
            let cmp_res: rt::Vector<i8, 32> =
                rt::vector::eq(__load_vector::<*mut i8>(__first1), __load_vector::<*mut i8>(__first2));
            if !__all_of_i8(cmp_res) {
                let offset = __find_first_not_set_i8(cmp_res);
                return pair::with_u1(__first1.add(offset), __first2.add(offset));
            }
        }
        __first1 = __first1.add(vec_size);
        __first2 = __first2.add(vec_size);
    }
    if rt::ptr_diff(__last1, __first1) == 0 {
        return pair::with_u1(__first1, __first2);
    }
    // Check if we can load elements in front of the current pointer. If that's the case load a vector at
    // (last - vector_size) to check the remaining elements
    if rt::ptr_diff(__first1, orig_first1) as usize >= vec_size {
        __first1 = __last1.offset((vec_size as isize).wrapping_neg());
        __first2 = last2.offset((vec_size as isize).wrapping_neg());
        let offset = __find_first_not_set_i8(rt::vector::eq(
            __load_vector::<*mut i8>(__first1),
            __load_vector::<*mut i8>(__first2),
        ));
        return pair::with_u1(__first1.add(offset), __first2.add(offset));
    } // else loop over the elements individually
    let pred = rt::room!(__equal_to);
    let proj = rt::room!(__identity);
    __mismatch_loop(__first1, __last1, __first2, pred, proj, proj)
}

#[inline]
pub unsafe fn __mismatch(
    __first1: *mut i8,
    __last1: *mut i8,
    __first2: *mut i8,
    __last2: *mut i8,
    __pred: __equal_to,
    __proj1: __identity,
    __proj2: __identity,
) -> pair<*mut i8, *mut i8> {
    let len: isize = rt::ptr_diff(__last1, __first1).min(rt::ptr_diff(__last2, __first2));
    algorithm::__mismatch::<*mut i8>(__first1, __first1.offset(len), __first2, __pred, __proj1, __proj2)
}

impl __move_impl {
    #[inline]
    pub unsafe fn call_value(
        self,
        mut __first: *mut Value,
        __last: *mut Value,
        mut __result: *mut Value,
    ) -> __in_out_result<*mut Value, *mut Value> {
        while __first != __last {
            assign_move_value(__result, IterOpsClassicAlgPolicy::__iter_move::<Value>(__first));
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result::<*mut Value, *mut Value> { __in: __first, __out: __result }
    }
}

#[inline]
pub unsafe fn __move(
    __first: *mut Value,
    __last: *mut Value,
    __result: *mut Value,
) -> __in_out_result<*mut Value, *mut Value> {
    __copy_move_unwrap_iters_value_move_impl(__first, __last, __result)
}

#[inline]
pub unsafe fn move_(__first: *mut Value, __last: *mut Value, __result: *mut Value) -> *mut Value {
    __move(__first, __last, __result).__out
}

impl __move_backward_impl {
    #[inline]
    pub unsafe fn call_value(
        self,
        __first: *mut Value,
        __last: *mut Value,
        mut __result: *mut Value,
    ) -> __in_out_result<*mut Value, *mut Value> {
        let mut last_iter = IterOpsClassicAlgPolicy::next::<*mut Value>(__first, __last);
        let original_last_iter = last_iter;
        while __first != last_iter {
            last_iter = last_iter.sub(1);
            let a = IterOpsClassicAlgPolicy::__iter_move::<Value>(last_iter);
            __result = __result.sub(1);
            assign_move_value(__result, a);
        }
        __in_out_result::<*mut Value, *mut Value> { __in: original_last_iter, __out: __result }
    }
}

#[inline]
pub unsafe fn __move_backward(
    __first: *mut Value,
    __last: *mut Value,
    __result: *mut Value,
) -> __in_out_result<*mut Value, *mut Value> {
    __copy_move_unwrap_iters_value_move_backward_impl(__first, __last, __result)
}

#[inline]
pub unsafe fn move_backward(__first: *mut Value, __last: *mut Value, __result: *mut Value) -> *mut Value {
    __move_backward(__first, __last, __result).__out
}

#[inline]
pub unsafe fn __partial_sort_impl_state_transition(
    __first: *mut StateTransition,
    __middle: *mut StateTransition,
    __last: *mut StateTransition,
    __comp: impl Fn(*const StateTransition, *const StateTransition) -> bool + Copy,
) -> *mut StateTransition {
    if __first == __middle {
        return IterOpsClassicAlgPolicy::next::<*mut StateTransition>(__middle, __last);
    }
    __make_heap_state_transition(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if __comp(i, __first) {
            IterOpsClassicAlgPolicy::iter_swap_state_transition(i, __first);
            __sift_down_state_transition(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __sort_heap_state_transition(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_string(
    __first: *mut pair<string, *mut Regexp>,
    __middle: *mut pair<string, *mut Regexp>,
    __last: *mut pair<string, *mut Regexp>,
    __comp: impl Fn(*const pair<string, *mut Regexp>, *const pair<string, *mut Regexp>) -> bool + Copy,
) -> *mut pair<string, *mut Regexp> {
    if __first == __middle {
        return IterOpsClassicAlgPolicy::next::<*mut pair<string, *mut Regexp>>(__middle, __last);
    }
    __make_heap_string(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if __comp(i, __first) {
            IterOpsClassicAlgPolicy::iter_swap_string_ptr::<Regexp>(i, __first);
            __sift_down_string(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __sort_heap_string(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_snapshot_scope_id(
    __first: *mut SnapshotScopeId,
    __middle: *mut SnapshotScopeId,
    __last: *mut SnapshotScopeId,
    __comp: *mut LessVoid,
) -> *mut SnapshotScopeId {
    if __first == __middle {
        return IterOpsClassicAlgPolicy::next::<*mut SnapshotScopeId>(__middle, __last);
    }
    __make_heap::<SnapshotScopeId, LessVoid>(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if (*__comp).call_snapshot_scope_id(*i, *__first) {
            IterOpsClassicAlgPolicy::iter_swap::<*mut SnapshotScopeId>(i, __first);
            __sift_down_snapshot_scope_id(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __sort_heap_ptr::<SnapshotScopeId, LessVoid>(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_object(
    __first: *mut TaggedObject,
    __middle: *mut TaggedObject,
    __last: *mut TaggedObject,
    __comp: *mut LessVoid,
) -> *mut TaggedObject {
    if __first == __middle {
        return IterOpsClassicAlgPolicy::next::<*mut TaggedObject>(__middle, __last);
    }
    __make_heap::<TaggedObject, LessVoid>(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if (*__comp).call_object(*i, *__first) {
            IterOpsClassicAlgPolicy::iter_swap::<*mut TaggedObject>(i, __first);
            __sift_down_object(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __sort_heap_ptr::<TaggedObject, LessVoid>(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_state_transition(
    __first: *mut StateTransition,
    __middle: *mut StateTransition,
    __last: *mut StateTransition,
    __comp: impl Fn(*const StateTransition, *const StateTransition) -> bool + Copy,
) -> *mut StateTransition {
    if __first == __middle {
        return IterOpsClassicAlgPolicy::next::<*mut StateTransition>(__middle, __last);
    }
    let last_iter = __partial_sort_impl_state_transition(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __partial_sort_string(
    __first: *mut pair<string, *mut Regexp>,
    __middle: *mut pair<string, *mut Regexp>,
    __last: *mut pair<string, *mut Regexp>,
    __comp: impl Fn(*const pair<string, *mut Regexp>, *const pair<string, *mut Regexp>) -> bool + Copy,
) -> *mut pair<string, *mut Regexp> {
    if __first == __middle {
        return IterOpsClassicAlgPolicy::next::<*mut pair<string, *mut Regexp>>(__middle, __last);
    }
    let last_iter = __partial_sort_impl_string(__first, __middle, __last, __comp);
    last_iter
}

#[inline]
pub unsafe fn __pop_heap_state_transition(
    __first: *mut StateTransition,
    mut __last: *mut StateTransition,
    __comp: impl Fn(*const StateTransition, *const StateTransition) -> bool + Copy,
    __len: isize,
) {
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let __comp_ref = __comp;
    if __len > 1 {
        rt::scoped!(
            StateTransition,
            top = StateTransition::new_move(IterOpsClassicAlgPolicy::__iter_move::<StateTransition>(__first))
        ); // create a hole at __first
        let mut hole = __floyd_sift_down_state_transition(__first, __comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            StateTransition::assign_move(hole, &raw mut top);
        } else {
            StateTransition::assign_move(hole, IterOpsClassicAlgPolicy::__iter_move::<StateTransition>(__last));
            hole = hole.add(1);
            StateTransition::assign_move(__last, &raw mut top);
            __sift_up_state_transition(__first, hole, __comp_ref, rt::ptr_diff(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_string(
    __first: *mut pair<string, *mut Regexp>,
    mut __last: *mut pair<string, *mut Regexp>,
    __comp: impl Fn(*const pair<string, *mut Regexp>, *const pair<string, *mut Regexp>) -> bool + Copy,
    __len: isize,
) {
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let __comp_ref = __comp;
    if __len > 1 {
        rt::scoped!(pair<string, *mut Regexp>, top = pair::<string, *mut Regexp>::new_move(IterOpsClassicAlgPolicy::__iter_move::<pair<string, *mut Regexp>>(__first))); // create a hole at __first
        let mut hole = __floyd_sift_down_string(__first, __comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            pair::<string, *mut Regexp>::assign_move_pair_move(hole, &raw mut top);
        } else {
            pair::<string, *mut Regexp>::assign_move_pair_move(
                hole,
                IterOpsClassicAlgPolicy::__iter_move::<pair<string, *mut Regexp>>(__last),
            );
            hole = hole.add(1);
            pair::<string, *mut Regexp>::assign_move_pair_move(__last, &raw mut top);
            __sift_up_string(__first, hole, __comp_ref, rt::ptr_diff(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __sift_up_state_transition(
    __first: *mut StateTransition,
    mut __last: *mut StateTransition,
    __comp: impl Fn(*const StateTransition, *const StateTransition) -> bool + Copy,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = __first.offset(__len);
        if __comp(ptr, {
            __last = __last.sub(1);
            __last
        }) {
            rt::scoped!(
                StateTransition,
                t = StateTransition::new_move(IterOpsClassicAlgPolicy::__iter_move::<StateTransition>(__last))
            );
            loop {
                StateTransition::assign_move(__last, IterOpsClassicAlgPolicy::__iter_move::<StateTransition>(ptr));
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.offset(__len);
                if !__comp(ptr, &raw const t) {
                    break;
                }
            }
            StateTransition::assign_move(__last, &raw mut t);
        }
    }
}

#[inline]
pub unsafe fn __sift_up_string(
    __first: *mut pair<string, *mut Regexp>,
    mut __last: *mut pair<string, *mut Regexp>,
    __comp: impl Fn(*const pair<string, *mut Regexp>, *const pair<string, *mut Regexp>) -> bool + Copy,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = __first.offset(__len);
        if __comp(ptr, {
            __last = __last.sub(1);
            __last
        }) {
            rt::scoped!(pair<string, *mut Regexp>, t = pair::<string, *mut Regexp>::new_move(IterOpsClassicAlgPolicy::__iter_move::<pair<string, *mut Regexp>>(__last)));
            loop {
                pair::<string, *mut Regexp>::assign_move_pair_move(
                    __last,
                    IterOpsClassicAlgPolicy::__iter_move::<pair<string, *mut Regexp>>(ptr),
                );
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.offset(__len);
                if !__comp(ptr, &raw const t) {
                    break;
                }
            }
            pair::<string, *mut Regexp>::assign_move_pair_move(__last, &raw mut t);
        }
    }
}

#[inline]
pub unsafe fn __sift_up_snapshot_scope_id(
    __first: *mut SnapshotScopeId,
    mut __last: *mut SnapshotScopeId,
    __comp: *mut LessVoid,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = __first.offset(__len);
        let p = ptr as *const SnapshotScopeId;
        __last = __last.sub(1);
        let p_2 = __last as *const SnapshotScopeId;
        if (*__comp).call_snapshot_scope_id(*p, *p_2) {
            let t = *IterOpsClassicAlgPolicy::__iter_move::<SnapshotScopeId>(__last);
            loop {
                *__last = *IterOpsClassicAlgPolicy::__iter_move::<SnapshotScopeId>(ptr);
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.offset(__len);
                if !(*__comp).call_snapshot_scope_id(*ptr, t) {
                    break;
                }
            }
            *__last = t;
        }
    }
}

#[inline]
pub unsafe fn __sift_up_object(
    __first: *mut TaggedObject,
    mut __last: *mut TaggedObject,
    __comp: *mut LessVoid,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = __first.offset(__len);
        let p = ptr as *const TaggedObject;
        __last = __last.sub(1);
        let p_2 = __last as *const TaggedObject;
        if (*__comp).call_object(*p, *p_2) {
            let t = *IterOpsClassicAlgPolicy::__iter_move::<TaggedObject>(__last);
            loop {
                *__last = *IterOpsClassicAlgPolicy::__iter_move::<TaggedObject>(ptr);
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.offset(__len);
                if !(*__comp).call_object(*ptr, t) {
                    break;
                }
            }
            *__last = t;
        }
    }
}

impl __equal {
    #[inline]
    pub unsafe fn call(
        self,
        __range1: *const [u8; 4],
        __range2: span<u8, *const u8>,
        __pred: RangesEqualTo,
        __proj1: identity,
        __proj2: identity,
    ) -> bool {
        if SIZE.call(__range1) != SIZE.call_t_u8_span(__range2) {
            return false;
        }
        let pair { first: __ufirst1, second: __ulast1 } =
            __unwrap_range::<*const u8>(BEGIN.call_u8(__range1), END.call_u8(__range1));
        let pair { first: __ufirst2, second: __ulast2 } = __unwrap_range_2::<
            __wrap_iter<*const u8>,
            *const u8,
            __unwrap_iter_impl<__wrap_iter<*const u8>>,
        >(BEGIN.call_u8_2(__range2), END.call_u8_2(__range2));
        __equal_impl_str::<u8, RangesEqualTo, identity>(
            __ufirst1, __ulast1, __ufirst2, __ulast2, __pred, __proj1, __proj2,
        )
    }
}

#[inline]
pub unsafe fn __search_random_access_impl(
    mut __first1: __wrap_iter<*mut u8>,
    __last1: __wrap_iter<*mut u8>,
    __first2: __wrap_iter<*mut u8>,
    __last2: __wrap_iter<*mut u8>,
    __pred: *mut __equal_to,
    __proj1: *mut __identity,
    __proj2: *mut __identity,
    __size1: isize,
    __size2: isize,
) -> pair<__wrap_iter<*mut u8>, __wrap_iter<*mut u8>> {
    let s = __first1.add(__size1).sub(__size2.wrapping_sub(1)); // Start of pattern match can't go beyond here
    loop {
        loop {
            if eq_wrap_iter::<u8>(__first1, s) {
                IterOpsClassicAlgPolicy::__advance_to::<__wrap_iter<*mut u8>>(&raw mut __first1, __last1);
                return make_pair::<__wrap_iter<*mut u8>, __wrap_iter<*mut u8>>(__first1, __first1);
            }
            if __invoke_equal_to_2(
                *__pred,
                *__invoke_identity::<*mut u8>(*__proj1, __first1.deref()),
                *__invoke_identity::<*mut u8>(*__proj2, __first2.deref()),
            ) {
                break;
            }
            __wrap_iter::<*mut u8>::inc(&raw mut __first1);
        }
        let mut m1 = __first1;
        let mut m2 = __first2;
        loop {
            if eq_wrap_iter::<u8>(*__wrap_iter::<*mut u8>::inc(&raw mut m2), __last2) {
                return make_pair::<__wrap_iter<*mut u8>, __wrap_iter<*mut u8>>(__first1, __first1.add(__size2));
            }
            __wrap_iter::<*mut u8>::inc(&raw mut m1); // no need to check range on __m1 because __s guarantees we have enough source
            if !__invoke_equal_to_2(
                *__pred,
                *__invoke_identity::<*mut u8>(*__proj1, m1.deref()),
                *__invoke_identity::<*mut u8>(*__proj2, m2.deref()),
            ) {
                __wrap_iter::<*mut u8>::inc(&raw mut __first1);
                break;
            }
        }
    }
}

#[inline]
pub unsafe fn __search_impl(
    __first1: __wrap_iter<*mut u8>,
    __last1: __wrap_iter<*mut u8>,
    __first2: __wrap_iter<*mut u8>,
    __last2: __wrap_iter<*mut u8>,
    __pred: *mut __equal_to,
    __proj1: *mut __identity,
    __proj2: *mut __identity,
) -> pair<__wrap_iter<*mut u8>, __wrap_iter<*mut u8>> {
    let size2 = sub_wrap_iter_ptr_ptr::<u8>(__last2, __first2);
    if size2 == 0 {
        return make_pair::<__wrap_iter<*mut u8>, __wrap_iter<*mut u8>>(__first1, __first1);
    }
    let size1 = sub_wrap_iter_ptr_ptr::<u8>(__last1, __first1);
    if size1 < size2 {
        return make_pair::<__wrap_iter<*mut u8>, __wrap_iter<*mut u8>>(__last1, __last1);
    }
    __search_random_access_impl(__first1, __last1, __first2, __last2, __pred, __proj1, __proj2, size1, size2)
}

/// Helper for __set_intersection() with one-sided binary search: populate result and advance input iterators if they
/// are found to potentially contain the same value in two consecutive calls. This function is very intimately related to
/// the way it is used and doesn't attempt to abstract that, it's not appropriate for general usage outside of its
/// context.
#[inline]
pub unsafe fn __set_intersection_add_output_if_equal(
    __may_be_equal: bool,
    __first1: *mut __tree_const_iterator<usize, *mut __tree_node<usize, usize>>,
    __first2: *mut __tree_const_iterator<usize, *mut __tree_node<usize, usize>>,
    __result: *mut back_insert_iterator<vector<usize, allocator<usize>>>,
    __prev_may_be_equal: *mut bool,
) {
    if __may_be_equal && *__prev_may_be_equal {
        back_insert_iterator::<vector<usize, allocator<usize>>>::assign_copy_usize(
            back_insert_iterator::<vector<usize, allocator<usize>>>::deref(__result),
            *__tree_const_iterator::<usize, *mut __tree_node<usize, usize>>::deref::<usize>(__first1),
        );
        __tree_const_iterator::<usize, *mut __tree_node<usize, usize>>::inc(__first1);
        __tree_const_iterator::<usize, *mut __tree_node<usize, usize>>::inc(__first2);
        *__prev_may_be_equal = false;
    } else {
        *__prev_may_be_equal = __may_be_equal;
    }
}

/// With forward iterators we can make multiple passes over the data, allowing the use of one-sided binary search to
/// reduce best-case complexity to log(N). Understanding how we can use binary search and still respect complexity
/// guarantees is _not_ straightforward: the guarantee is "at most 2*(N+M)-1 comparisons", and one-sided binary search
/// will necessarily overshoot depending on the position of the needle in the haystack -- for instance, if we're
/// searching for 3 in (1, 2, 3, 4), we'll check if 3<1, then 3<2, then 3<4, and, finally, 3<3, for a total of 4
/// comparisons, when linear search would have yielded 3. However, because we won't need to perform the intervening
/// reciprocal comparisons (ie 1<3, 2<3, 4<3), that extra comparison doesn't run afoul of the guarantee. Additionally,
/// this type of scenario can only happen for match distances of up to 5 elements, because 2*log2(8) is 6, and we'll
/// still be worse-off at position 5 of an 8-element set. From then onwards these scenarios can't happen. TL;DR: we'll be
/// 1 comparison worse-off compared to the classic linear-searching algorithm if matching position 3 of a set with 4
/// elements, or position 5 if the set has 7 or 8 elements, but we'll never exceed the complexity guarantees from the
/// standard.
#[inline]
pub unsafe fn __set_intersection(
    mut __first1: __tree_const_iterator<usize, *mut __tree_node<usize, usize>>,
    __last1: __tree_const_iterator<usize, *mut __tree_node<usize, usize>>,
    mut __first2: __tree_const_iterator<usize, *mut __tree_node<usize, usize>>,
    __last2: __tree_const_iterator<usize, *mut __tree_node<usize, usize>>,
    mut __result: back_insert_iterator<vector<usize, allocator<usize>>>,
    __comp: *mut LessVoid,
    p7: forward_iterator_tag,
    p8: forward_iterator_tag,
) -> SetIntersectionResultUsize {
    let mut prev_may_be_equal = false;
    while tree::ne_tree_const_iterator::<usize, __tree_node<usize, usize>>(__first2, __last2) {
        let mut first1_next = __lower_bound_onesided(
            __first1,
            __last1,
            __tree_const_iterator::<usize, *mut __tree_node<usize, usize>>::deref::<usize>(&raw const __first2),
            __comp,
        );
        swap_mut::<__tree_const_iterator<usize, *mut __tree_node<usize, usize>>>(
            &raw mut first1_next,
            &raw mut __first1,
        );
        // keeping in mind that a==b iff !(a<b) && !(b<a):
        // if we can't advance __first1, that means !(*__first1 < *_first2), therefore __may_be_equal==true
        __set_intersection_add_output_if_equal(
            eq_tree_const_iterator::<usize, __tree_node<usize, usize>>(__first1, first1_next),
            &raw mut __first1,
            &raw mut __first2,
            &raw mut __result,
            &raw mut prev_may_be_equal,
        );
        if eq_tree_const_iterator::<usize, __tree_node<usize, usize>>(__first1, __last1) {
            break;
        }
        let mut first2_next = __lower_bound_onesided(
            __first2,
            __last2,
            __tree_const_iterator::<usize, *mut __tree_node<usize, usize>>::deref::<usize>(&raw const __first1),
            __comp,
        );
        swap_mut::<__tree_const_iterator<usize, *mut __tree_node<usize, usize>>>(
            &raw mut first2_next,
            &raw mut __first2,
        );
        __set_intersection_add_output_if_equal(
            eq_tree_const_iterator::<usize, __tree_node<usize, usize>>(__first2, first2_next),
            &raw mut __first1,
            &raw mut __first2,
            &raw mut __result,
            &raw mut prev_may_be_equal,
        );
    }
    SetIntersectionResultUsize::new(
        IterOpsClassicAlgPolicy::next::<__tree_const_iterator<usize, *mut __tree_node<usize, usize>>>(
            __first1, __last1,
        ),
        IterOpsClassicAlgPolicy::next::<__tree_const_iterator<usize, *mut __tree_node<usize, usize>>>(
            __first2, __last2,
        ),
        __result,
    )
}

#[inline]
pub unsafe fn __sift_down_state_transition(
    __first: *mut StateTransition,
    __comp: impl Fn(*const StateTransition, *const StateTransition) -> bool + Copy,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len && __comp(__first.offset(child), __first.offset(child.wrapping_add(1))) {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if __comp(__first.offset(child), __first.offset(__start)) {
        // we are, __start is larger than its largest child
        return;
    }
    rt::scoped!(
        StateTransition,
        top =
            StateTransition::new_move(IterOpsClassicAlgPolicy::__iter_move::<StateTransition>(__first.offset(__start)))
    );
    loop {
        // we are not in heap-order, swap the parent with its largest child
        StateTransition::assign_move(
            __first.offset(__start),
            IterOpsClassicAlgPolicy::__iter_move::<StateTransition>(__first.offset(child)),
        );
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len && __comp(__first.offset(child), __first.offset(child.wrapping_add(1))) {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        // check if we are in heap-order
        if __comp(__first.offset(child), &raw const top) {
            break;
        }
    }
    StateTransition::assign_move(__first.offset(__start), &raw mut top);
}

#[inline]
pub unsafe fn __sift_down_string(
    __first: *mut pair<string, *mut Regexp>,
    __comp: impl Fn(*const pair<string, *mut Regexp>, *const pair<string, *mut Regexp>) -> bool + Copy,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len && __comp(__first.offset(child), __first.offset(child.wrapping_add(1))) {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if __comp(__first.offset(child), __first.offset(__start)) {
        // we are, __start is larger than its largest child
        return;
    }
    rt::scoped!(pair<string, *mut Regexp>, top = pair::<string, *mut Regexp>::new_move(IterOpsClassicAlgPolicy::__iter_move::<pair<string, *mut Regexp>>(__first.offset(__start))));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        pair::<string, *mut Regexp>::assign_move_pair_move(
            __first.offset(__start),
            IterOpsClassicAlgPolicy::__iter_move::<pair<string, *mut Regexp>>(__first.offset(child)),
        );
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len && __comp(__first.offset(child), __first.offset(child.wrapping_add(1))) {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        // check if we are in heap-order
        if __comp(__first.offset(child), &raw const top) {
            break;
        }
    }
    pair::<string, *mut Regexp>::assign_move_pair_move(__first.offset(__start), &raw mut top);
}

#[inline]
pub unsafe fn __sift_down_snapshot_scope_id(
    __first: *mut SnapshotScopeId,
    __comp: *mut LessVoid,
    __len: isize,
    mut __start: isize,
) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len
        && (*__comp).call_snapshot_scope_id(*__first.offset(child), *__first.offset(child.wrapping_add(1)))
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if (*__comp).call_snapshot_scope_id(*__first.offset(child), *__first.offset(__start)) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = *IterOpsClassicAlgPolicy::__iter_move::<SnapshotScopeId>(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) = *IterOpsClassicAlgPolicy::__iter_move::<SnapshotScopeId>(__first.offset(child));
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && (*__comp).call_snapshot_scope_id(*__first.offset(child), *__first.offset(child.wrapping_add(1)))
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        // check if we are in heap-order
        if (*__comp).call_snapshot_scope_id(*__first.offset(child), top) {
            break;
        }
    }
    *__first.offset(__start) = top;
}

#[inline]
pub unsafe fn __sift_down_object(__first: *mut TaggedObject, __comp: *mut LessVoid, __len: isize, mut __start: isize) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len
        && (*__comp).call_object(*__first.offset(child), *__first.offset(child.wrapping_add(1)))
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if (*__comp).call_object(*__first.offset(child), *__first.offset(__start)) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = *IterOpsClassicAlgPolicy::__iter_move::<TaggedObject>(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) = *IterOpsClassicAlgPolicy::__iter_move::<TaggedObject>(__first.offset(child));
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && (*__comp).call_object(*__first.offset(child), *__first.offset(child.wrapping_add(1)))
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        // check if we are in heap-order
        if (*__comp).call_object(*__first.offset(child), top) {
            break;
        }
    }
    *__first.offset(__start) = top;
}

#[inline]
pub unsafe fn __floyd_sift_down_state_transition(
    __first: *mut StateTransition,
    __comp: impl Fn(*const StateTransition, *const StateTransition) -> bool + Copy,
    __len: isize,
) -> *mut StateTransition {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: isize = 0;
    loop {
        child_i = child_i.offset(child.wrapping_add(1));
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len && __comp(child_i, child_i.add(1)) {
            // right-child exists and is greater than left-child
            child_i = child_i.add(1);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        StateTransition::assign_move(hole, IterOpsClassicAlgPolicy::__iter_move::<StateTransition>(child_i));
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_string(
    __first: *mut pair<string, *mut Regexp>,
    __comp: impl Fn(*const pair<string, *mut Regexp>, *const pair<string, *mut Regexp>) -> bool + Copy,
    __len: isize,
) -> *mut pair<string, *mut Regexp> {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: isize = 0;
    loop {
        child_i = child_i.offset(child.wrapping_add(1));
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len && __comp(child_i, child_i.add(1)) {
            // right-child exists and is greater than left-child
            child_i = child_i.add(1);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        pair::<string, *mut Regexp>::assign_move_pair_move(
            hole,
            IterOpsClassicAlgPolicy::__iter_move::<pair<string, *mut Regexp>>(child_i),
        );
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_snapshot_scope_id(
    __first: *mut SnapshotScopeId,
    __comp: *mut LessVoid,
    __len: isize,
) -> *mut SnapshotScopeId {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: isize = 0;
    loop {
        child_i = child_i.offset(child.wrapping_add(1));
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len && (*__comp).call_snapshot_scope_id(*child_i, *child_i.add(1)) {
            // right-child exists and is greater than left-child
            child_i = child_i.add(1);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        *hole = *IterOpsClassicAlgPolicy::__iter_move::<SnapshotScopeId>(child_i);
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_object(
    __first: *mut TaggedObject,
    __comp: *mut LessVoid,
    __len: isize,
) -> *mut TaggedObject {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: isize = 0;
    loop {
        child_i = child_i.offset(child.wrapping_add(1));
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len && (*__comp).call_object(*child_i, *child_i.add(1)) {
            // right-child exists and is greater than left-child
            child_i = child_i.add(1);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        *hole = *IterOpsClassicAlgPolicy::__iter_move::<TaggedObject>(child_i);
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

impl LoadVectorClosure<rt::Vector<i8, 32>, *mut i8> {
    #[inline(always)]
    pub unsafe fn call(this: *const Self, p1: integer_sequence_32) -> rt::Vector<i8, 32> {
        rt::vector::of([
            *(*this).__iter.add(0),
            *(*this).__iter.add(1),
            *(*this).__iter.add(2),
            *(*this).__iter.add(3),
            *(*this).__iter.add(4),
            *(*this).__iter.add(5),
            *(*this).__iter.add(6),
            *(*this).__iter.add(7),
            *(*this).__iter.add(8),
            *(*this).__iter.add(9),
            *(*this).__iter.add(10),
            *(*this).__iter.add(11),
            *(*this).__iter.add(12),
            *(*this).__iter.add(13),
            *(*this).__iter.add(14),
            *(*this).__iter.add(15),
            *(*this).__iter.add(16),
            *(*this).__iter.add(17),
            *(*this).__iter.add(18),
            *(*this).__iter.add(19),
            *(*this).__iter.add(20),
            *(*this).__iter.add(21),
            *(*this).__iter.add(22),
            *(*this).__iter.add(23),
            *(*this).__iter.add(24),
            *(*this).__iter.add(25),
            *(*this).__iter.add(26),
            *(*this).__iter.add(27),
            *(*this).__iter.add(28),
            *(*this).__iter.add(29),
            *(*this).__iter.add(30),
            *(*this).__iter.add(31),
        ])
    }
}

/// x <= y && y <= z
#[inline]
pub unsafe fn __sort3_state_transition(
    __x: *mut StateTransition,
    __y: *mut StateTransition,
    __z: *mut StateTransition,
    __c: impl Fn(*const StateTransition, *const StateTransition) -> bool + Copy,
) -> bool {
    // if x <= y
    if !__c(__y, __x) {
        // if y <= z
        if !__c(__z, __y) {
            // x <= y && y <= z
            // x <= y && y > z
            return false;
        }
        IterOpsClassicAlgPolicy::iter_swap_state_transition(__y, __z); // x <= z && y < z
        // if x > y
        if __c(__y, __x) {
            IterOpsClassicAlgPolicy::iter_swap_state_transition(__x, __y); // x < y && y <= z
        }
        // x <= y && y < z
        return true;
    }
    // x > y, if y > z
    if __c(__z, __y) {
        IterOpsClassicAlgPolicy::iter_swap_state_transition(__x, __z); // x < y && y < z
        return true;
    }
    IterOpsClassicAlgPolicy::iter_swap_state_transition(__x, __y); // x > y && y <= z
    // x < y && x <= z
    // if y > z
    if __c(__z, __y) {
        IterOpsClassicAlgPolicy::iter_swap_state_transition(__y, __z); // x <= y && y < z
    }
    true
}

#[inline]
pub unsafe fn __sort3_string(
    __x: *mut pair<string, *mut Regexp>,
    __y: *mut pair<string, *mut Regexp>,
    __z: *mut pair<string, *mut Regexp>,
    __c: impl Fn(*const pair<string, *mut Regexp>, *const pair<string, *mut Regexp>) -> bool + Copy,
) -> bool {
    // if x <= y
    if !__c(__y, __x) {
        // if y <= z
        if !__c(__z, __y) {
            // x <= y && y <= z
            // x <= y && y > z
            return false;
        }
        IterOpsClassicAlgPolicy::iter_swap_string_ptr::<Regexp>(__y, __z); // x <= z && y < z
        // if x > y
        if __c(__y, __x) {
            IterOpsClassicAlgPolicy::iter_swap_string_ptr::<Regexp>(__x, __y); // x < y && y <= z
        }
        // x <= y && y < z
        return true;
    }
    // x > y, if y > z
    if __c(__z, __y) {
        IterOpsClassicAlgPolicy::iter_swap_string_ptr::<Regexp>(__x, __z); // x < y && y < z
        return true;
    }
    IterOpsClassicAlgPolicy::iter_swap_string_ptr::<Regexp>(__x, __y); // x > y && y <= z
    // x < y && x <= z
    // if y > z
    if __c(__z, __y) {
        IterOpsClassicAlgPolicy::iter_swap_string_ptr::<Regexp>(__y, __z); // x <= y && y < z
    }
    true
}

#[inline]
pub unsafe fn __sort3_snapshot_scope_id(
    __x: *mut SnapshotScopeId,
    __y: *mut SnapshotScopeId,
    __z: *mut SnapshotScopeId,
    __c: *mut LessVoid,
) -> bool {
    // if x <= y
    if !(*__c).call_snapshot_scope_id(*__y, *__x) {
        // if y <= z
        if !(*__c).call_snapshot_scope_id(*__z, *__y) {
            // x <= y && y <= z
            // x <= y && y > z
            return false;
        }
        IterOpsClassicAlgPolicy::iter_swap::<*mut SnapshotScopeId>(__y, __z); // x <= z && y < z
        // if x > y
        if (*__c).call_snapshot_scope_id(*__y, *__x) {
            IterOpsClassicAlgPolicy::iter_swap::<*mut SnapshotScopeId>(__x, __y); // x < y && y <= z
        }
        // x <= y && y < z
        return true;
    }
    // x > y, if y > z
    if (*__c).call_snapshot_scope_id(*__z, *__y) {
        IterOpsClassicAlgPolicy::iter_swap::<*mut SnapshotScopeId>(__x, __z); // x < y && y < z
        return true;
    }
    IterOpsClassicAlgPolicy::iter_swap::<*mut SnapshotScopeId>(__x, __y); // x > y && y <= z
    // x < y && x <= z
    // if y > z
    if (*__c).call_snapshot_scope_id(*__z, *__y) {
        IterOpsClassicAlgPolicy::iter_swap::<*mut SnapshotScopeId>(__y, __z); // x <= y && y < z
    }
    true
}

#[inline]
pub unsafe fn __sort3_object(
    __x: *mut TaggedObject,
    __y: *mut TaggedObject,
    __z: *mut TaggedObject,
    __c: *mut LessVoid,
) -> bool {
    // if x <= y
    if !(*__c).call_object(*__y, *__x) {
        // if y <= z
        if !(*__c).call_object(*__z, *__y) {
            // x <= y && y <= z
            // x <= y && y > z
            return false;
        }
        IterOpsClassicAlgPolicy::iter_swap::<*mut TaggedObject>(__y, __z); // x <= z && y < z
        // if x > y
        if (*__c).call_object(*__y, *__x) {
            IterOpsClassicAlgPolicy::iter_swap::<*mut TaggedObject>(__x, __y); // x < y && y <= z
        }
        // x <= y && y < z
        return true;
    }
    // x > y, if y > z
    if (*__c).call_object(*__z, *__y) {
        IterOpsClassicAlgPolicy::iter_swap::<*mut TaggedObject>(__x, __z); // x < y && y < z
        return true;
    }
    IterOpsClassicAlgPolicy::iter_swap::<*mut TaggedObject>(__x, __y); // x > y && y <= z
    // x < y && x <= z
    // if y > z
    if (*__c).call_object(*__z, *__y) {
        IterOpsClassicAlgPolicy::iter_swap::<*mut TaggedObject>(__y, __z); // x <= y && y < z
    }
    true
}

#[inline]
pub unsafe fn __sort4_state_transition(
    __x1: *mut StateTransition,
    __x2: *mut StateTransition,
    __x3: *mut StateTransition,
    __x4: *mut StateTransition,
    __c: impl Fn(*const StateTransition, *const StateTransition) -> bool + Copy,
) {
    __sort3_state_transition(__x1, __x2, __x3, __c);
    if __c(__x4, __x3) {
        IterOpsClassicAlgPolicy::iter_swap_state_transition(__x3, __x4);
        if __c(__x3, __x2) {
            IterOpsClassicAlgPolicy::iter_swap_state_transition(__x2, __x3);
            if __c(__x2, __x1) {
                IterOpsClassicAlgPolicy::iter_swap_state_transition(__x1, __x2);
            }
        }
    }
}

#[inline]
pub unsafe fn __sort4_string(
    __x1: *mut pair<string, *mut Regexp>,
    __x2: *mut pair<string, *mut Regexp>,
    __x3: *mut pair<string, *mut Regexp>,
    __x4: *mut pair<string, *mut Regexp>,
    __c: impl Fn(*const pair<string, *mut Regexp>, *const pair<string, *mut Regexp>) -> bool + Copy,
) {
    __sort3_string(__x1, __x2, __x3, __c);
    if __c(__x4, __x3) {
        IterOpsClassicAlgPolicy::iter_swap_string_ptr::<Regexp>(__x3, __x4);
        if __c(__x3, __x2) {
            IterOpsClassicAlgPolicy::iter_swap_string_ptr::<Regexp>(__x2, __x3);
            if __c(__x2, __x1) {
                IterOpsClassicAlgPolicy::iter_swap_string_ptr::<Regexp>(__x1, __x2);
            }
        }
    }
}

#[inline]
pub unsafe fn __sort4_snapshot_scope_id(
    __x1: *mut SnapshotScopeId,
    __x2: *mut SnapshotScopeId,
    __x3: *mut SnapshotScopeId,
    __x4: *mut SnapshotScopeId,
    __c: *mut LessVoid,
) {
    __sort3_snapshot_scope_id(__x1, __x2, __x3, __c);
    if (*__c).call_snapshot_scope_id(*__x4, *__x3) {
        IterOpsClassicAlgPolicy::iter_swap::<*mut SnapshotScopeId>(__x3, __x4);
        if (*__c).call_snapshot_scope_id(*__x3, *__x2) {
            IterOpsClassicAlgPolicy::iter_swap::<*mut SnapshotScopeId>(__x2, __x3);
            if (*__c).call_snapshot_scope_id(*__x2, *__x1) {
                IterOpsClassicAlgPolicy::iter_swap::<*mut SnapshotScopeId>(__x1, __x2);
            }
        }
    }
}

#[inline]
pub unsafe fn __sort4_object(
    __x1: *mut TaggedObject,
    __x2: *mut TaggedObject,
    __x3: *mut TaggedObject,
    __x4: *mut TaggedObject,
    __c: *mut LessVoid,
) {
    __sort3_object(__x1, __x2, __x3, __c);
    if (*__c).call_object(*__x4, *__x3) {
        IterOpsClassicAlgPolicy::iter_swap::<*mut TaggedObject>(__x3, __x4);
        if (*__c).call_object(*__x3, *__x2) {
            IterOpsClassicAlgPolicy::iter_swap::<*mut TaggedObject>(__x2, __x3);
            if (*__c).call_object(*__x2, *__x1) {
                IterOpsClassicAlgPolicy::iter_swap::<*mut TaggedObject>(__x1, __x2);
            }
        }
    }
}

#[inline]
pub unsafe fn __sort5_state_transition(
    __x1: *mut StateTransition,
    __x2: *mut StateTransition,
    __x3: *mut StateTransition,
    __x4: *mut StateTransition,
    __x5: *mut StateTransition,
    __comp: impl Fn(*const StateTransition, *const StateTransition) -> bool + Copy,
) {
    __sort4_state_transition(__x1, __x2, __x3, __x4, __comp);
    if __comp(__x5, __x4) {
        IterOpsClassicAlgPolicy::iter_swap_state_transition(__x4, __x5);
        if __comp(__x4, __x3) {
            IterOpsClassicAlgPolicy::iter_swap_state_transition(__x3, __x4);
            if __comp(__x3, __x2) {
                IterOpsClassicAlgPolicy::iter_swap_state_transition(__x2, __x3);
                if __comp(__x2, __x1) {
                    IterOpsClassicAlgPolicy::iter_swap_state_transition(__x1, __x2);
                }
            }
        }
    }
}

#[inline]
pub unsafe fn __sort5_string(
    __x1: *mut pair<string, *mut Regexp>,
    __x2: *mut pair<string, *mut Regexp>,
    __x3: *mut pair<string, *mut Regexp>,
    __x4: *mut pair<string, *mut Regexp>,
    __x5: *mut pair<string, *mut Regexp>,
    __comp: impl Fn(*const pair<string, *mut Regexp>, *const pair<string, *mut Regexp>) -> bool + Copy,
) {
    __sort4_string(__x1, __x2, __x3, __x4, __comp);
    if __comp(__x5, __x4) {
        IterOpsClassicAlgPolicy::iter_swap_string_ptr::<Regexp>(__x4, __x5);
        if __comp(__x4, __x3) {
            IterOpsClassicAlgPolicy::iter_swap_string_ptr::<Regexp>(__x3, __x4);
            if __comp(__x3, __x2) {
                IterOpsClassicAlgPolicy::iter_swap_string_ptr::<Regexp>(__x2, __x3);
                if __comp(__x2, __x1) {
                    IterOpsClassicAlgPolicy::iter_swap_string_ptr::<Regexp>(__x1, __x2);
                }
            }
        }
    }
}

#[inline]
pub unsafe fn __sort5_snapshot_scope_id(
    __x1: *mut SnapshotScopeId,
    __x2: *mut SnapshotScopeId,
    __x3: *mut SnapshotScopeId,
    __x4: *mut SnapshotScopeId,
    __x5: *mut SnapshotScopeId,
    __comp: *mut LessVoid,
) {
    __sort4_snapshot_scope_id(__x1, __x2, __x3, __x4, __comp);
    if (*__comp).call_snapshot_scope_id(*__x5, *__x4) {
        IterOpsClassicAlgPolicy::iter_swap::<*mut SnapshotScopeId>(__x4, __x5);
        if (*__comp).call_snapshot_scope_id(*__x4, *__x3) {
            IterOpsClassicAlgPolicy::iter_swap::<*mut SnapshotScopeId>(__x3, __x4);
            if (*__comp).call_snapshot_scope_id(*__x3, *__x2) {
                IterOpsClassicAlgPolicy::iter_swap::<*mut SnapshotScopeId>(__x2, __x3);
                if (*__comp).call_snapshot_scope_id(*__x2, *__x1) {
                    IterOpsClassicAlgPolicy::iter_swap::<*mut SnapshotScopeId>(__x1, __x2);
                }
            }
        }
    }
}

#[inline]
pub unsafe fn __sort5_object(
    __x1: *mut TaggedObject,
    __x2: *mut TaggedObject,
    __x3: *mut TaggedObject,
    __x4: *mut TaggedObject,
    __x5: *mut TaggedObject,
    __comp: *mut LessVoid,
) {
    __sort4_object(__x1, __x2, __x3, __x4, __comp);
    if (*__comp).call_object(*__x5, *__x4) {
        IterOpsClassicAlgPolicy::iter_swap::<*mut TaggedObject>(__x4, __x5);
        if (*__comp).call_object(*__x4, *__x3) {
            IterOpsClassicAlgPolicy::iter_swap::<*mut TaggedObject>(__x3, __x4);
            if (*__comp).call_object(*__x3, *__x2) {
                IterOpsClassicAlgPolicy::iter_swap::<*mut TaggedObject>(__x2, __x3);
                if (*__comp).call_object(*__x2, *__x1) {
                    IterOpsClassicAlgPolicy::iter_swap::<*mut TaggedObject>(__x1, __x2);
                }
            }
        }
    }
}

/// Sort the iterator range [__first, __last) using the comparator __comp using
/// the insertion sort algorithm.
pub unsafe fn __insertion_sort_state_transition(
    __first: *mut StateTransition,
    __last: *mut StateTransition,
    __comp: impl Fn(*const StateTransition, *const StateTransition) -> bool + Copy,
) {
    if __first == __last {
        return;
    }
    let mut i = __first;
    i = i.add(1);
    while i != __last {
        let mut j = i;
        j = j.sub(1);
        if __comp(i, j) {
            rt::scoped!(
                StateTransition,
                t = StateTransition::new_move(IterOpsClassicAlgPolicy::__iter_move::<StateTransition>(i))
            );
            let mut k = j;
            j = i;
            loop {
                StateTransition::assign_move(j, IterOpsClassicAlgPolicy::__iter_move::<StateTransition>(k));
                j = k;
                if !(j != __first
                    && __comp(&raw const t, {
                        k = k.sub(1);
                        k
                    }))
                {
                    break;
                }
            }
            StateTransition::assign_move(j, &raw mut t);
        }
        i = i.add(1);
    }
}

pub unsafe fn __insertion_sort_string(
    __first: *mut pair<string, *mut Regexp>,
    __last: *mut pair<string, *mut Regexp>,
    __comp: impl Fn(*const pair<string, *mut Regexp>, *const pair<string, *mut Regexp>) -> bool + Copy,
) {
    if __first == __last {
        return;
    }
    let mut i = __first;
    i = i.add(1);
    while i != __last {
        let mut j = i;
        j = j.sub(1);
        if __comp(i, j) {
            rt::scoped!(pair<string, *mut Regexp>, t = pair::<string, *mut Regexp>::new_move(IterOpsClassicAlgPolicy::__iter_move::<pair<string, *mut Regexp>>(i)));
            let mut k = j;
            j = i;
            loop {
                pair::<string, *mut Regexp>::assign_move_pair_move(
                    j,
                    IterOpsClassicAlgPolicy::__iter_move::<pair<string, *mut Regexp>>(k),
                );
                j = k;
                if !(j != __first
                    && __comp(&raw const t, {
                        k = k.sub(1);
                        k
                    }))
                {
                    break;
                }
            }
            pair::<string, *mut Regexp>::assign_move_pair_move(j, &raw mut t);
        }
        i = i.add(1);
    }
}

pub unsafe fn __insertion_sort_usize(
    __first: __wrap_iter<*mut pair<usize, i32>>,
    __last: __wrap_iter<*mut pair<usize, i32>>,
    __comp: *mut LessVoid,
) {
    if eq_wrap_iter::<pair<usize, i32>>(__first, __last) {
        return;
    }
    let mut i = __first;
    __wrap_iter::<*mut pair<usize, i32>>::inc(&raw mut i);
    while !eq_wrap_iter::<pair<usize, i32>>(i, __last) {
        let mut j = i;
        __wrap_iter::<*mut pair<usize, i32>>::dec(&raw mut j);
        if (*__comp).call_pair::<pair<usize, i32>, usize, i32>(*i.deref(), *j.deref()) {
            let mut t = *IterOpsClassicAlgPolicy::__iter_move_2::<pair<usize, i32>>(i);
            let mut k = j;
            j = i;
            loop {
                pair::<usize, i32>::assign_move(
                    j.deref(),
                    IterOpsClassicAlgPolicy::__iter_move_2::<pair<usize, i32>>(k),
                );
                j = k;
                if !(!eq_wrap_iter::<pair<usize, i32>>(j, __first) && {
                    let p = (*__wrap_iter::<*mut pair<usize, i32>>::dec(&raw mut k)).deref() as *const pair<usize, i32>;
                    (*__comp).call_pair::<pair<usize, i32>, usize, i32>(t, *p)
                }) {
                    break;
                }
            }
            pair::<usize, i32>::assign_move(j.deref(), &raw mut t);
        }
        __wrap_iter::<*mut pair<usize, i32>>::inc(&raw mut i);
    }
}

pub unsafe fn __insertion_sort_snapshot_scope_id(
    __first: *mut SnapshotScopeId,
    __last: *mut SnapshotScopeId,
    __comp: *mut LessVoid,
) {
    if __first == __last {
        return;
    }
    let mut i = __first;
    i = i.add(1);
    while i != __last {
        let mut j = i;
        j = j.sub(1);
        if (*__comp).call_snapshot_scope_id(*i, *j) {
            let t = *IterOpsClassicAlgPolicy::__iter_move::<SnapshotScopeId>(i);
            let mut k = j;
            j = i;
            loop {
                *j = *IterOpsClassicAlgPolicy::__iter_move::<SnapshotScopeId>(k);
                j = k;
                if !(j != __first && {
                    k = k.sub(1);
                    let p = k as *const SnapshotScopeId;
                    (*__comp).call_snapshot_scope_id(t, *p)
                }) {
                    break;
                }
            }
            *j = t;
        }
        i = i.add(1);
    }
}

pub unsafe fn __insertion_sort_object(__first: *mut TaggedObject, __last: *mut TaggedObject, __comp: *mut LessVoid) {
    if __first == __last {
        return;
    }
    let mut i = __first;
    i = i.add(1);
    while i != __last {
        let mut j = i;
        j = j.sub(1);
        if (*__comp).call_object(*i, *j) {
            let t = *IterOpsClassicAlgPolicy::__iter_move::<TaggedObject>(i);
            let mut k = j;
            j = i;
            loop {
                *j = *IterOpsClassicAlgPolicy::__iter_move::<TaggedObject>(k);
                j = k;
                if !(j != __first && {
                    k = k.sub(1);
                    let p = k as *const TaggedObject;
                    (*__comp).call_object(t, *p)
                }) {
                    break;
                }
            }
            *j = t;
        }
        i = i.add(1);
    }
}

/// Sort the iterator range [__first, __last) using the comparator __comp using
/// the insertion sort algorithm.  Insertion sort has two loops, outer and inner.
/// The implementation below has no bounds check (unguarded) for the inner loop.
/// Assumes that there is an element in the position (__first - 1) and that each
/// element in the input range is greater or equal to the element at __first - 1.
pub unsafe fn __insertion_sort_unguarded_state_transition(
    __first: *mut StateTransition,
    __last: *mut StateTransition,
    __comp: impl Fn(*const StateTransition, *const StateTransition) -> bool + Copy,
) {
    if __first == __last {
        return;
    }
    let leftmost = __first.sub(1);
    let mut i = __first.add(1);
    while i != __last {
        let mut j = i.sub(1);
        if __comp(i, j) {
            rt::scoped!(
                StateTransition,
                t = StateTransition::new_move(IterOpsClassicAlgPolicy::__iter_move::<StateTransition>(i))
            );
            let mut k = j;
            j = i;
            loop {
                StateTransition::assign_move(j, IterOpsClassicAlgPolicy::__iter_move::<StateTransition>(k));
                j = k;
                rt::check!(k != leftmost, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:293: libc++ Hardening assertion __k != __leftmost failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
                k = k.sub(1);
                if !__comp(&raw const t, k) {
                    break;
                }
            } // No need for bounds check due to the assumption stated above.
            StateTransition::assign_move(j, &raw mut t);
        }
        i = i.add(1);
    }
}

pub unsafe fn __insertion_sort_unguarded_string(
    __first: *mut pair<string, *mut Regexp>,
    __last: *mut pair<string, *mut Regexp>,
    __comp: impl Fn(*const pair<string, *mut Regexp>, *const pair<string, *mut Regexp>) -> bool + Copy,
) {
    if __first == __last {
        return;
    }
    let leftmost = __first.sub(1);
    let mut i = __first.add(1);
    while i != __last {
        let mut j = i.sub(1);
        if __comp(i, j) {
            rt::scoped!(pair<string, *mut Regexp>, t = pair::<string, *mut Regexp>::new_move(IterOpsClassicAlgPolicy::__iter_move::<pair<string, *mut Regexp>>(i)));
            let mut k = j;
            j = i;
            loop {
                pair::<string, *mut Regexp>::assign_move_pair_move(
                    j,
                    IterOpsClassicAlgPolicy::__iter_move::<pair<string, *mut Regexp>>(k),
                );
                j = k;
                rt::check!(k != leftmost, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:293: libc++ Hardening assertion __k != __leftmost failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
                k = k.sub(1);
                if !__comp(&raw const t, k) {
                    break;
                }
            } // No need for bounds check due to the assumption stated above.
            pair::<string, *mut Regexp>::assign_move_pair_move(j, &raw mut t);
        }
        i = i.add(1);
    }
}

pub unsafe fn __insertion_sort_unguarded_snapshot_scope_id(
    __first: *mut SnapshotScopeId,
    __last: *mut SnapshotScopeId,
    __comp: *mut LessVoid,
) {
    if __first == __last {
        return;
    }
    let leftmost = __first.sub(1);
    let mut i = __first.add(1);
    while i != __last {
        let mut j = i.sub(1);
        if (*__comp).call_snapshot_scope_id(*i, *j) {
            let t = *IterOpsClassicAlgPolicy::__iter_move::<SnapshotScopeId>(i);
            let mut k = j;
            j = i;
            loop {
                *j = *IterOpsClassicAlgPolicy::__iter_move::<SnapshotScopeId>(k);
                j = k;
                rt::check!(k != leftmost, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:293: libc++ Hardening assertion __k != __leftmost failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
                k = k.sub(1);
                let p = k as *const SnapshotScopeId;
                if !(*__comp).call_snapshot_scope_id(t, *p) {
                    break;
                }
            } // No need for bounds check due to the assumption stated above.
            *j = t;
        }
        i = i.add(1);
    }
}

pub unsafe fn __insertion_sort_unguarded_object(
    __first: *mut TaggedObject,
    __last: *mut TaggedObject,
    __comp: *mut LessVoid,
) {
    if __first == __last {
        return;
    }
    let leftmost = __first.sub(1);
    let mut i = __first.add(1);
    while i != __last {
        let mut j = i.sub(1);
        if (*__comp).call_object(*i, *j) {
            let t = *IterOpsClassicAlgPolicy::__iter_move::<TaggedObject>(i);
            let mut k = j;
            j = i;
            loop {
                *j = *IterOpsClassicAlgPolicy::__iter_move::<TaggedObject>(k);
                j = k;
                rt::check!(k != leftmost, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:293: libc++ Hardening assertion __k != __leftmost failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
                k = k.sub(1);
                let p = k as *const TaggedObject;
                if !(*__comp).call_object(t, *p) {
                    break;
                }
            } // No need for bounds check due to the assumption stated above.
            *j = t;
        }
        i = i.add(1);
    }
}

pub unsafe fn __insertion_sort_incomplete_state_transition(
    __first: *mut StateTransition,
    mut __last: *mut StateTransition,
    __comp: impl Fn(*const StateTransition, *const StateTransition) -> bool + Copy,
) -> bool {
    match rt::ptr_diff(__last, __first) {
        0 | 1 => return true,
        2 => {
            __last = __last.sub(1);
            if __comp(__last, __first) {
                IterOpsClassicAlgPolicy::iter_swap_state_transition(__first, __last);
            }
            return true;
        }
        3 => {
            __sort3_state_transition(
                __first,
                __first.add(1),
                {
                    __last = __last.sub(1);
                    __last
                },
                __comp,
            );
            return true;
        }
        4 => {
            __sort4_state_transition(
                __first,
                __first.add(1),
                __first.add(2),
                {
                    __last = __last.sub(1);
                    __last
                },
                __comp,
            );
            return true;
        }
        5 => {
            __sort5_state_transition(
                __first,
                __first.add(1),
                __first.add(2),
                __first.add(3),
                {
                    __last = __last.sub(1);
                    __last
                },
                __comp,
            );
            return true;
        }
        _ => {}
    }
    let mut j = __first.add(2);
    __sort3_state_transition(__first, __first.add(1), j, __comp);
    let limit: u32 = 8;
    let mut count: u32 = 0;
    let mut i = j.add(1);
    while i != __last {
        if __comp(i, j) {
            rt::scoped!(
                StateTransition,
                t = StateTransition::new_move(IterOpsClassicAlgPolicy::__iter_move::<StateTransition>(i))
            );
            let mut k = j;
            j = i;
            loop {
                StateTransition::assign_move(j, IterOpsClassicAlgPolicy::__iter_move::<StateTransition>(k));
                j = k;
                if !(j != __first
                    && __comp(&raw const t, {
                        k = k.sub(1);
                        k
                    }))
                {
                    break;
                }
            }
            StateTransition::assign_move(j, &raw mut t);
            count = count.wrapping_add(1);
            if count == limit {
                i = i.add(1);
                return i == __last;
            }
        }
        j = i;
        i = i.add(1);
    }
    true
}

pub unsafe fn __insertion_sort_incomplete_string(
    __first: *mut pair<string, *mut Regexp>,
    mut __last: *mut pair<string, *mut Regexp>,
    __comp: impl Fn(*const pair<string, *mut Regexp>, *const pair<string, *mut Regexp>) -> bool + Copy,
) -> bool {
    match rt::ptr_diff(__last, __first) {
        0 | 1 => return true,
        2 => {
            __last = __last.sub(1);
            if __comp(__last, __first) {
                IterOpsClassicAlgPolicy::iter_swap_string_ptr::<Regexp>(__first, __last);
            }
            return true;
        }
        3 => {
            __sort3_string(
                __first,
                __first.add(1),
                {
                    __last = __last.sub(1);
                    __last
                },
                __comp,
            );
            return true;
        }
        4 => {
            __sort4_string(
                __first,
                __first.add(1),
                __first.add(2),
                {
                    __last = __last.sub(1);
                    __last
                },
                __comp,
            );
            return true;
        }
        5 => {
            __sort5_string(
                __first,
                __first.add(1),
                __first.add(2),
                __first.add(3),
                {
                    __last = __last.sub(1);
                    __last
                },
                __comp,
            );
            return true;
        }
        _ => {}
    }
    let mut j = __first.add(2);
    __sort3_string(__first, __first.add(1), j, __comp);
    let limit: u32 = 8;
    let mut count: u32 = 0;
    let mut i = j.add(1);
    while i != __last {
        if __comp(i, j) {
            rt::scoped!(pair<string, *mut Regexp>, t = pair::<string, *mut Regexp>::new_move(IterOpsClassicAlgPolicy::__iter_move::<pair<string, *mut Regexp>>(i)));
            let mut k = j;
            j = i;
            loop {
                pair::<string, *mut Regexp>::assign_move_pair_move(
                    j,
                    IterOpsClassicAlgPolicy::__iter_move::<pair<string, *mut Regexp>>(k),
                );
                j = k;
                if !(j != __first
                    && __comp(&raw const t, {
                        k = k.sub(1);
                        k
                    }))
                {
                    break;
                }
            }
            pair::<string, *mut Regexp>::assign_move_pair_move(j, &raw mut t);
            count = count.wrapping_add(1);
            if count == limit {
                i = i.add(1);
                return i == __last;
            }
        }
        j = i;
        i = i.add(1);
    }
    true
}

pub unsafe fn __insertion_sort_incomplete_snapshot_scope_id(
    __first: *mut SnapshotScopeId,
    mut __last: *mut SnapshotScopeId,
    __comp: *mut LessVoid,
) -> bool {
    match rt::ptr_diff(__last, __first) {
        0 | 1 => return true,
        2 => {
            __last = __last.sub(1);
            let p = __last as *const SnapshotScopeId;
            let p_2 = __first as *const SnapshotScopeId;
            if (*__comp).call_snapshot_scope_id(*p, *p_2) {
                IterOpsClassicAlgPolicy::iter_swap::<*mut SnapshotScopeId>(__first, __last);
            }
            return true;
        }
        3 => {
            __sort3_snapshot_scope_id(
                __first,
                __first.add(1),
                {
                    __last = __last.sub(1);
                    __last
                },
                __comp,
            );
            return true;
        }
        4 => {
            __sort4_snapshot_scope_id(
                __first,
                __first.add(1),
                __first.add(2),
                {
                    __last = __last.sub(1);
                    __last
                },
                __comp,
            );
            return true;
        }
        5 => {
            __sort5_snapshot_scope_id(
                __first,
                __first.add(1),
                __first.add(2),
                __first.add(3),
                {
                    __last = __last.sub(1);
                    __last
                },
                __comp,
            );
            return true;
        }
        _ => {}
    }
    let mut j = __first.add(2);
    __sort3_snapshot_scope_id(__first, __first.add(1), j, __comp);
    let limit: u32 = 8;
    let mut count: u32 = 0;
    let mut i = j.add(1);
    while i != __last {
        if (*__comp).call_snapshot_scope_id(*i, *j) {
            let t = *IterOpsClassicAlgPolicy::__iter_move::<SnapshotScopeId>(i);
            let mut k = j;
            j = i;
            loop {
                *j = *IterOpsClassicAlgPolicy::__iter_move::<SnapshotScopeId>(k);
                j = k;
                if !(j != __first && {
                    k = k.sub(1);
                    let p = k as *const SnapshotScopeId;
                    (*__comp).call_snapshot_scope_id(t, *p)
                }) {
                    break;
                }
            }
            *j = t;
            count = count.wrapping_add(1);
            if count == limit {
                i = i.add(1);
                return i == __last;
            }
        }
        j = i;
        i = i.add(1);
    }
    true
}

pub unsafe fn __insertion_sort_incomplete_object(
    __first: *mut TaggedObject,
    mut __last: *mut TaggedObject,
    __comp: *mut LessVoid,
) -> bool {
    match rt::ptr_diff(__last, __first) {
        0 | 1 => return true,
        2 => {
            __last = __last.sub(1);
            let p = __last as *const TaggedObject;
            let p_2 = __first as *const TaggedObject;
            if (*__comp).call_object(*p, *p_2) {
                IterOpsClassicAlgPolicy::iter_swap::<*mut TaggedObject>(__first, __last);
            }
            return true;
        }
        3 => {
            __sort3_object(
                __first,
                __first.add(1),
                {
                    __last = __last.sub(1);
                    __last
                },
                __comp,
            );
            return true;
        }
        4 => {
            __sort4_object(
                __first,
                __first.add(1),
                __first.add(2),
                {
                    __last = __last.sub(1);
                    __last
                },
                __comp,
            );
            return true;
        }
        5 => {
            __sort5_object(
                __first,
                __first.add(1),
                __first.add(2),
                __first.add(3),
                {
                    __last = __last.sub(1);
                    __last
                },
                __comp,
            );
            return true;
        }
        _ => {}
    }
    let mut j = __first.add(2);
    __sort3_object(__first, __first.add(1), j, __comp);
    let limit: u32 = 8;
    let mut count: u32 = 0;
    let mut i = j.add(1);
    while i != __last {
        if (*__comp).call_object(*i, *j) {
            let t = *IterOpsClassicAlgPolicy::__iter_move::<TaggedObject>(i);
            let mut k = j;
            j = i;
            loop {
                *j = *IterOpsClassicAlgPolicy::__iter_move::<TaggedObject>(k);
                j = k;
                if !(j != __first && {
                    k = k.sub(1);
                    let p = k as *const TaggedObject;
                    (*__comp).call_object(t, *p)
                }) {
                    break;
                }
            }
            *j = t;
            count = count.wrapping_add(1);
            if count == limit {
                i = i.add(1);
                return i == __last;
            }
        }
        j = i;
        i = i.add(1);
    }
    true
}

/// Partition [__first, __last) using the comparator __comp.  *__first has the
/// chosen pivot.  Elements that are equivalent are kept to the right of the
/// pivot.  Returns the iterator for the pivot and a bool value which is true if
/// the provided range is already sorted, false otherwise.  We assume that the
/// length of the range is at least three elements.
pub unsafe fn __partition_with_equals_on_right_state_transition(
    mut __first: *mut StateTransition,
    mut __last: *mut StateTransition,
    __comp: impl Fn(*const StateTransition, *const StateTransition) -> bool + Copy,
) -> pair<*mut StateTransition, bool> {
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    rt::scoped!(
        StateTransition,
        pivot = StateTransition::new_move(IterOpsClassicAlgPolicy::__iter_move::<StateTransition>(__first))
    );
    // Find the first element greater or equal to the pivot.  It will be always
    // guarded because __introsort will do the median-of-three before calling
    // this.
    loop {
        __first = __first.add(1);
        rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:603: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
        if !__comp(__first, &raw const pivot) {
            break;
        }
    }
    // Find the last element less than the pivot.
    if begin == __first.sub(1) {
        while __first < __last
            && !__comp(
                {
                    __last = __last.sub(1);
                    __last
                },
                &raw const pivot,
            )
        {}
    } else {
        // Guarded.
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:615: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            __last = __last.sub(1);
            if __comp(__last, &raw const pivot) {
                break;
            }
        }
    }
    // If the first element greater than or equal to the pivot is at or after the
    // last element less than the pivot, then we have covered the entire range
    // without swapping elements.  This implies the range is already partitioned.
    let already_partitioned = __first >= __last;
    // Go through the remaining elements.  Swap pairs of elements (one to the
    // right of the pivot and the other to left of the pivot) that are not on the
    // correct side of the pivot.
    while __first < __last {
        IterOpsClassicAlgPolicy::iter_swap_state_transition(__first, __last);
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:633: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            if !__comp(__first, &raw const pivot) {
                break;
            }
        }
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:638: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            __last = __last.sub(1);
            if __comp(__last, &raw const pivot) {
                break;
            }
        }
    }
    // Move the pivot to its correct position.
    let pivot_pos = __first.sub(1);
    if begin != pivot_pos {
        StateTransition::assign_move(begin, IterOpsClassicAlgPolicy::__iter_move::<StateTransition>(pivot_pos));
    }
    StateTransition::assign_move(pivot_pos, &raw mut pivot);
    make_pair::<*mut StateTransition, bool>(pivot_pos, already_partitioned)
}

pub unsafe fn __partition_with_equals_on_right_string(
    mut __first: *mut pair<string, *mut Regexp>,
    mut __last: *mut pair<string, *mut Regexp>,
    __comp: impl Fn(*const pair<string, *mut Regexp>, *const pair<string, *mut Regexp>) -> bool + Copy,
) -> pair<*mut pair<string, *mut Regexp>, bool> {
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    rt::scoped!(pair<string, *mut Regexp>, pivot = pair::<string, *mut Regexp>::new_move(IterOpsClassicAlgPolicy::__iter_move::<pair<string, *mut Regexp>>(__first)));
    // Find the first element greater or equal to the pivot.  It will be always
    // guarded because __introsort will do the median-of-three before calling
    // this.
    loop {
        __first = __first.add(1);
        rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:603: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
        if !__comp(__first, &raw const pivot) {
            break;
        }
    }
    // Find the last element less than the pivot.
    if begin == __first.sub(1) {
        while __first < __last
            && !__comp(
                {
                    __last = __last.sub(1);
                    __last
                },
                &raw const pivot,
            )
        {}
    } else {
        // Guarded.
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:615: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            __last = __last.sub(1);
            if __comp(__last, &raw const pivot) {
                break;
            }
        }
    }
    // If the first element greater than or equal to the pivot is at or after the
    // last element less than the pivot, then we have covered the entire range
    // without swapping elements.  This implies the range is already partitioned.
    let already_partitioned = __first >= __last;
    // Go through the remaining elements.  Swap pairs of elements (one to the
    // right of the pivot and the other to left of the pivot) that are not on the
    // correct side of the pivot.
    while __first < __last {
        IterOpsClassicAlgPolicy::iter_swap_string_ptr::<Regexp>(__first, __last);
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:633: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            if !__comp(__first, &raw const pivot) {
                break;
            }
        }
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:638: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            __last = __last.sub(1);
            if __comp(__last, &raw const pivot) {
                break;
            }
        }
    }
    // Move the pivot to its correct position.
    let pivot_pos = __first.sub(1);
    if begin != pivot_pos {
        pair::<string, *mut Regexp>::assign_move_pair_move(
            begin,
            IterOpsClassicAlgPolicy::__iter_move::<pair<string, *mut Regexp>>(pivot_pos),
        );
    }
    pair::<string, *mut Regexp>::assign_move_pair_move(pivot_pos, &raw mut pivot);
    make_pair::<*mut pair<string, *mut Regexp>, bool>(pivot_pos, already_partitioned)
}

pub unsafe fn __partition_with_equals_on_right_snapshot_scope_id(
    mut __first: *mut SnapshotScopeId,
    mut __last: *mut SnapshotScopeId,
    __comp: *mut LessVoid,
) -> pair<*mut SnapshotScopeId, bool> {
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    let pivot = *IterOpsClassicAlgPolicy::__iter_move::<SnapshotScopeId>(__first);
    // Find the first element greater or equal to the pivot.  It will be always
    // guarded because __introsort will do the median-of-three before calling
    // this.
    loop {
        __first = __first.add(1);
        rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:603: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
        if !(*__comp).call_snapshot_scope_id(*__first, pivot) {
            break;
        }
    }
    // Find the last element less than the pivot.
    if begin == __first.sub(1) {
        while __first < __last
            && !{
                __last = __last.sub(1);
                let p = __last as *const SnapshotScopeId;
                (*__comp).call_snapshot_scope_id(*p, pivot)
            }
        {}
    } else {
        // Guarded.
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:615: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            __last = __last.sub(1);
            if (*__comp).call_snapshot_scope_id(*__last, pivot) {
                break;
            }
        }
    }
    // If the first element greater than or equal to the pivot is at or after the
    // last element less than the pivot, then we have covered the entire range
    // without swapping elements.  This implies the range is already partitioned.
    let already_partitioned = __first >= __last;
    // Go through the remaining elements.  Swap pairs of elements (one to the
    // right of the pivot and the other to left of the pivot) that are not on the
    // correct side of the pivot.
    while __first < __last {
        IterOpsClassicAlgPolicy::iter_swap::<*mut SnapshotScopeId>(__first, __last);
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:633: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            if !(*__comp).call_snapshot_scope_id(*__first, pivot) {
                break;
            }
        }
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:638: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            __last = __last.sub(1);
            if (*__comp).call_snapshot_scope_id(*__last, pivot) {
                break;
            }
        }
    }
    // Move the pivot to its correct position.
    let pivot_pos = __first.sub(1);
    if begin != pivot_pos {
        *begin = *IterOpsClassicAlgPolicy::__iter_move::<SnapshotScopeId>(pivot_pos);
    }
    *pivot_pos = pivot;
    make_pair::<*mut SnapshotScopeId, bool>(pivot_pos, already_partitioned)
}

pub unsafe fn __partition_with_equals_on_right_object(
    mut __first: *mut TaggedObject,
    mut __last: *mut TaggedObject,
    __comp: *mut LessVoid,
) -> pair<*mut TaggedObject, bool> {
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    let pivot = *IterOpsClassicAlgPolicy::__iter_move::<TaggedObject>(__first);
    // Find the first element greater or equal to the pivot.  It will be always
    // guarded because __introsort will do the median-of-three before calling
    // this.
    loop {
        __first = __first.add(1);
        rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:603: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
        if !(*__comp).call_object(*__first, pivot) {
            break;
        }
    }
    // Find the last element less than the pivot.
    if begin == __first.sub(1) {
        while __first < __last
            && !{
                __last = __last.sub(1);
                let p = __last as *const TaggedObject;
                (*__comp).call_object(*p, pivot)
            }
        {}
    } else {
        // Guarded.
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:615: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            __last = __last.sub(1);
            if (*__comp).call_object(*__last, pivot) {
                break;
            }
        }
    }
    // If the first element greater than or equal to the pivot is at or after the
    // last element less than the pivot, then we have covered the entire range
    // without swapping elements.  This implies the range is already partitioned.
    let already_partitioned = __first >= __last;
    // Go through the remaining elements.  Swap pairs of elements (one to the
    // right of the pivot and the other to left of the pivot) that are not on the
    // correct side of the pivot.
    while __first < __last {
        IterOpsClassicAlgPolicy::iter_swap::<*mut TaggedObject>(__first, __last);
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:633: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            if !(*__comp).call_object(*__first, pivot) {
                break;
            }
        }
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:638: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            __last = __last.sub(1);
            if (*__comp).call_object(*__last, pivot) {
                break;
            }
        }
    }
    // Move the pivot to its correct position.
    let pivot_pos = __first.sub(1);
    if begin != pivot_pos {
        *begin = *IterOpsClassicAlgPolicy::__iter_move::<TaggedObject>(pivot_pos);
    }
    *pivot_pos = pivot;
    make_pair::<*mut TaggedObject, bool>(pivot_pos, already_partitioned)
}

/// Similar to the above function.  Elements equivalent to the pivot are put to
/// the left of the pivot.  Returns the iterator to the pivot element.
pub unsafe fn __partition_with_equals_on_left_state_transition(
    mut __first: *mut StateTransition,
    mut __last: *mut StateTransition,
    __comp: impl Fn(*const StateTransition, *const StateTransition) -> bool + Copy,
) -> *mut StateTransition {
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    rt::scoped!(
        StateTransition,
        pivot = StateTransition::new_move(IterOpsClassicAlgPolicy::__iter_move::<StateTransition>(__first))
    );
    if __comp(&raw const pivot, __last.sub(1)) {
        // Guarded.
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:669: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            if __comp(&raw const pivot, __first) {
                break;
            }
        }
    } else {
        while {
            __first = __first.add(1);
            __first
        } < __last
            && !__comp(&raw const pivot, __first)
        {}
    }
    if __first < __last {
        // It will be always guarded because __introsort will do the
        // median-of-three before calling this.
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:682: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            __last = __last.sub(1);
            if !__comp(&raw const pivot, __last) {
                break;
            }
        }
    }
    while __first < __last {
        IterOpsClassicAlgPolicy::iter_swap_state_transition(__first, __last);
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:692: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            if __comp(&raw const pivot, __first) {
                break;
            }
        }
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:697: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            __last = __last.sub(1);
            if !__comp(&raw const pivot, __last) {
                break;
            }
        }
    }
    let pivot_pos = __first.sub(1);
    if begin != pivot_pos {
        StateTransition::assign_move(begin, IterOpsClassicAlgPolicy::__iter_move::<StateTransition>(pivot_pos));
    }
    StateTransition::assign_move(pivot_pos, &raw mut pivot);
    __first
}

pub unsafe fn __partition_with_equals_on_left_string(
    mut __first: *mut pair<string, *mut Regexp>,
    mut __last: *mut pair<string, *mut Regexp>,
    __comp: impl Fn(*const pair<string, *mut Regexp>, *const pair<string, *mut Regexp>) -> bool + Copy,
) -> *mut pair<string, *mut Regexp> {
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    rt::scoped!(pair<string, *mut Regexp>, pivot = pair::<string, *mut Regexp>::new_move(IterOpsClassicAlgPolicy::__iter_move::<pair<string, *mut Regexp>>(__first)));
    if __comp(&raw const pivot, __last.sub(1)) {
        // Guarded.
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:669: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            if __comp(&raw const pivot, __first) {
                break;
            }
        }
    } else {
        while {
            __first = __first.add(1);
            __first
        } < __last
            && !__comp(&raw const pivot, __first)
        {}
    }
    if __first < __last {
        // It will be always guarded because __introsort will do the
        // median-of-three before calling this.
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:682: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            __last = __last.sub(1);
            if !__comp(&raw const pivot, __last) {
                break;
            }
        }
    }
    while __first < __last {
        IterOpsClassicAlgPolicy::iter_swap_string_ptr::<Regexp>(__first, __last);
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:692: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            if __comp(&raw const pivot, __first) {
                break;
            }
        }
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:697: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            __last = __last.sub(1);
            if !__comp(&raw const pivot, __last) {
                break;
            }
        }
    }
    let pivot_pos = __first.sub(1);
    if begin != pivot_pos {
        pair::<string, *mut Regexp>::assign_move_pair_move(
            begin,
            IterOpsClassicAlgPolicy::__iter_move::<pair<string, *mut Regexp>>(pivot_pos),
        );
    }
    pair::<string, *mut Regexp>::assign_move_pair_move(pivot_pos, &raw mut pivot);
    __first
}

pub unsafe fn __partition_with_equals_on_left_snapshot_scope_id(
    mut __first: *mut SnapshotScopeId,
    mut __last: *mut SnapshotScopeId,
    __comp: *mut LessVoid,
) -> *mut SnapshotScopeId {
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    let pivot = *IterOpsClassicAlgPolicy::__iter_move::<SnapshotScopeId>(__first);
    if (*__comp).call_snapshot_scope_id(pivot, *__last.sub(1)) {
        // Guarded.
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:669: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            if (*__comp).call_snapshot_scope_id(pivot, *__first) {
                break;
            }
        }
    } else {
        while {
            __first = __first.add(1);
            __first
        } < __last
            && !(*__comp).call_snapshot_scope_id(pivot, *__first)
        {}
    }
    if __first < __last {
        // It will be always guarded because __introsort will do the
        // median-of-three before calling this.
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:682: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            __last = __last.sub(1);
            if !(*__comp).call_snapshot_scope_id(pivot, *__last) {
                break;
            }
        }
    }
    while __first < __last {
        IterOpsClassicAlgPolicy::iter_swap::<*mut SnapshotScopeId>(__first, __last);
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:692: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            if (*__comp).call_snapshot_scope_id(pivot, *__first) {
                break;
            }
        }
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:697: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            __last = __last.sub(1);
            if !(*__comp).call_snapshot_scope_id(pivot, *__last) {
                break;
            }
        }
    }
    let pivot_pos = __first.sub(1);
    if begin != pivot_pos {
        *begin = *IterOpsClassicAlgPolicy::__iter_move::<SnapshotScopeId>(pivot_pos);
    }
    *pivot_pos = pivot;
    __first
}

pub unsafe fn __partition_with_equals_on_left_object(
    mut __first: *mut TaggedObject,
    mut __last: *mut TaggedObject,
    __comp: *mut LessVoid,
) -> *mut TaggedObject {
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    let pivot = *IterOpsClassicAlgPolicy::__iter_move::<TaggedObject>(__first);
    if (*__comp).call_object(pivot, *__last.sub(1)) {
        // Guarded.
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:669: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            if (*__comp).call_object(pivot, *__first) {
                break;
            }
        }
    } else {
        while {
            __first = __first.add(1);
            __first
        } < __last
            && !(*__comp).call_object(pivot, *__first)
        {}
    }
    if __first < __last {
        // It will be always guarded because __introsort will do the
        // median-of-three before calling this.
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:682: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            __last = __last.sub(1);
            if !(*__comp).call_object(pivot, *__last) {
                break;
            }
        }
    }
    while __first < __last {
        IterOpsClassicAlgPolicy::iter_swap::<*mut TaggedObject>(__first, __last);
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:692: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            if (*__comp).call_object(pivot, *__first) {
                break;
            }
        }
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:697: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            __last = __last.sub(1);
            if !(*__comp).call_object(pivot, *__last) {
                break;
            }
        }
    }
    let pivot_pos = __first.sub(1);
    if begin != pivot_pos {
        *begin = *IterOpsClassicAlgPolicy::__iter_move::<TaggedObject>(pivot_pos);
    }
    *pivot_pos = pivot;
    __first
}

/// The main sorting function.  Implements introsort combined with other ideas:
///  - option of using block quick sort for partitioning,
///  - guarded and unguarded insertion sort for small lengths,
///  - Tuckey's ninther technique for computing the pivot,
///  - check on whether partition was not required.
/// The implementation is partly based on Orson Peters' pattern-defeating
/// quicksort, published at: <https://github.com/orlp/pdqsort>.
pub unsafe fn __introsort_state_transition(
    mut __first: *mut StateTransition,
    mut __last: *mut StateTransition,
    __comp: impl Fn(*const StateTransition, *const StateTransition) -> bool + Copy,
    mut __depth: isize,
    mut __leftmost: bool,
) {
    // Upper bound for using insertion sort for sorting.
    let limit: isize = 24;
    // Lower bound for using Tuckey's ninther technique for median computation.
    let ninther_threshold: isize = 128;
    loop {
        let len: isize = rt::ptr_diff(__last, __first);
        match len {
            0 | 1 => return,
            2 => {
                __last = __last.sub(1);
                if __comp(__last, __first) {
                    IterOpsClassicAlgPolicy::iter_swap_state_transition(__first, __last);
                }
                return;
            }
            3 => {
                __sort3_state_transition(
                    __first,
                    __first.add(1),
                    {
                        __last = __last.sub(1);
                        __last
                    },
                    __comp,
                );
                return;
            }
            4 => {
                __sort4_state_transition(
                    __first,
                    __first.add(1),
                    __first.add(2),
                    {
                        __last = __last.sub(1);
                        __last
                    },
                    __comp,
                );
                return;
            }
            5 => {
                __sort5_state_transition(
                    __first,
                    __first.add(1),
                    __first.add(2),
                    __first.add(3),
                    {
                        __last = __last.sub(1);
                        __last
                    },
                    __comp,
                );
                return;
            }
            _ => {}
        }
        // Use insertion sort if the length of the range is below the specified limit.
        if len < limit {
            if __leftmost {
                __insertion_sort_state_transition(__first, __last, __comp);
            } else {
                __insertion_sort_unguarded_state_transition(__first, __last, __comp);
            }
            return;
        }
        if __depth == 0 {
            // Fallback to heap sort as Introsort suggests.
            __partial_sort_state_transition(__first, __last, __last, __comp);
            return;
        }
        __depth = __depth.wrapping_sub(1);
        let half_len = len / 2;
        // Use Tuckey's ninther technique or median of 3 for pivot selection
        // depending on the length of the range being sorted.
        if len > ninther_threshold {
            __sort3_state_transition(__first, __first.offset(half_len), __last.sub(1), __comp);
            __sort3_state_transition(__first.add(1), __first.offset(half_len - 1), __last.sub(2), __comp);
            __sort3_state_transition(__first.add(2), __first.offset(half_len + 1), __last.sub(3), __comp);
            __sort3_state_transition(
                __first.offset(half_len - 1),
                __first.offset(half_len),
                __first.offset(half_len + 1),
                __comp,
            );
            IterOpsClassicAlgPolicy::iter_swap_state_transition(__first, __first.offset(half_len));
        } else {
            __sort3_state_transition(__first.offset(half_len), __first, __last.sub(1), __comp);
        }
        // The elements to the left of the current iterator range are already
        // sorted.  If the current iterator range to be sorted is not the
        // leftmost part of the entire iterator range and the pivot is same as
        // the highest element in the range to the left, then we know that all
        // the elements in the range [first, pivot] would be equal to the pivot,
        // assuming the equal elements are put on the left side when
        // partitioned.  This also means that we do not need to sort the left
        // side of the partition.
        if !__leftmost && !__comp(__first.sub(1), __first) {
            __first = __partition_with_equals_on_left_state_transition(__first, __last, __comp);
            continue;
        }
        // Use bitset partition only if asked for.
        let ret_ = __partition_with_equals_on_right_state_transition(__first, __last, __comp);
        let mut i = ret_.first;
        // [__first, __i) < *__i and *__i <= [__i+1, __last)
        // If we were given a perfect partition, see if insertion sort is quick...
        if ret_.second {
            let fs = __insertion_sort_incomplete_state_transition(__first, i, __comp);
            if __insertion_sort_incomplete_state_transition(i.add(1), __last, __comp) {
                if fs {
                    return;
                }
                __last = i;
                continue;
            } else if fs {
                i = i.add(1);
                __first = i;
                continue;
            }
        }
        // Sort the left partiton recursively and the right partition with tail recursion elimination.
        __introsort_state_transition(__first, i, __comp, __depth, __leftmost);
        __leftmost = false;
        i = i.add(1);
        __first = i;
    }
}

pub unsafe fn __introsort_string(
    mut __first: *mut pair<string, *mut Regexp>,
    mut __last: *mut pair<string, *mut Regexp>,
    __comp: impl Fn(*const pair<string, *mut Regexp>, *const pair<string, *mut Regexp>) -> bool + Copy,
    mut __depth: isize,
    mut __leftmost: bool,
) {
    // Upper bound for using insertion sort for sorting.
    let limit: isize = 24;
    // Lower bound for using Tuckey's ninther technique for median computation.
    let ninther_threshold: isize = 128;
    loop {
        let len: isize = rt::ptr_diff(__last, __first);
        match len {
            0 | 1 => return,
            2 => {
                __last = __last.sub(1);
                if __comp(__last, __first) {
                    IterOpsClassicAlgPolicy::iter_swap_string_ptr::<Regexp>(__first, __last);
                }
                return;
            }
            3 => {
                __sort3_string(
                    __first,
                    __first.add(1),
                    {
                        __last = __last.sub(1);
                        __last
                    },
                    __comp,
                );
                return;
            }
            4 => {
                __sort4_string(
                    __first,
                    __first.add(1),
                    __first.add(2),
                    {
                        __last = __last.sub(1);
                        __last
                    },
                    __comp,
                );
                return;
            }
            5 => {
                __sort5_string(
                    __first,
                    __first.add(1),
                    __first.add(2),
                    __first.add(3),
                    {
                        __last = __last.sub(1);
                        __last
                    },
                    __comp,
                );
                return;
            }
            _ => {}
        }
        // Use insertion sort if the length of the range is below the specified limit.
        if len < limit {
            if __leftmost {
                __insertion_sort_string(__first, __last, __comp);
            } else {
                __insertion_sort_unguarded_string(__first, __last, __comp);
            }
            return;
        }
        if __depth == 0 {
            // Fallback to heap sort as Introsort suggests.
            __partial_sort_string(__first, __last, __last, __comp);
            return;
        }
        __depth = __depth.wrapping_sub(1);
        let half_len = len / 2;
        // Use Tuckey's ninther technique or median of 3 for pivot selection
        // depending on the length of the range being sorted.
        if len > ninther_threshold {
            __sort3_string(__first, __first.offset(half_len), __last.sub(1), __comp);
            __sort3_string(__first.add(1), __first.offset(half_len - 1), __last.sub(2), __comp);
            __sort3_string(__first.add(2), __first.offset(half_len + 1), __last.sub(3), __comp);
            __sort3_string(
                __first.offset(half_len - 1),
                __first.offset(half_len),
                __first.offset(half_len + 1),
                __comp,
            );
            IterOpsClassicAlgPolicy::iter_swap_string_ptr::<Regexp>(__first, __first.offset(half_len));
        } else {
            __sort3_string(__first.offset(half_len), __first, __last.sub(1), __comp);
        }
        // The elements to the left of the current iterator range are already
        // sorted.  If the current iterator range to be sorted is not the
        // leftmost part of the entire iterator range and the pivot is same as
        // the highest element in the range to the left, then we know that all
        // the elements in the range [first, pivot] would be equal to the pivot,
        // assuming the equal elements are put on the left side when
        // partitioned.  This also means that we do not need to sort the left
        // side of the partition.
        if !__leftmost && !__comp(__first.sub(1), __first) {
            __first = __partition_with_equals_on_left_string(__first, __last, __comp);
            continue;
        }
        // Use bitset partition only if asked for.
        let ret_ = __partition_with_equals_on_right_string(__first, __last, __comp);
        let mut i = ret_.first;
        // [__first, __i) < *__i and *__i <= [__i+1, __last)
        // If we were given a perfect partition, see if insertion sort is quick...
        if ret_.second {
            let fs = __insertion_sort_incomplete_string(__first, i, __comp);
            if __insertion_sort_incomplete_string(i.add(1), __last, __comp) {
                if fs {
                    return;
                }
                __last = i;
                continue;
            } else if fs {
                i = i.add(1);
                __first = i;
                continue;
            }
        }
        // Sort the left partiton recursively and the right partition with tail recursion elimination.
        __introsort_string(__first, i, __comp, __depth, __leftmost);
        __leftmost = false;
        i = i.add(1);
        __first = i;
    }
}

pub unsafe fn __introsort_snapshot_scope_id(
    mut __first: *mut SnapshotScopeId,
    mut __last: *mut SnapshotScopeId,
    __comp: *mut LessVoid,
    mut __depth: isize,
    mut __leftmost: bool,
) {
    // Upper bound for using insertion sort for sorting.
    let limit: isize = 24;
    // Lower bound for using Tuckey's ninther technique for median computation.
    let ninther_threshold: isize = 128;
    loop {
        let len: isize = rt::ptr_diff(__last, __first);
        match len {
            0 | 1 => return,
            2 => {
                __last = __last.sub(1);
                let p = __last as *const SnapshotScopeId;
                let p_2 = __first as *const SnapshotScopeId;
                if (*__comp).call_snapshot_scope_id(*p, *p_2) {
                    IterOpsClassicAlgPolicy::iter_swap::<*mut SnapshotScopeId>(__first, __last);
                }
                return;
            }
            3 => {
                __sort3_snapshot_scope_id(
                    __first,
                    __first.add(1),
                    {
                        __last = __last.sub(1);
                        __last
                    },
                    __comp,
                );
                return;
            }
            4 => {
                __sort4_snapshot_scope_id(
                    __first,
                    __first.add(1),
                    __first.add(2),
                    {
                        __last = __last.sub(1);
                        __last
                    },
                    __comp,
                );
                return;
            }
            5 => {
                __sort5_snapshot_scope_id(
                    __first,
                    __first.add(1),
                    __first.add(2),
                    __first.add(3),
                    {
                        __last = __last.sub(1);
                        __last
                    },
                    __comp,
                );
                return;
            }
            _ => {}
        }
        // Use insertion sort if the length of the range is below the specified limit.
        if len < limit {
            if __leftmost {
                __insertion_sort_snapshot_scope_id(__first, __last, __comp);
            } else {
                __insertion_sort_unguarded_snapshot_scope_id(__first, __last, __comp);
            }
            return;
        }
        if __depth == 0 {
            // Fallback to heap sort as Introsort suggests.
            __partial_sort::<SnapshotScopeId, LessVoid>(__first, __last, __last, __comp);
            return;
        }
        __depth = __depth.wrapping_sub(1);
        let half_len = len / 2;
        // Use Tuckey's ninther technique or median of 3 for pivot selection
        // depending on the length of the range being sorted.
        if len > ninther_threshold {
            __sort3_snapshot_scope_id(__first, __first.offset(half_len), __last.sub(1), __comp);
            __sort3_snapshot_scope_id(__first.add(1), __first.offset(half_len - 1), __last.sub(2), __comp);
            __sort3_snapshot_scope_id(__first.add(2), __first.offset(half_len + 1), __last.sub(3), __comp);
            __sort3_snapshot_scope_id(
                __first.offset(half_len - 1),
                __first.offset(half_len),
                __first.offset(half_len + 1),
                __comp,
            );
            IterOpsClassicAlgPolicy::iter_swap::<*mut SnapshotScopeId>(__first, __first.offset(half_len));
        } else {
            __sort3_snapshot_scope_id(__first.offset(half_len), __first, __last.sub(1), __comp);
        }
        // The elements to the left of the current iterator range are already
        // sorted.  If the current iterator range to be sorted is not the
        // leftmost part of the entire iterator range and the pivot is same as
        // the highest element in the range to the left, then we know that all
        // the elements in the range [first, pivot] would be equal to the pivot,
        // assuming the equal elements are put on the left side when
        // partitioned.  This also means that we do not need to sort the left
        // side of the partition.
        if !__leftmost && !(*__comp).call_snapshot_scope_id(*__first.sub(1), *__first) {
            __first = __partition_with_equals_on_left_snapshot_scope_id(__first, __last, __comp);
            continue;
        }
        // Use bitset partition only if asked for.
        let ret_ = __partition_with_equals_on_right_snapshot_scope_id(__first, __last, __comp);
        let mut i = ret_.first;
        // [__first, __i) < *__i and *__i <= [__i+1, __last)
        // If we were given a perfect partition, see if insertion sort is quick...
        if ret_.second {
            let fs = __insertion_sort_incomplete_snapshot_scope_id(__first, i, __comp);
            if __insertion_sort_incomplete_snapshot_scope_id(i.add(1), __last, __comp) {
                if fs {
                    return;
                }
                __last = i;
                continue;
            } else if fs {
                i = i.add(1);
                __first = i;
                continue;
            }
        }
        // Sort the left partiton recursively and the right partition with tail recursion elimination.
        __introsort_snapshot_scope_id(__first, i, __comp, __depth, __leftmost);
        __leftmost = false;
        i = i.add(1);
        __first = i;
    }
}

pub unsafe fn __introsort_object(
    mut __first: *mut TaggedObject,
    mut __last: *mut TaggedObject,
    __comp: *mut LessVoid,
    mut __depth: isize,
    mut __leftmost: bool,
) {
    // Upper bound for using insertion sort for sorting.
    let limit: isize = 24;
    // Lower bound for using Tuckey's ninther technique for median computation.
    let ninther_threshold: isize = 128;
    loop {
        let len: isize = rt::ptr_diff(__last, __first);
        match len {
            0 | 1 => return,
            2 => {
                __last = __last.sub(1);
                let p = __last as *const TaggedObject;
                let p_2 = __first as *const TaggedObject;
                if (*__comp).call_object(*p, *p_2) {
                    IterOpsClassicAlgPolicy::iter_swap::<*mut TaggedObject>(__first, __last);
                }
                return;
            }
            3 => {
                __sort3_object(
                    __first,
                    __first.add(1),
                    {
                        __last = __last.sub(1);
                        __last
                    },
                    __comp,
                );
                return;
            }
            4 => {
                __sort4_object(
                    __first,
                    __first.add(1),
                    __first.add(2),
                    {
                        __last = __last.sub(1);
                        __last
                    },
                    __comp,
                );
                return;
            }
            5 => {
                __sort5_object(
                    __first,
                    __first.add(1),
                    __first.add(2),
                    __first.add(3),
                    {
                        __last = __last.sub(1);
                        __last
                    },
                    __comp,
                );
                return;
            }
            _ => {}
        }
        // Use insertion sort if the length of the range is below the specified limit.
        if len < limit {
            if __leftmost {
                __insertion_sort_object(__first, __last, __comp);
            } else {
                __insertion_sort_unguarded_object(__first, __last, __comp);
            }
            return;
        }
        if __depth == 0 {
            // Fallback to heap sort as Introsort suggests.
            __partial_sort::<TaggedObject, LessVoid>(__first, __last, __last, __comp);
            return;
        }
        __depth = __depth.wrapping_sub(1);
        let half_len = len / 2;
        // Use Tuckey's ninther technique or median of 3 for pivot selection
        // depending on the length of the range being sorted.
        if len > ninther_threshold {
            __sort3_object(__first, __first.offset(half_len), __last.sub(1), __comp);
            __sort3_object(__first.add(1), __first.offset(half_len - 1), __last.sub(2), __comp);
            __sort3_object(__first.add(2), __first.offset(half_len + 1), __last.sub(3), __comp);
            __sort3_object(
                __first.offset(half_len - 1),
                __first.offset(half_len),
                __first.offset(half_len + 1),
                __comp,
            );
            IterOpsClassicAlgPolicy::iter_swap::<*mut TaggedObject>(__first, __first.offset(half_len));
        } else {
            __sort3_object(__first.offset(half_len), __first, __last.sub(1), __comp);
        }
        // The elements to the left of the current iterator range are already
        // sorted.  If the current iterator range to be sorted is not the
        // leftmost part of the entire iterator range and the pivot is same as
        // the highest element in the range to the left, then we know that all
        // the elements in the range [first, pivot] would be equal to the pivot,
        // assuming the equal elements are put on the left side when
        // partitioned.  This also means that we do not need to sort the left
        // side of the partition.
        if !__leftmost && !(*__comp).call_object(*__first.sub(1), *__first) {
            __first = __partition_with_equals_on_left_object(__first, __last, __comp);
            continue;
        }
        // Use bitset partition only if asked for.
        let ret_ = __partition_with_equals_on_right_object(__first, __last, __comp);
        let mut i = ret_.first;
        // [__first, __i) < *__i and *__i <= [__i+1, __last)
        // If we were given a perfect partition, see if insertion sort is quick...
        if ret_.second {
            let fs = __insertion_sort_incomplete_object(__first, i, __comp);
            if __insertion_sort_incomplete_object(i.add(1), __last, __comp) {
                if fs {
                    return;
                }
                __last = i;
                continue;
            } else if fs {
                i = i.add(1);
                __first = i;
                continue;
            }
        }
        // Sort the left partiton recursively and the right partition with tail recursion elimination.
        __introsort_object(__first, i, __comp, __depth, __leftmost);
        __leftmost = false;
        i = i.add(1);
        __first = i;
    }
}

#[inline]
pub unsafe fn __sort_dispatch_state_transition(
    __first: *mut StateTransition,
    __last: *mut StateTransition,
    __comp: impl Fn(*const StateTransition, *const StateTransition) -> bool + Copy,
) {
    // log(0) is undefined, so don't try computing the depth
    if __first == __last {
        return;
    }
    let depth_limit = 2usize.wrapping_mul(__bit_log2(__to_unsigned_like(rt::ptr_diff(__last, __first)))) as isize;
    // Only use bitset partitioning for arithmetic types.  We should also check
    // that the default comparator is in use so that we are sure that there are no
    // branches in the comparator.
    __introsort_state_transition(__first, __last, __comp, depth_limit, true);
}

#[inline]
pub unsafe fn __sort_dispatch_string(
    __first: *mut pair<string, *mut Regexp>,
    __last: *mut pair<string, *mut Regexp>,
    __comp: impl Fn(*const pair<string, *mut Regexp>, *const pair<string, *mut Regexp>) -> bool + Copy,
) {
    // log(0) is undefined, so don't try computing the depth
    if __first == __last {
        return;
    }
    let depth_limit = 2usize.wrapping_mul(__bit_log2(__to_unsigned_like(rt::ptr_diff(__last, __first)))) as isize;
    // Only use bitset partitioning for arithmetic types.  We should also check
    // that the default comparator is in use so that we are sure that there are no
    // branches in the comparator.
    __introsort_string(__first, __last, __comp, depth_limit, true);
}

pub unsafe fn __sort_dispatch_i8(__first: *mut i8, __last: *mut i8, p3: LessVoid) {
    let mut comp = rt::room!(__less<i8>);
    __sort_i8(__first, __last, &raw mut comp);
}

#[inline]
pub unsafe fn __sort_impl_state_transition(
    __first: __wrap_iter<*mut StateTransition>,
    __last: __wrap_iter<*mut StateTransition>,
    __comp: impl Fn(*const StateTransition, *const StateTransition) -> bool + Copy,
) {
    __sort_dispatch_state_transition(
        __unwrap_iter_2::<
            __wrap_iter<*mut StateTransition>,
            *mut StateTransition,
            __unwrap_iter_impl<__wrap_iter<*mut StateTransition>>,
        >(__first),
        __unwrap_iter_2::<
            __wrap_iter<*mut StateTransition>,
            *mut StateTransition,
            __unwrap_iter_impl<__wrap_iter<*mut StateTransition>>,
        >(__last),
        __comp,
    );
}

#[inline]
pub unsafe fn __sort_impl_string(
    __first: __wrap_iter<*mut pair<string, *mut Regexp>>,
    __last: __wrap_iter<*mut pair<string, *mut Regexp>>,
    __comp: impl Fn(*const pair<string, *mut Regexp>, *const pair<string, *mut Regexp>) -> bool + Copy,
) {
    __sort_dispatch_string(
        __unwrap_iter_2::<
            __wrap_iter<*mut pair<string, *mut Regexp>>,
            *mut pair<string, *mut Regexp>,
            __unwrap_iter_impl<__wrap_iter<*mut pair<string, *mut Regexp>>>,
        >(__first),
        __unwrap_iter_2::<
            __wrap_iter<*mut pair<string, *mut Regexp>>,
            *mut pair<string, *mut Regexp>,
            __unwrap_iter_impl<__wrap_iter<*mut pair<string, *mut Regexp>>>,
        >(__last),
        __comp,
    );
}

#[inline]
pub unsafe fn sort_state_transition(
    __first: __wrap_iter<*mut StateTransition>,
    __last: __wrap_iter<*mut StateTransition>,
    __comp: impl Fn(*const StateTransition, *const StateTransition) -> bool + Copy,
) {
    __sort_impl_state_transition(__first, __last, __comp);
}

#[inline]
pub unsafe fn sort_string(
    __first: __wrap_iter<*mut pair<string, *mut Regexp>>,
    __last: __wrap_iter<*mut pair<string, *mut Regexp>>,
    __comp: impl Fn(*const pair<string, *mut Regexp>, *const pair<string, *mut Regexp>) -> bool + Copy,
) {
    __sort_impl_string(__first, __last, __comp);
}

#[inline]
pub unsafe fn __sort_heap_state_transition(
    __first: *mut StateTransition,
    mut __last: *mut StateTransition,
    __comp: impl Fn(*const StateTransition, *const StateTransition) -> bool + Copy,
) {
    let __comp_ref = __comp;
    let mut n: isize = rt::ptr_diff(__last, __first);
    while n > 1 {
        __pop_heap_state_transition(__first, __last, __comp_ref, n);
        __last = __last.sub(1);
        n -= 1;
    }
}

#[inline]
pub unsafe fn __sort_heap_string(
    __first: *mut pair<string, *mut Regexp>,
    mut __last: *mut pair<string, *mut Regexp>,
    __comp: impl Fn(*const pair<string, *mut Regexp>, *const pair<string, *mut Regexp>) -> bool + Copy,
) {
    let __comp_ref = __comp;
    let mut n: isize = rt::ptr_diff(__last, __first);
    while n > 1 {
        __pop_heap_string(__first, __last, __comp_ref, n);
        __last = __last.sub(1);
        n -= 1;
    }
}

pub unsafe fn __insertion_sort_move(
    mut __first1: __wrap_iter<*mut pair<usize, i32>>,
    __last1: __wrap_iter<*mut pair<usize, i32>>,
    __first2: *mut pair<usize, i32>,
    __comp: *mut LessVoid,
) {
    if !eq_wrap_iter::<pair<usize, i32>>(__first1, __last1) {
        let mut d = __destruct_n::new_2(0);
        rt::scoped!(
            unique_ptr_2<pair<usize, i32>, *mut __destruct_n>,
            h = <unique_ptr_2<pair<usize, i32>, *mut __destruct_n>>::with_p(__first2, &raw mut d)
        );
        let mut last2 = __first2;
        __construct_at::<pair<usize, i32>>(
            last2,
            *IterOpsClassicAlgPolicy::__iter_move_2::<pair<usize, i32>>(__first1),
        );
        last2 = last2.add(1);
        while !eq_wrap_iter::<pair<usize, i32>>(*__wrap_iter::<*mut pair<usize, i32>>::inc(&raw mut __first1), __last1)
        {
            let mut j2 = last2;
            let mut i2 = j2;
            i2 = i2.sub(1);
            if (*__comp).call_pair::<pair<usize, i32>, usize, i32>(*__first1.deref(), *i2) {
                __construct_at::<pair<usize, i32>>(j2, *i2);
                j2 = j2.sub(1);
                while i2 != __first2
                    && (*__comp).call_pair::<pair<usize, i32>, usize, i32>(*__first1.deref(), *{
                        i2 = i2.sub(1);
                        i2
                    })
                {
                    pair::<usize, i32>::assign_move(j2, i2);
                    j2 = j2.sub(1);
                }
                pair::<usize, i32>::assign_move(
                    j2,
                    IterOpsClassicAlgPolicy::__iter_move_2::<pair<usize, i32>>(__first1),
                );
            } else {
                __construct_at::<pair<usize, i32>>(
                    j2,
                    *IterOpsClassicAlgPolicy::__iter_move_2::<pair<usize, i32>>(__first1),
                );
            }
            last2 = last2.add(1);
        }
        <unique_ptr_2<pair<usize, i32>, *mut __destruct_n>>::release(&raw mut h);
    }
}

pub unsafe fn __merge_move_construct(
    mut __first1: __wrap_iter<*mut pair<usize, i32>>,
    __last1: __wrap_iter<*mut pair<usize, i32>>,
    mut __first2: __wrap_iter<*mut pair<usize, i32>>,
    __last2: __wrap_iter<*mut pair<usize, i32>>,
    mut __result: *mut pair<usize, i32>,
    __comp: *mut LessVoid,
) {
    let mut d = __destruct_n::new_2(0);
    rt::scoped!(
        unique_ptr_2<pair<usize, i32>, *mut __destruct_n>,
        h = <unique_ptr_2<pair<usize, i32>, *mut __destruct_n>>::with_p(__result, &raw mut d)
    );
    loop {
        if eq_wrap_iter::<pair<usize, i32>>(__first1, __last1) {
            while !eq_wrap_iter::<pair<usize, i32>>(__first2, __last2) {
                __construct_at::<pair<usize, i32>>(
                    __result,
                    *IterOpsClassicAlgPolicy::__iter_move_2::<pair<usize, i32>>(__first2),
                );
                __wrap_iter::<*mut pair<usize, i32>>::inc(&raw mut __first2);
                __result = __result.add(1);
            }
            <unique_ptr_2<pair<usize, i32>, *mut __destruct_n>>::release(&raw mut h);
            return;
        }
        if eq_wrap_iter::<pair<usize, i32>>(__first2, __last2) {
            while !eq_wrap_iter::<pair<usize, i32>>(__first1, __last1) {
                __construct_at::<pair<usize, i32>>(
                    __result,
                    *IterOpsClassicAlgPolicy::__iter_move_2::<pair<usize, i32>>(__first1),
                );
                __wrap_iter::<*mut pair<usize, i32>>::inc(&raw mut __first1);
                __result = __result.add(1);
            }
            <unique_ptr_2<pair<usize, i32>, *mut __destruct_n>>::release(&raw mut h);
            return;
        }
        if (*__comp).call_pair::<pair<usize, i32>, usize, i32>(*__first2.deref(), *__first1.deref()) {
            __construct_at::<pair<usize, i32>>(
                __result,
                *IterOpsClassicAlgPolicy::__iter_move_2::<pair<usize, i32>>(__first2),
            );
            __wrap_iter::<*mut pair<usize, i32>>::inc(&raw mut __first2);
        } else {
            __construct_at::<pair<usize, i32>>(
                __result,
                *IterOpsClassicAlgPolicy::__iter_move_2::<pair<usize, i32>>(__first1),
            );
            __wrap_iter::<*mut pair<usize, i32>>::inc(&raw mut __first1);
        }
        __result = __result.add(1);
    }
}

pub unsafe fn __merge_move_assign(
    mut __first1: *mut pair<usize, i32>,
    __last1: *mut pair<usize, i32>,
    mut __first2: *mut pair<usize, i32>,
    __last2: *mut pair<usize, i32>,
    mut __result: __wrap_iter<*mut pair<usize, i32>>,
    __comp: *mut LessVoid,
) {
    while __first1 != __last1 {
        if __first2 == __last2 {
            while __first1 != __last1 {
                pair::<usize, i32>::assign_move(
                    __result.deref(),
                    IterOpsClassicAlgPolicy::__iter_move::<pair<usize, i32>>(__first1),
                );
                __first1 = __first1.add(1);
                __wrap_iter::<*mut pair<usize, i32>>::inc(&raw mut __result);
            }
            return;
        }
        if (*__comp).call_pair::<pair<usize, i32>, usize, i32>(*__first2, *__first1) {
            pair::<usize, i32>::assign_move(
                __result.deref(),
                IterOpsClassicAlgPolicy::__iter_move::<pair<usize, i32>>(__first2),
            );
            __first2 = __first2.add(1);
        } else {
            pair::<usize, i32>::assign_move(
                __result.deref(),
                IterOpsClassicAlgPolicy::__iter_move::<pair<usize, i32>>(__first1),
            );
            __first1 = __first1.add(1);
        }
        __wrap_iter::<*mut pair<usize, i32>>::inc(&raw mut __result);
    }
    while __first2 != __last2 {
        pair::<usize, i32>::assign_move(
            __result.deref(),
            IterOpsClassicAlgPolicy::__iter_move::<pair<usize, i32>>(__first2),
        );
        __first2 = __first2.add(1);
        __wrap_iter::<*mut pair<usize, i32>>::inc(&raw mut __result);
    }
}

pub unsafe fn __stable_sort_move(
    __first1: __wrap_iter<*mut pair<usize, i32>>,
    mut __last1: __wrap_iter<*mut pair<usize, i32>>,
    __comp: *mut LessVoid,
    __len: isize,
    mut __first2: *mut pair<usize, i32>,
) {
    match __len {
        0 => return,
        1 => {
            __construct_at::<pair<usize, i32>>(
                __first2,
                *IterOpsClassicAlgPolicy::__iter_move_2::<pair<usize, i32>>(__first1),
            );
            return;
        }
        2 => {
            let mut d = __destruct_n::new_2(0);
            rt::scoped!(
                unique_ptr_2<pair<usize, i32>, *mut __destruct_n>,
                h2 = <unique_ptr_2<pair<usize, i32>, *mut __destruct_n>>::with_p(__first2, &raw mut d)
            );
            let p = (*__wrap_iter::<*mut pair<usize, i32>>::dec(&raw mut __last1)).deref() as *const pair<usize, i32>;
            let p_2 = __first1.deref() as *const pair<usize, i32>;
            if (*__comp).call_pair::<pair<usize, i32>, usize, i32>(*p, *p_2) {
                __construct_at::<pair<usize, i32>>(
                    __first2,
                    *IterOpsClassicAlgPolicy::__iter_move_2::<pair<usize, i32>>(__last1),
                );
                __first2 = __first2.add(1);
                __construct_at::<pair<usize, i32>>(
                    __first2,
                    *IterOpsClassicAlgPolicy::__iter_move_2::<pair<usize, i32>>(__first1),
                );
            } else {
                __construct_at::<pair<usize, i32>>(
                    __first2,
                    *IterOpsClassicAlgPolicy::__iter_move_2::<pair<usize, i32>>(__first1),
                );
                __first2 = __first2.add(1);
                __construct_at::<pair<usize, i32>>(
                    __first2,
                    *IterOpsClassicAlgPolicy::__iter_move_2::<pair<usize, i32>>(__last1),
                );
            }
            <unique_ptr_2<pair<usize, i32>, *mut __destruct_n>>::release(&raw mut h2);
            return;
        }
        _ => {}
    }
    if __len <= 8 {
        __insertion_sort_move(__first1, __last1, __first2, __comp);
        return;
    }
    let l2 = __len / 2;
    let m = __first1.add(l2);
    __stable_sort(__first1, m, __comp, l2, __first2, l2);
    __stable_sort(m, __last1, __comp, __len - l2, __first2.offset(l2), __len - l2);
    __merge_move_construct(__first1, m, m, __last1, __first2, __comp);
}

pub unsafe fn __stable_sort(
    __first: __wrap_iter<*mut pair<usize, i32>>,
    mut __last: __wrap_iter<*mut pair<usize, i32>>,
    __comp: *mut LessVoid,
    __len: isize,
    __buff: *mut pair<usize, i32>,
    __buff_size: isize,
) {
    match __len {
        0 | 1 => return,
        2 => {
            let p = (*__wrap_iter::<*mut pair<usize, i32>>::dec(&raw mut __last)).deref() as *const pair<usize, i32>;
            let p_2 = __first.deref() as *const pair<usize, i32>;
            if (*__comp).call_pair::<pair<usize, i32>, usize, i32>(*p, *p_2) {
                IterOpsClassicAlgPolicy::iter_swap_pair::<usize, i32>(__first, __last);
            }
            return;
        }
        _ => {}
    }
    if __len <= 0 {
        __insertion_sort_usize(__first, __last, __comp);
        return;
    }
    let l2 = __len / 2;
    let m = __first.add(l2);
    if __len <= __buff_size {
        let mut d = __destruct_n::new_2(0);
        let _h2 = rt::scoped(<unique_ptr_2<pair<usize, i32>, *mut __destruct_n>>::with_p(__buff, &raw mut d));
        __stable_sort_move(__first, m, __comp, l2, __buff);
        __stable_sort_move(m, __last, __comp, __len - l2, __buff.offset(l2));
        __merge_move_assign(__buff, __buff.offset(l2), __buff.offset(l2), __buff.offset(__len), __first, __comp);
        //         std::__merge<_Compare>(move_iterator<value_type*>(__buff),
        //                                  move_iterator<value_type*>(__buff + __l2),
        //                                  move_iterator<_RandomAccessIterator>(__buff + __l2),
        //                                  move_iterator<_RandomAccessIterator>(__buff + __len),
        //                                  __first, __comp);
        return;
    }
    __stable_sort(__first, m, __comp, l2, __buff, __buff_size);
    __stable_sort(m, __last, __comp, __len - l2, __buff, __buff_size);
    __inplace_merge(__first, m, __last, __comp, l2, __len - l2, __buff, __buff_size);
}

pub unsafe fn stable_sort(__first: __wrap_iter<*mut pair<usize, i32>>, __last: __wrap_iter<*mut pair<usize, i32>>) {
    algorithm::stable_sort::<__wrap_iter<*mut pair<usize, i32>>, LessVoid, 0>(__first, __last, rt::zeroed!(LessVoid));
}

#[inline]
pub unsafe fn transform(
    mut __first: *const usize,
    __last: *const usize,
    mut __result: *mut usize,
    __op: impl Fn(usize) -> usize + Copy,
) -> *mut usize {
    while __first != __last {
        *__result = __op(*__first);
        __first = __first.add(1);
        __result = __result.add(1);
    }
    __result
}

// unique

#[inline]
pub unsafe fn __unique_i8(
    mut __first: __wrap_iter<*mut i8>,
    __last: __wrap_iter<*mut i8>,
    __pred: *mut __equal_to,
) -> pair<__wrap_iter<*mut i8>, __wrap_iter<*mut i8>> {
    let proj = rt::room!(__identity);
    __first = algorithm::__adjacent_find::<i8>(__first, __last, *__pred, proj);
    if !eq_wrap_iter::<i8>(__first, __last) {
        // ...  a  a  ?  ...
        //      f     i
        let mut i = __first;
        __wrap_iter::<*mut i8>::inc(&raw mut i);
        while !eq_wrap_iter::<i8>(*__wrap_iter::<*mut i8>::inc(&raw mut i), __last) {
            if !(*__pred).call_i8_i8(*__first.deref(), *i.deref()) {
                *(*__wrap_iter::<*mut i8>::inc(&raw mut __first)).deref() =
                    *IterOpsClassicAlgPolicy::__iter_move_2::<i8>(i);
            }
        }
        __wrap_iter::<*mut i8>::inc(&raw mut __first);
        return pair::with_u1(__first, i);
    }
    pair::with_u1(__first, __first)
}

#[inline]
pub unsafe fn __unique_string(
    mut __first: __wrap_iter<*mut string>,
    __last: __wrap_iter<*mut string>,
    __pred: *mut __equal_to,
) -> pair<__wrap_iter<*mut string>, __wrap_iter<*mut string>> {
    let proj = rt::room!(__identity);
    __first = __adjacent_find(__first, __last, *__pred, proj);
    if !eq_wrap_iter::<string>(__first, __last) {
        // ...  a  a  ?  ...
        //      f     i
        let mut i = __first;
        __wrap_iter::<*mut string>::inc(&raw mut i);
        while !eq_wrap_iter::<string>(*__wrap_iter::<*mut string>::inc(&raw mut i), __last) {
            if !(*__pred).call_string(__first.deref(), i.deref()) {
                let a = IterOpsClassicAlgPolicy::__iter_move_2::<string>(i);
                string::assign_move((*__wrap_iter::<*mut string>::inc(&raw mut __first)).deref(), a);
            }
        }
        __wrap_iter::<*mut string>::inc(&raw mut __first);
        return pair::with_u1(__first, i);
    }
    pair::with_u1(__first, __first)
}

#[inline]
pub unsafe fn __upper_bound(
    mut __first: __wrap_iter<*mut pair<usize, i32>>,
    __last: __wrap_iter<*mut pair<usize, i32>>,
    __value: *const pair<usize, i32>,
    __comp: *mut LessVoid,
    __proj: *mut __identity,
) -> __wrap_iter<*mut pair<usize, i32>> {
    let mut len = IterOpsClassicAlgPolicy::distance::<__wrap_iter<*mut pair<usize, i32>>>(__first, __last);
    while len != 0 {
        let half_len = __half_positive(len);
        let mut mid = IterOpsClassicAlgPolicy::next_mut::<__wrap_iter<*mut pair<usize, i32>>>(__first, half_len);
        if __invoke_void(*__comp, *__value, *__invoke_identity::<*mut pair<usize, i32>>(*__proj, mid.deref())) {
            len = half_len;
        } else {
            __first = *__wrap_iter::<*mut pair<usize, i32>>::inc(&raw mut mid);
            len = len.wrapping_sub(half_len.wrapping_add(1));
        }
    }
    __first
}
