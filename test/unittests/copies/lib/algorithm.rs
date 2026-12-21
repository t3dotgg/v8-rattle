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
// From third_party/libc++/src/include/__algorithm/adjacent_find.h, third_party/libc++/src/include/__algorithm/all_of.h, third_party/libc++/src/include/__algorithm/any_of.h, third_party/libc++/src/include/__algorithm/comp.h, third_party/libc++/src/include/__algorithm/copy.h, third_party/libc++/src/include/__algorithm/count.h, third_party/libc++/src/include/__algorithm/count_if.h, third_party/libc++/src/include/__algorithm/equal.h, third_party/libc++/src/include/__algorithm/fill.h, third_party/libc++/src/include/__algorithm/fill_n.h, third_party/libc++/src/include/__algorithm/find.h, third_party/libc++/src/include/__algorithm/find_if.h, third_party/libc++/src/include/__algorithm/generate.h, third_party/libc++/src/include/__algorithm/inplace_merge.h, third_party/libc++/src/include/__algorithm/is_sorted.h, third_party/libc++/src/include/__algorithm/is_sorted_until.h, third_party/libc++/src/include/__algorithm/iter_swap.h, third_party/libc++/src/include/__algorithm/iterator_operations.h, third_party/libc++/src/include/__algorithm/lexicographical_compare.h, third_party/libc++/src/include/__algorithm/lower_bound.h, third_party/libc++/src/include/__algorithm/move.h, third_party/libc++/src/include/__algorithm/move_backward.h, third_party/libc++/src/include/__algorithm/pop_heap.h, third_party/libc++/src/include/__algorithm/push_heap.h, third_party/libc++/src/include/__algorithm/ranges_equal.h, third_party/libc++/src/include/__algorithm/search.h, third_party/libc++/src/include/__algorithm/set_intersection.h, third_party/libc++/src/include/__algorithm/sift_down.h, third_party/libc++/src/include/__algorithm/sort.h, third_party/libc++/src/include/__algorithm/stable_sort.h, third_party/libc++/src/include/__algorithm/transform.h, third_party/libc++/src/include/__algorithm/unique.h

use crate::experimental::fuzztests::modules_fuzztest::SourceModuleSpec;
use crate::imports::{__libcpp_verbose_abort, __sort_i8, assign_move_value};
use crate::include::cppgc::internal::pointer_policies::NoWriteBarrierPolicy;
use crate::include::cppgc::member::{BasicMember, eq_member};
use crate::include::v8_unwinder::MemoryRange;
use crate::lib::{algorithm, deque, tree};
use crate::lib::absl::time::time::{Time, lt};
use crate::lib::algorithm::{
    FindGenericClosureGCed, InOutResultU8DictionaryEntry, IterOpsClassicAlgPolicy, LessVoid,
    SetIntersectionResultUsize, __buffered_inplace_merge, __copy_impl, __equal, __equal_impl, __equal_to, __find_if_2,
    __find_if_wrap_iter_ptr, __half_positive, __in_out_result, __invert, __less, __move_3, __move_backward_impl,
    __move_impl, __rotate, __sort3_3, __sort4_2, __sort5_2, __unwrap_iter, __unwrap_iter_2, __unwrap_iter_impl,
    __unwrap_range, __unwrap_range_2, __upper_bound_wrap_iter, equal_with_last2_and_pred, for_each,
    lower_bound_with_comp, mismatch,
};
use crate::lib::bit_reference::__bit_iterator;
use crate::lib::deque::__deque_iterator;
use crate::lib::functional::{RangesEqualTo, __identity, identity};
use crate::lib::iterator::{
    __wrap_iter, back_insert_iterator, bidirectional_iterator_tag, eq_wrap_iter, forward_iterator_tag, sub_wrap_iter,
};
use crate::lib::json::value::Value;
use crate::lib::map::{
    MapConstIteratorI32MachineRepresentation, MapConstIteratorInterpreterStateKey, ne_tree_const_iterator,
};
use crate::lib::memory::{__assume_valid_range_ptr_ref, __construct_at_with_arg, __destruct_n, allocator, unique_ptr_2};
use crate::lib::ranges::{BEGIN, END, SIZE};
use crate::lib::span::span;
use crate::lib::string::string;
use crate::lib::tree::{__tree_const_iterator, __tree_node, eq_tree_const_iterator};
use crate::lib::type_traits::{__invoke, __invoke_equal_to, __invoke_identity, __invoke_void};
use crate::lib::utility::{make_pair, pair, swap_mut};
use crate::lib::vector::vector;
use crate::opaque::UntracedMemberTag;
use crate::src::codegen::machine_type::MachineRepresentation;
use crate::src::compiler::backend::instruction::InstructionOperand;
use crate::src::compiler::turboshaft::graph::OperationIterator;
use crate::src::compiler::turboshaft::operations::Operation;
use crate::src::copies::lib::vector::VectorBool;
use crate::src::objects::intl_objects::NumberFormatSpan;
use crate::src::objects::tagged::TaggedObject;
use crate::src::wasm::wasm_code_manager::WasmCode;
use crate::src::wasm::wasm_debug::EntryValue;
use crate::test_::unittests::base::logging_unittest::TestClass1;
use crate::test_::unittests::compiler::gap_resolver_unittest::InterpreterStateKey;
use crate::test_::unittests::copies::base::small_vector_unittest::NonTrivial;
use crate::test_::unittests::copies::lib::type_traits::{__invoke_fn_ref, __invoke_machine_representation};
use crate::test_::unittests::copies::lib::utility::{swap_fuzz_test_fuzzer_impl_input, swap_state_transition};
use crate::test_::unittests::heap::cppgc::member_unittest::GCed;
use crate::test_::unittests::objects::intl_unittest::eq;
use crate::test_::unittests::profiler::heap_snapshot_scopes_unittest::SnapshotScopeId;
use crate::test_::unittests::wasm::liftoff_inspection_unittest::DebugSideTableEntry;
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::{Module, RecursionGroup, SubType};
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_grammar_impl::ASTNode;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::regexp_dfa::StateTransition;
use crate::third_party::fuzztest::src::fuzztest::internal::runtime::{
    FuzzTestFuzzerImplInput, HandleCrashClosure, OldSignalHandler,
};
use crate::third_party::fuzztest::src::fuzztest::internal::seed_seq::MakeSeedMaterialClosure;
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::DictionaryEntry;
use crate::third_party::re2::src::re2::regexp::Regexp;
use rt::{Place as _, Ptr, Text as _};

#[inline]
pub unsafe fn __adjacent_find(
    mut __first: __wrap_iter<Ptr<string>>,
    __last: __wrap_iter<Ptr<string>>,
    __pred: __equal_to,
    __proj: __identity,
) -> __wrap_iter<Ptr<string>> {
    if eq_wrap_iter(__first, __last) {
        return __first;
    }
    let i = __first;
    while !eq_wrap_iter(*i.inc(), __last) {
        if __invoke_equal_to::<_, _, string, string>(
            __pred,
            __invoke_identity(__proj, __first.deref()),
            __invoke_identity(__proj, i.deref()),
        ) {
            return __first;
        }
        __first = i;
    }
    i
}

#[inline]
pub unsafe fn adjacent_find_with_pred(
    __first: __wrap_iter<Ptr<usize>>,
    __last: __wrap_iter<Ptr<usize>>,
    __pred: __equal_to,
) -> __wrap_iter<Ptr<usize>> {
    let proj = rt::room!(__identity);
    algorithm::__adjacent_find(__first, __last, __pred, proj)
}

#[inline]
pub unsafe fn adjacent_find(
    __first: __wrap_iter<Ptr<usize>>,
    __last: __wrap_iter<Ptr<usize>>,
) -> __wrap_iter<Ptr<usize>> {
    adjacent_find_with_pred(__first, __last, rt::zeroed!(__equal_to))
}

#[inline]
pub unsafe fn __all_of_regexp(
    __first: Ptr<Ptr<Regexp>>,
    __last: Ptr<Ptr<Regexp>>,
    __pred: Ptr<Option<unsafe fn(*mut Regexp) -> bool>>,
    __proj: Ptr<__identity>,
) -> bool {
    let __negated_pred = move |__arg: Ptr<Regexp>| !__invoke_fn_ref(*__pred, __arg);
    !__any_of_regexp(__first, __last, __negated_pred, __proj)
}

#[inline]
pub unsafe fn __all_of_wasm_code(
    __first: __wrap_iter<Ptr<Ptr<WasmCode>>>,
    __last: __wrap_iter<Ptr<Ptr<WasmCode>>>,
    __pred: impl Fn(Ptr<WasmCode>) -> bool + Copy,
    __proj: __identity,
) -> bool {
    let __negated_pred = move |__arg: Ptr<WasmCode>| !__invoke(__pred, __arg);
    !__any_of_wasm_code(__first, __last, __negated_pred, __proj)
}

#[inline]
pub unsafe fn all_of_regexp(
    __first: Ptr<Ptr<Regexp>>,
    __last: Ptr<Ptr<Regexp>>,
    mut __pred: Option<unsafe fn(*mut Regexp) -> bool>,
) -> bool {
    let mut proj = rt::room!(__identity);
    __all_of_regexp(__first, __last, __pred.p(), proj.p())
}

#[inline]
pub unsafe fn all_of_wasm_code(
    __first: __wrap_iter<Ptr<Ptr<WasmCode>>>,
    __last: __wrap_iter<Ptr<Ptr<WasmCode>>>,
    __pred: impl Fn(Ptr<WasmCode>) -> bool + Copy,
) -> bool {
    let proj = rt::room!(__identity);
    __all_of_wasm_code(__first, __last, __pred, proj)
}

#[inline]
pub unsafe fn __any_of_regexp(
    __first: Ptr<Ptr<Regexp>>,
    __last: Ptr<Ptr<Regexp>>,
    __pred: impl Fn(Ptr<Regexp>) -> bool + Copy,
    __proj: Ptr<__identity>,
) -> bool {
    __find_if_regexp(__first, __last, __pred, __proj) != __last
}

#[inline]
pub unsafe fn __any_of_wasm_code(
    __first: __wrap_iter<Ptr<Ptr<WasmCode>>>,
    __last: __wrap_iter<Ptr<Ptr<WasmCode>>>,
    __pred: impl Fn(Ptr<WasmCode>) -> bool + Copy,
    __proj: __identity,
) -> bool {
    !eq_wrap_iter(__find_if_wrap_iter_ptr(__first, __last, __pred, __proj), __last)
}

impl __equal_to {
    #[inline]
    pub unsafe fn call_u8_u8(self, __x: u8, __y: u8) -> bool { __x == __y }

    #[inline]
    pub unsafe fn call_test_class1(self, __x: TestClass1, __y: TestClass1) -> bool { __x.eq(__y) }

    #[inline]
    pub unsafe fn call_number_format_span(self, __x: Ptr<NumberFormatSpan>, __y: Ptr<NumberFormatSpan>) -> bool {
        eq(__x, __y)
    }

    #[inline]
    pub unsafe fn call_object(self, __x: TaggedObject, __y: TaggedObject) -> bool { __x.eq(__y.base) }

    #[inline]
    pub unsafe fn call_debug_side_table_entry(
        self,
        __x: Ptr<DebugSideTableEntry>,
        __y: Ptr<DebugSideTableEntry>,
    ) -> bool {
        (*__x).eq(__y)
    }

    #[inline]
    pub unsafe fn call_entry_value(self, __x: Ptr<EntryValue>, __y: Ptr<EntryValue>) -> bool { (*__x).eq(__y) }
}

impl LessVoid {
    #[inline]
    pub unsafe fn call_time(self, __lhs: Time, __rhs: Time) -> bool { lt(__lhs, __rhs) }

    #[inline]
    pub unsafe fn call_snapshot_scope_id(self, __lhs: SnapshotScopeId, __rhs: SnapshotScopeId) -> bool {
        __lhs.lt(__rhs)
    }

    #[inline]
    pub unsafe fn call_object(self, __lhs: TaggedObject, __rhs: TaggedObject) -> bool { __lhs.lt(__rhs.base) }
}

impl __copy_impl {
    #[inline]
    pub unsafe fn call_bool(
        self,
        mut __first: Ptr<bool>,
        __last: Ptr<bool>,
        __result: __bit_iterator<VectorBool, false>,
    ) -> __in_out_result<Ptr<bool>, __bit_iterator<VectorBool, false>> {
        while __first != __last {
            Ptr::to(&mut __result.deref()).assign(*__first);
            __first = __first.add(1);
            __result.inc();
        }
        __in_out_result::<Ptr<bool>, __bit_iterator<VectorBool, false>> { __in: __first, __out: __result }
    }

    #[inline]
    pub unsafe fn call_copyable_any(
        self,
        mut __first: Ptr<CopyableAny>,
        __last: Ptr<CopyableAny>,
        mut __result: Ptr<CopyableAny>,
    ) -> __in_out_result<Ptr<CopyableAny>, Ptr<CopyableAny>> {
        while __first != __last {
            __result.assign(__first);
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result::<Ptr<CopyableAny>, Ptr<CopyableAny>> { __in: __first, __out: __result }
    }

    #[inline]
    pub unsafe fn call_string_ptr(
        self,
        mut __first: Ptr<DictionaryEntry<string>>,
        __last: Ptr<DictionaryEntry<string>>,
        mut __result: Ptr<DictionaryEntry<string>>,
    ) -> __in_out_result<Ptr<DictionaryEntry<string>>, Ptr<DictionaryEntry<string>>> {
        while __first != __last {
            __result.assign(__first);
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result::<Ptr<DictionaryEntry<string>>, Ptr<DictionaryEntry<string>>> { __in: __first, __out: __result }
    }

    #[inline]
    pub unsafe fn call_u8_dictionary_entry(
        self,
        mut __first: Ptr<DictionaryEntry<vector<u8, allocator<u8>>>>,
        __last: Ptr<DictionaryEntry<vector<u8, allocator<u8>>>>,
        mut __result: Ptr<DictionaryEntry<vector<u8, allocator<u8>>>>,
    ) -> InOutResultU8DictionaryEntry {
        while __first != __last {
            __result.assign_u8(__first);
            __first = __first.add(1);
            __result = __result.add(1);
        }
        InOutResultU8DictionaryEntry { __in: __first, __out: __result }
    }

    #[inline]
    pub unsafe fn call_ast_node(
        self,
        mut __first: Ptr<ASTNode>,
        __last: Ptr<ASTNode>,
        mut __result: Ptr<ASTNode>,
    ) -> __in_out_result<Ptr<ASTNode>, Ptr<ASTNode>> {
        while __first != __last {
            __result.assign(__first);
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result::<Ptr<ASTNode>, Ptr<ASTNode>> { __in: __first, __out: __result }
    }
}

/// generic implementation
#[inline]
pub unsafe fn __count_instruction_operand(
    mut __first: Ptr<InstructionOperand>,
    __last: Ptr<InstructionOperand>,
    __value: Ptr<InstructionOperand>,
    __proj: __identity,
) -> isize {
    let mut r: isize = 0;
    while __first != __last {
        if (*__invoke_identity(__proj, __first)).eq(__value) {
            r = r.wrapping_add(1);
        }
        __first = __first.add(1);
    }
    r
}

#[inline]
pub unsafe fn __count_i32_deque_iterator(
    __first: __deque_iterator<i32>,
    __last: __deque_iterator<i32>,
    __value: Ptr<i32>,
    __proj: __identity,
) -> isize {
    let mut r: isize = 0;
    while !deque::eq(__first, __last) {
        if *__invoke_identity(__proj, __first.deref()) == *__value {
            r = r.wrapping_add(1);
        }
        __first.inc::<128>();
    }
    r
}

#[inline]
pub unsafe fn __count_i32_ptr(
    __first: __wrap_iter<Ptr<i32>>,
    __last: __wrap_iter<Ptr<i32>>,
    __value: Ptr<i32>,
    __proj: __identity,
) -> isize {
    let mut r: isize = 0;
    while !eq_wrap_iter(__first, __last) {
        if *__invoke_identity(__proj, __first.deref()) == *__value {
            r = r.wrapping_add(1);
        }
        __first.inc();
    }
    r
}

#[inline]
pub unsafe fn __count_if(
    __first: OperationIterator,
    __last: OperationIterator,
    __pred: impl Fn(Ptr<Operation>) -> bool + Copy,
    __proj: __identity,
) -> isize {
    let mut counter: isize = 0;
    while __first.ne(__last) {
        if __invoke(__pred, __invoke_identity(__proj, __first.deref())) {
            counter = counter.wrapping_add(1);
        }
        __first.inc();
    }
    counter
}

#[inline]
pub unsafe fn __equal_iter_impl(
    __first1: MapConstIteratorInterpreterStateKey,
    __last1: MapConstIteratorInterpreterStateKey,
    __first2: MapConstIteratorInterpreterStateKey,
    __pred: __equal_to,
    __proj1: __identity,
    __proj2: __identity,
) -> bool {
    while ne_tree_const_iterator(__first1, __last1) {
        if !__invoke_equal_to::<_, _, pair<InterpreterStateKey, InterpreterStateKey>, _>(
            __pred,
            __invoke_identity(__proj1, __first1.deref()),
            __invoke_identity(__proj2, __first2.deref()),
        ) {
            return false;
        }
        __first1.inc();
        __first2.inc();
    }
    true
}

#[inline]
pub unsafe fn equal_with_pred(
    __first1: Ptr<u8>,
    __last1: Ptr<u8>,
    __first2: __wrap_iter<Ptr<u8>>,
    __pred: __equal_to,
) -> bool {
    let proj = rt::room!(__identity);
    algorithm::__equal_iter_impl(
        __unwrap_iter(__first1),
        __unwrap_iter(__last1),
        __unwrap_iter_2::<_, __unwrap_iter_impl<__wrap_iter<Ptr<u8>>>, _>(__first2),
        __pred,
        proj,
        proj,
    )
}

#[inline]
pub unsafe fn equal(__first1: Ptr<u8>, __last1: Ptr<u8>, __first2: __wrap_iter<Ptr<u8>>) -> bool {
    equal_with_pred(__first1, __last1, __first2, rt::zeroed!(__equal_to))
}

#[inline]
pub unsafe fn equal_entry_value(
    __first1: Ptr<EntryValue>,
    __last1: Ptr<EntryValue>,
    __first2: Ptr<EntryValue>,
    __last2: Ptr<EntryValue>,
) -> bool {
    equal_with_last2_and_pred::<__equal_to, _>(__first1, __last1, __first2, __last2, rt::zeroed!(__equal_to))
}

#[inline]
pub unsafe fn __fill(__first: Ptr<u32>, __last: Ptr<u32>, __value: Ptr<i32>) -> Ptr<u32> {
    __fill_n_u32(__first, rt::ptr_diff(__last, __first), __value)
}

#[inline]
pub unsafe fn fill(__first: Ptr<u32>, __last: Ptr<u32>, __value: Ptr<i32>) { __fill(__first, __last, __value); }

// fill_n isn't specialized for std::memset, because the compiler already optimizes the loop to a call to std::memset.

#[inline]
pub unsafe fn __fill_n_u32(mut __first: Ptr<u32>, mut __n: isize, __value: Ptr<i32>) -> Ptr<u32> {
    while __n > 0 {
        *__first.m() = *__value as u32;
        __first = __first.add(1);
        __n -= 1;
    }
    __first
}

#[inline]
pub unsafe fn __fill_n_i32(mut __first: Ptr<NonTrivial>, mut __n: usize, __value: Ptr<NonTrivial>) -> Ptr<NonTrivial> {
    while __n > 0 {
        __first.assign(__value);
        __first = __first.add(1);
        __n -= 1;
    }
    __first
}

#[inline]
pub unsafe fn fill_n(__first: Ptr<NonTrivial>, __n: usize, __value: Ptr<NonTrivial>) -> Ptr<NonTrivial> {
    __fill_n_i32(__first, __n, __value)
}

impl FindGenericClosureGCed {
    #[inline]
    pub unsafe fn call(&self, __val: Ptr<BasicMember<GCed, UntracedMemberTag, NoWriteBarrierPolicy>>) -> bool {
        eq_member(__val, *self.__value)
    }
}

#[inline]
pub unsafe fn __find_if_regexp(
    mut __first: Ptr<Ptr<Regexp>>,
    mut __last: Ptr<Ptr<Regexp>>,
    __pred: impl Fn(Ptr<Regexp>) -> bool + Copy,
    __proj: Ptr<__identity>,
) -> Ptr<Ptr<Regexp>> {
    __assume_valid_range_ptr_ref::<_, *mut Regexp>(__first.p(), __last.p());
    while __first != __last {
        if __invoke(__pred, *__invoke_identity(*__proj, __first)) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_machine_representation(
    __first: MapConstIteratorI32MachineRepresentation,
    __last: MapConstIteratorI32MachineRepresentation,
    __pred: impl Fn(pair<MachineRepresentation, i32>) -> bool + Copy,
    __proj: __identity,
) -> MapConstIteratorI32MachineRepresentation {
    while ne_tree_const_iterator(__first, __last) {
        if __invoke_machine_representation(__pred, *__invoke_identity(__proj, __first.deref())) {
            break;
        }
        __first.inc();
    }
    __first
}

#[inline]
pub unsafe fn find_if(
    __first: Ptr<OldSignalHandler>,
    __last: Ptr<OldSignalHandler>,
    mut __pred: HandleCrashClosure,
) -> Ptr<OldSignalHandler> {
    __find_if_2(__first, __last, __pred.p(), rt::zeroed!(__identity))
}

#[inline]
pub unsafe fn generate(
    __first: __wrap_iter<Ptr<u32>>,
    __last: __wrap_iter<Ptr<u32>>,
    mut __gen: MakeSeedMaterialClosure,
) {
    for_each(__first, __last, GenerateClosure { __gen: __gen.p() });
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenerateClosure {
    pub __gen: Ptr<MakeSeedMaterialClosure>,
}

impl GenerateClosure {
    #[inline]
    pub unsafe fn call(&self, __element: Ptr<u32>) { *__element.m() = self.__gen.call(); }
}

impl __invert<Ptr<LessVoid>> {
    #[inline]
    pub unsafe fn call(&self, __x: pair<usize, i32>, __y: pair<usize, i32>) -> bool { self.__p.call(__y, __x) }
}

pub unsafe fn __half_inplace_merge(
    mut __first1: Ptr<pair<usize, i32>>,
    __last1: Ptr<pair<usize, i32>>,
    __first2: __wrap_iter<Ptr<pair<usize, i32>>>,
    __last2: __wrap_iter<Ptr<pair<usize, i32>>>,
    __result: __wrap_iter<Ptr<pair<usize, i32>>>,
    __comp: Ptr<LessVoid>,
) {
    while __first1 != __last1 {
        if eq_wrap_iter(__first2, __last2) {
            __move_3::<
                Ptr<pair<usize, i32>>,
                __wrap_iter<Ptr<pair<usize, i32>>>,
                Ptr<pair<usize, i32>>,
                Ptr<pair<usize, i32>>,
                __unwrap_iter_impl<__wrap_iter<Ptr<pair<usize, i32>>>>,
                __unwrap_iter_impl<Ptr<pair<usize, i32>>>,
            >(__first1, __last1, __result);
            return;
        }
        if __comp.call(*__first2.deref(), *__first1) {
            __result.deref().assign_move(IterOpsClassicAlgPolicy::__iter_move_2(__first2));
            __first2.inc();
        } else {
            __result.deref().assign_move(IterOpsClassicAlgPolicy::__iter_move(__first1));
            __first1 = __first1.add(1);
        }
        __result.inc();
    }
    // __first2 through __last2 are already in the right spot.
}

pub unsafe fn __inplace_merge(
    mut __first: __wrap_iter<Ptr<pair<usize, i32>>>,
    mut __middle: __wrap_iter<Ptr<pair<usize, i32>>>,
    mut __last: __wrap_iter<Ptr<pair<usize, i32>>>,
    __comp: Ptr<LessVoid>,
    mut __len1: isize,
    mut __len2: isize,
    __buff: Ptr<pair<usize, i32>>,
    __buff_size: isize,
) {
    loop {
        // if __middle == __last, we're done
        if __len2 == 0 {
            return;
        }
        if __len1 <= __buff_size || __len2 <= __buff_size {
            __buffered_inplace_merge(__first, __middle, __last, __comp, __len1, __len2, __buff);
            return;
        }
        // shrink [__first, __middle) as much as possible (with no moves), returning if it shrinks to 0
        loop {
            if __len1 == 0 {
                return;
            }
            if __comp.call(*__middle.deref(), *__first.deref()) {
                break;
            }
            __first.inc();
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
        let mut m1: __wrap_iter<Ptr<pair<usize, i32>>>; // "median" of [__first, __middle)
        let mut m2: __wrap_iter<Ptr<pair<usize, i32>>>; // "median" of [__middle, __last)
        let len11: isize; // distance(__first, __m1)
        let len21: isize; // distance(__middle, __m2)
        if __len1 < __len2 {
            // __len >= 1, __len2 >= 2
            len21 = __len2 / 2;
            m2 = __middle;
            IterOpsClassicAlgPolicy::advance(m2.p(), len21);
            m1 = __upper_bound_wrap_iter(__first, __middle, m2.deref(), __comp, Ptr::to(&mut rt::zeroed!(__identity)));
            len11 = IterOpsClassicAlgPolicy::distance(__first, m1);
        } else {
            if __len1 == 1 {
                // __len1 >= __len2 && __len2 > 0, therefore __len2 == 1
                // It is known *__first > *__middle
                IterOpsClassicAlgPolicy::iter_swap(__first, __middle);
                return;
            }
            // __len1 >= 2, __len2 >= 1
            len11 = __len1 / 2;
            m1 = __first;
            IterOpsClassicAlgPolicy::advance(m1.p(), len11);
            m2 = lower_bound_with_comp(__middle, __last, m1.deref(), *__comp);
            len21 = IterOpsClassicAlgPolicy::distance(__middle, m2);
        }
        let len12 = __len1.wrapping_sub(len11); // distance(__m1, __middle)
        let len22 = __len2.wrapping_sub(len21); // distance(__m2, __last)
        // [__first, __m1) [__m1, __middle) [__middle, __m2) [__m2, __last)
        // swap middle two partitions
        __middle = __rotate(m1, __middle, m2).first;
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
    __first: __wrap_iter<Ptr<MemoryRange>>,
    __last: __wrap_iter<Ptr<MemoryRange>>,
    __comp: impl Fn(MemoryRange, MemoryRange) -> bool + Copy,
) -> bool {
    eq_wrap_iter(__is_sorted_until(__first, __last, __comp), __last)
}

#[inline]
pub unsafe fn __is_sorted_until(
    mut __first: __wrap_iter<Ptr<MemoryRange>>,
    __last: __wrap_iter<Ptr<MemoryRange>>,
    __comp: impl Fn(MemoryRange, MemoryRange) -> bool + Copy,
) -> __wrap_iter<Ptr<MemoryRange>> {
    if !eq_wrap_iter(__first, __last) {
        let i = __first;
        while !eq_wrap_iter(*i.inc(), __last) {
            if __comp(*i.deref(), *__first.deref()) {
                return i;
            }
            __first = i;
        }
    }
    __last
}

#[inline]
pub unsafe fn iter_swap_state_transition(__a: Ptr<StateTransition>, __b: Ptr<StateTransition>) {
    swap_state_transition(__a, __b);
}

#[inline]
pub unsafe fn iter_swap_fuzz_test_fuzzer_impl_input(
    __a: __wrap_iter<Ptr<FuzzTestFuzzerImplInput>>,
    __b: __wrap_iter<Ptr<FuzzTestFuzzerImplInput>>,
) {
    swap_fuzz_test_fuzzer_impl_input(__a.deref(), __b.deref());
}

impl IterOpsClassicAlgPolicy {
    /// advance with sentinel, a la std::ranges::advance -- BidirectionalIterator specialization
    #[inline]
    pub unsafe fn __advance_to_usize(
        __iter: Ptr<__tree_const_iterator<usize, Ptr<__tree_node<usize, usize>>>>,
        mut __count: isize,
        __sentinel: Ptr<__tree_const_iterator<usize, Ptr<__tree_node<usize, usize>>>>,
        p4: bidirectional_iterator_tag,
    ) -> isize {
        let mut dist: isize = 0;
        if __count >= 0 {
            while dist < __count && tree::ne_tree_const_iterator(*__iter, *__sentinel) {
                __iter.inc();
                dist += 1;
            }
        } else {
            __count = __count.wrapping_neg();
            while dist < __count && tree::ne_tree_const_iterator(*__iter, *__sentinel) {
                __iter.dec();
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
    __first1: Ptr<i8>,
    __last1: Ptr<i8>,
    __first2: Ptr<i8>,
    __last2: Ptr<i8>,
    p5: LessVoid,
    p6: __identity,
    p7: __identity,
) -> bool {
    // _LIBCPP_HAS_WIDE_CHARACTERS
    let res = mismatch(__first1, __last1, __first2, __last2);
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
    __first1: __wrap_iter<Ptr<i8>>,
    __last1: __wrap_iter<Ptr<i8>>,
    __first2: __wrap_iter<Ptr<i8>>,
    __last2: __wrap_iter<Ptr<i8>>,
    __comp: LessVoid,
) -> bool {
    let proj = rt::room!(__identity);
    __lexicographical_compare(
        __unwrap_iter_2::<_, __unwrap_iter_impl<__wrap_iter<Ptr<i8>>>, _>(__first1),
        __unwrap_iter_2::<_, __unwrap_iter_impl<__wrap_iter<Ptr<i8>>>, _>(__last1),
        __unwrap_iter_2::<_, __unwrap_iter_impl<__wrap_iter<Ptr<i8>>>, _>(__first2),
        __unwrap_iter_2::<_, __unwrap_iter_impl<__wrap_iter<Ptr<i8>>>, _>(__last2),
        __comp,
        proj,
        proj,
    )
}

#[inline]
pub unsafe fn __lower_bound_bisecting(
    mut __first: __tree_const_iterator<usize, Ptr<__tree_node<usize, usize>>>,
    __value: Ptr<usize>,
    mut __len: isize,
    __comp: Ptr<LessVoid>,
    __proj: Ptr<__identity>,
) -> __tree_const_iterator<usize, Ptr<__tree_node<usize, usize>>> {
    while __len != 0 {
        let l2 = __half_positive(__len);
        let mut m = __first;
        IterOpsClassicAlgPolicy::advance(m.p(), l2);
        if __invoke_void(*__comp, *__invoke_identity(*__proj, m.deref()), *__value) {
            __first = *m.inc();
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
    mut __first: __tree_const_iterator<usize, Ptr<__tree_node<usize, usize>>>,
    __last: __tree_const_iterator<usize, Ptr<__tree_node<usize, usize>>>,
    __value: Ptr<usize>,
    __comp: Ptr<LessVoid>,
) -> __tree_const_iterator<usize, Ptr<__tree_node<usize, usize>>> {
    // step = 0, ensuring we can always short-circuit when distance is 1 later on
    if eq_tree_const_iterator(__first, __last) || !__invoke_void(*__comp, *__first.deref(), *__value) {
        return __first;
    }
    let mut step: isize = 1;
    while tree::ne_tree_const_iterator(__first, __last) {
        let mut it = __first;
        let dist = step.wrapping_sub(IterOpsClassicAlgPolicy::__advance_to_isize::<_, _, bidirectional_iterator_tag>(
            it.p(),
            step,
            __last.p(),
        ));
        // once we reach the last range where needle can be we must start
        // looking inwards, bisecting that range
        if eq_tree_const_iterator(it, __last) || !__invoke_void(*__comp, *it.deref(), *__value) {
            // we've already checked the previous value and it was less, we can save
            // one comparison by skipping bisection
            if dist == 1 {
                return it;
            }
            let mut proj = rt::room!(__identity);
            return __lower_bound_bisecting(__first, __value, dist, __comp, proj.p());
        }
        // range not found, move forward!
        __first = it;
        step <<= 1;
    }
    __first
}

impl __move_impl {
    #[inline]
    pub unsafe fn call_value(
        self,
        mut __first: Ptr<Value>,
        __last: Ptr<Value>,
        mut __result: Ptr<Value>,
    ) -> __in_out_result<Ptr<Value>, Ptr<Value>> {
        while __first != __last {
            assign_move_value(__result.raw(), IterOpsClassicAlgPolicy::__iter_move(__first).raw());
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result::<Ptr<Value>, Ptr<Value>> { __in: __first, __out: __result }
    }

    #[inline]
    pub unsafe fn call_ast_node(
        self,
        mut __first: Ptr<ASTNode>,
        __last: Ptr<ASTNode>,
        mut __result: Ptr<ASTNode>,
    ) -> __in_out_result<Ptr<ASTNode>, Ptr<ASTNode>> {
        while __first != __last {
            __result.assign_move(IterOpsClassicAlgPolicy::__iter_move(__first));
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result::<Ptr<ASTNode>, Ptr<ASTNode>> { __in: __first, __out: __result }
    }

    #[inline]
    pub unsafe fn call_source_module_spec(
        self,
        mut __first: Ptr<SourceModuleSpec>,
        __last: Ptr<SourceModuleSpec>,
        mut __result: Ptr<SourceModuleSpec>,
    ) -> __in_out_result<Ptr<SourceModuleSpec>, Ptr<SourceModuleSpec>> {
        while __first != __last {
            __result.assign_move(IterOpsClassicAlgPolicy::__iter_move(__first));
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result::<Ptr<SourceModuleSpec>, Ptr<SourceModuleSpec>> { __in: __first, __out: __result }
    }

    #[inline]
    pub unsafe fn call_i32(
        self,
        mut __first: Ptr<NonTrivial>,
        __last: Ptr<NonTrivial>,
        mut __result: Ptr<NonTrivial>,
    ) -> __in_out_result<Ptr<NonTrivial>, Ptr<NonTrivial>> {
        while __first != __last {
            __result.assign_move(IterOpsClassicAlgPolicy::__iter_move(__first));
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result::<Ptr<NonTrivial>, Ptr<NonTrivial>> { __in: __first, __out: __result }
    }

    #[inline]
    pub unsafe fn call_module(
        self,
        mut __first: Ptr<Module>,
        __last: Ptr<Module>,
        mut __result: Ptr<Module>,
    ) -> __in_out_result<Ptr<Module>, Ptr<Module>> {
        while __first != __last {
            __result.assign_move(IterOpsClassicAlgPolicy::__iter_move(__first));
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result::<Ptr<Module>, Ptr<Module>> { __in: __first, __out: __result }
    }

    #[inline]
    pub unsafe fn call_recursion_group(
        self,
        mut __first: Ptr<RecursionGroup>,
        __last: Ptr<RecursionGroup>,
        mut __result: Ptr<RecursionGroup>,
    ) -> __in_out_result<Ptr<RecursionGroup>, Ptr<RecursionGroup>> {
        while __first != __last {
            __result.assign_move(IterOpsClassicAlgPolicy::__iter_move(__first));
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result::<Ptr<RecursionGroup>, Ptr<RecursionGroup>> { __in: __first, __out: __result }
    }

    #[inline]
    pub unsafe fn call_sub_type(
        self,
        mut __first: Ptr<SubType>,
        __last: Ptr<SubType>,
        mut __result: Ptr<SubType>,
    ) -> __in_out_result<Ptr<SubType>, Ptr<SubType>> {
        while __first != __last {
            __result.assign_move(IterOpsClassicAlgPolicy::__iter_move(__first));
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result::<Ptr<SubType>, Ptr<SubType>> { __in: __first, __out: __result }
    }
}

impl __move_backward_impl {
    #[inline]
    pub unsafe fn call_value(
        self,
        __first: Ptr<Value>,
        __last: Ptr<Value>,
        mut __result: Ptr<Value>,
    ) -> __in_out_result<Ptr<Value>, Ptr<Value>> {
        let mut last_iter = IterOpsClassicAlgPolicy::next(__first, __last);
        let original_last_iter = last_iter;
        while __first != last_iter {
            last_iter = last_iter.sub(1);
            let a = IterOpsClassicAlgPolicy::__iter_move(last_iter);
            __result = __result.sub(1);
            assign_move_value(__result.raw(), a.raw());
        }
        __in_out_result::<Ptr<Value>, Ptr<Value>> { __in: original_last_iter, __out: __result }
    }

    #[inline]
    pub unsafe fn call_copyable_any(
        self,
        __first: Ptr<CopyableAny>,
        __last: Ptr<CopyableAny>,
        mut __result: Ptr<CopyableAny>,
    ) -> __in_out_result<Ptr<CopyableAny>, Ptr<CopyableAny>> {
        let mut last_iter = IterOpsClassicAlgPolicy::next(__first, __last);
        let original_last_iter = last_iter;
        while __first != last_iter {
            last_iter = last_iter.sub(1);
            let a = IterOpsClassicAlgPolicy::__iter_move(last_iter);
            __result = __result.sub(1);
            __result.assign_move(a);
        }
        __in_out_result::<Ptr<CopyableAny>, Ptr<CopyableAny>> { __in: original_last_iter, __out: __result }
    }

    #[inline]
    pub unsafe fn call_source_module_spec(
        self,
        __first: Ptr<SourceModuleSpec>,
        __last: Ptr<SourceModuleSpec>,
        mut __result: Ptr<SourceModuleSpec>,
    ) -> __in_out_result<Ptr<SourceModuleSpec>, Ptr<SourceModuleSpec>> {
        let mut last_iter = IterOpsClassicAlgPolicy::next(__first, __last);
        let original_last_iter = last_iter;
        while __first != last_iter {
            last_iter = last_iter.sub(1);
            let a = IterOpsClassicAlgPolicy::__iter_move(last_iter);
            __result = __result.sub(1);
            __result.assign_move(a);
        }
        __in_out_result::<Ptr<SourceModuleSpec>, Ptr<SourceModuleSpec>> { __in: original_last_iter, __out: __result }
    }

    #[inline]
    pub unsafe fn call_i32(
        self,
        __first: Ptr<NonTrivial>,
        __last: Ptr<NonTrivial>,
        mut __result: Ptr<NonTrivial>,
    ) -> __in_out_result<Ptr<NonTrivial>, Ptr<NonTrivial>> {
        let mut last_iter = IterOpsClassicAlgPolicy::next(__first, __last);
        let original_last_iter = last_iter;
        while __first != last_iter {
            last_iter = last_iter.sub(1);
            let a = IterOpsClassicAlgPolicy::__iter_move(last_iter);
            __result = __result.sub(1);
            __result.assign_move(a);
        }
        __in_out_result::<Ptr<NonTrivial>, Ptr<NonTrivial>> { __in: original_last_iter, __out: __result }
    }

    #[inline]
    pub unsafe fn call_module(
        self,
        __first: Ptr<Module>,
        __last: Ptr<Module>,
        mut __result: Ptr<Module>,
    ) -> __in_out_result<Ptr<Module>, Ptr<Module>> {
        let mut last_iter = IterOpsClassicAlgPolicy::next(__first, __last);
        let original_last_iter = last_iter;
        while __first != last_iter {
            last_iter = last_iter.sub(1);
            let a = IterOpsClassicAlgPolicy::__iter_move(last_iter);
            __result = __result.sub(1);
            __result.assign_move(a);
        }
        __in_out_result::<Ptr<Module>, Ptr<Module>> { __in: original_last_iter, __out: __result }
    }

    #[inline]
    pub unsafe fn call_recursion_group(
        self,
        __first: Ptr<RecursionGroup>,
        __last: Ptr<RecursionGroup>,
        mut __result: Ptr<RecursionGroup>,
    ) -> __in_out_result<Ptr<RecursionGroup>, Ptr<RecursionGroup>> {
        let mut last_iter = IterOpsClassicAlgPolicy::next(__first, __last);
        let original_last_iter = last_iter;
        while __first != last_iter {
            last_iter = last_iter.sub(1);
            let a = IterOpsClassicAlgPolicy::__iter_move(last_iter);
            __result = __result.sub(1);
            __result.assign_move(a);
        }
        __in_out_result::<Ptr<RecursionGroup>, Ptr<RecursionGroup>> { __in: original_last_iter, __out: __result }
    }

    #[inline]
    pub unsafe fn call_sub_type(
        self,
        __first: Ptr<SubType>,
        __last: Ptr<SubType>,
        mut __result: Ptr<SubType>,
    ) -> __in_out_result<Ptr<SubType>, Ptr<SubType>> {
        let mut last_iter = IterOpsClassicAlgPolicy::next(__first, __last);
        let original_last_iter = last_iter;
        while __first != last_iter {
            last_iter = last_iter.sub(1);
            let a = IterOpsClassicAlgPolicy::__iter_move(last_iter);
            __result = __result.sub(1);
            __result.assign_move(a);
        }
        __in_out_result::<Ptr<SubType>, Ptr<SubType>> { __in: original_last_iter, __out: __result }
    }
}

#[inline]
pub unsafe fn __pop_heap_state_transition(
    __first: Ptr<StateTransition>,
    mut __last: Ptr<StateTransition>,
    __comp: impl Fn(Ptr<StateTransition>, Ptr<StateTransition>) -> bool + Copy,
    __len: isize,
) {
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr() as *mut i8));
    let __comp_ref = __comp;
    if __len > 1 {
        rt::scoped!(StateTransition, top = StateTransition::new_move(IterOpsClassicAlgPolicy::__iter_move(__first))); // create a hole at __first
        let mut hole = __floyd_sift_down_state_transition(__first, __comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            hole.assign_move(top.p());
        } else {
            hole.assign_move(IterOpsClassicAlgPolicy::__iter_move(__last));
            hole = hole.add(1);
            __last.assign_move(top.p());
            __sift_up_state_transition(__first, hole, __comp_ref, rt::ptr_diff(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_string(
    __first: Ptr<pair<string, Ptr<Regexp>>>,
    mut __last: Ptr<pair<string, Ptr<Regexp>>>,
    __comp: impl Fn(Ptr<pair<string, Ptr<Regexp>>>, Ptr<pair<string, Ptr<Regexp>>>) -> bool + Copy,
    __len: isize,
) {
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr() as *mut i8));
    let __comp_ref = __comp;
    if __len > 1 {
        rt::scoped!(pair<string, Ptr<Regexp>>, top = pair::new_move(IterOpsClassicAlgPolicy::__iter_move(__first))); // create a hole at __first
        let mut hole = __floyd_sift_down_string(__first, __comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            hole.assign_move_string_pair(top.p());
        } else {
            hole.assign_move_string_pair(IterOpsClassicAlgPolicy::__iter_move(__last));
            hole = hole.add(1);
            __last.assign_move_string_pair(top.p());
            __sift_up_string(__first, hole, __comp_ref, rt::ptr_diff(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __sift_up_state_transition(
    __first: Ptr<StateTransition>,
    mut __last: Ptr<StateTransition>,
    __comp: impl Fn(Ptr<StateTransition>, Ptr<StateTransition>) -> bool + Copy,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = __first.offset(__len);
        if __comp(ptr, {
            __last = __last.sub(1);
            __last
        }) {
            rt::scoped!(StateTransition, t = StateTransition::new_move(IterOpsClassicAlgPolicy::__iter_move(__last)));
            loop {
                __last.assign_move(IterOpsClassicAlgPolicy::__iter_move(ptr));
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.offset(__len);
                if !__comp(ptr, t.p()) {
                    break;
                }
            }
            __last.assign_move(t.p());
        }
    }
}

#[inline]
pub unsafe fn __sift_up_string(
    __first: Ptr<pair<string, Ptr<Regexp>>>,
    mut __last: Ptr<pair<string, Ptr<Regexp>>>,
    __comp: impl Fn(Ptr<pair<string, Ptr<Regexp>>>, Ptr<pair<string, Ptr<Regexp>>>) -> bool + Copy,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = __first.offset(__len);
        if __comp(ptr, {
            __last = __last.sub(1);
            __last
        }) {
            rt::scoped!(pair<string, Ptr<Regexp>>, t = pair::new_move(IterOpsClassicAlgPolicy::__iter_move(__last)));
            loop {
                __last.assign_move_string_pair(IterOpsClassicAlgPolicy::__iter_move(ptr));
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.offset(__len);
                if !__comp(ptr, t.p()) {
                    break;
                }
            }
            __last.assign_move_string_pair(t.p());
        }
    }
}

impl __equal {
    #[inline]
    pub unsafe fn call(
        self,
        __range1: Ptr<[u8; 4]>,
        __range2: span<u8>,
        __pred: RangesEqualTo,
        __proj1: identity,
        __proj2: identity,
    ) -> bool {
        if SIZE.call(__range1) != SIZE.call_value_u8_span(__range2) {
            return false;
        }
        let pair { first: __ufirst1, second: __ulast1 } = __unwrap_range_2(BEGIN.call(__range1), END.call(__range1));
        let pair { first: __ufirst2, second: __ulast2 } = __unwrap_range::<
            _,
            Ptr<u8>,
            __unwrap_iter_impl<__wrap_iter<Ptr<u8>>>,
        >(BEGIN.call_u8(__range2), END.call_u8(__range2));
        __equal_impl(__ufirst1, __ulast1, __ufirst2, __ulast2, __pred, __proj1, __proj2)
    }
}

#[inline]
pub unsafe fn __search_random_access_impl(
    mut __first1: __wrap_iter<Ptr<u8>>,
    __last1: __wrap_iter<Ptr<u8>>,
    __first2: __wrap_iter<Ptr<u8>>,
    __last2: __wrap_iter<Ptr<u8>>,
    __pred: Ptr<__equal_to>,
    __proj1: Ptr<__identity>,
    __proj2: Ptr<__identity>,
    __size1: isize,
    __size2: isize,
) -> pair<__wrap_iter<Ptr<u8>>, __wrap_iter<Ptr<u8>>> {
    let s = __first1.add(__size1).sub(__size2.wrapping_sub(1)); // Start of pattern match can't go beyond here
    loop {
        loop {
            if eq_wrap_iter(__first1, s) {
                IterOpsClassicAlgPolicy::__advance_to(__first1.p(), __last1);
                return make_pair::<Ptr<__wrap_iter<Ptr<u8>>>, Ptr<__wrap_iter<Ptr<u8>>>, _, _, _, _>(
                    __first1, __first1,
                );
            }
            if __invoke_equal_to::<_, _, u8, _>(
                *__pred,
                *__invoke_identity(*__proj1, __first1.deref()),
                *__invoke_identity(*__proj2, __first2.deref()),
            ) {
                break;
            }
            __first1.inc();
        }
        let m1 = __first1;
        let m2 = __first2;
        loop {
            if eq_wrap_iter(*m2.inc(), __last2) {
                return make_pair::<Ptr<__wrap_iter<Ptr<u8>>>, __wrap_iter<Ptr<u8>>, _, _, _, _>(
                    __first1,
                    __first1.add(__size2),
                );
            }
            m1.inc(); // no need to check range on __m1 because __s guarantees we have enough source
            if !__invoke_equal_to::<_, _, u8, _>(
                *__pred,
                *__invoke_identity(*__proj1, m1.deref()),
                *__invoke_identity(*__proj2, m2.deref()),
            ) {
                __first1.inc();
                break;
            }
        }
    }
}

#[inline]
pub unsafe fn __search_impl(
    __first1: __wrap_iter<Ptr<u8>>,
    __last1: __wrap_iter<Ptr<u8>>,
    __first2: __wrap_iter<Ptr<u8>>,
    __last2: __wrap_iter<Ptr<u8>>,
    __pred: Ptr<__equal_to>,
    __proj1: Ptr<__identity>,
    __proj2: Ptr<__identity>,
) -> pair<__wrap_iter<Ptr<u8>>, __wrap_iter<Ptr<u8>>> {
    let size2 = sub_wrap_iter(__last2, __first2);
    if size2 == 0 {
        return make_pair::<Ptr<__wrap_iter<Ptr<u8>>>, Ptr<__wrap_iter<Ptr<u8>>>, _, _, _, _>(__first1, __first1);
    }
    let size1 = sub_wrap_iter(__last1, __first1);
    if size1 < size2 {
        return make_pair::<Ptr<__wrap_iter<Ptr<u8>>>, Ptr<__wrap_iter<Ptr<u8>>>, _, _, _, _>(__last1, __last1);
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
    __first1: Ptr<__tree_const_iterator<usize, Ptr<__tree_node<usize, usize>>>>,
    __first2: Ptr<__tree_const_iterator<usize, Ptr<__tree_node<usize, usize>>>>,
    __result: Ptr<back_insert_iterator<vector<usize, allocator<usize>>>>,
    __prev_may_be_equal: Ptr<bool>,
) {
    if __may_be_equal && *__prev_may_be_equal {
        (*__result).deref().assign_copy_usize(*(*__first1).deref());
        __first1.inc();
        __first2.inc();
        *__prev_may_be_equal.m() = false;
    } else {
        *__prev_may_be_equal.m() = __may_be_equal;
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
    mut __first1: __tree_const_iterator<usize, Ptr<__tree_node<usize, usize>>>,
    __last1: __tree_const_iterator<usize, Ptr<__tree_node<usize, usize>>>,
    mut __first2: __tree_const_iterator<usize, Ptr<__tree_node<usize, usize>>>,
    __last2: __tree_const_iterator<usize, Ptr<__tree_node<usize, usize>>>,
    mut __result: back_insert_iterator<vector<usize, allocator<usize>>>,
    __comp: Ptr<LessVoid>,
    p7: forward_iterator_tag,
    p8: forward_iterator_tag,
) -> SetIntersectionResultUsize {
    let mut prev_may_be_equal = false;
    while tree::ne_tree_const_iterator(__first2, __last2) {
        let mut first1_next = __lower_bound_onesided(__first1, __last1, __first2.deref(), __comp);
        swap_mut(first1_next.p(), __first1.p());
        // keeping in mind that a==b iff !(a<b) && !(b<a):
        // if we can't advance __first1, that means !(*__first1 < *_first2), therefore __may_be_equal==true
        __set_intersection_add_output_if_equal(
            eq_tree_const_iterator(__first1, first1_next),
            __first1.p(),
            __first2.p(),
            __result.p(),
            prev_may_be_equal.p(),
        );
        if eq_tree_const_iterator(__first1, __last1) {
            break;
        }
        let mut first2_next = __lower_bound_onesided(__first2, __last2, __first1.deref(), __comp);
        swap_mut(first2_next.p(), __first2.p());
        __set_intersection_add_output_if_equal(
            eq_tree_const_iterator(__first2, first2_next),
            __first1.p(),
            __first2.p(),
            __result.p(),
            prev_may_be_equal.p(),
        );
    }
    SetIntersectionResultUsize::new(
        IterOpsClassicAlgPolicy::next(__first1, __last1),
        IterOpsClassicAlgPolicy::next(__first2, __last2),
        __result,
    )
}

#[inline]
pub unsafe fn __sift_down_state_transition(
    __first: Ptr<StateTransition>,
    __comp: impl Fn(Ptr<StateTransition>, Ptr<StateTransition>) -> bool + Copy,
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
        top = StateTransition::new_move(IterOpsClassicAlgPolicy::__iter_move(__first.offset(__start)))
    );
    loop {
        // we are not in heap-order, swap the parent with its largest child
        __first.offset(__start).assign_move(IterOpsClassicAlgPolicy::__iter_move(__first.offset(child)));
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
        if __comp(__first.offset(child), top.p()) {
            break;
        }
    }
    __first.offset(__start).assign_move(top.p());
}

#[inline]
pub unsafe fn __sift_down_string(
    __first: Ptr<pair<string, Ptr<Regexp>>>,
    __comp: impl Fn(Ptr<pair<string, Ptr<Regexp>>>, Ptr<pair<string, Ptr<Regexp>>>) -> bool + Copy,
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
    rt::scoped!(pair<string, Ptr<Regexp>>, top = pair::new_move(IterOpsClassicAlgPolicy::__iter_move(__first.offset(__start))));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        __first.offset(__start).assign_move_string_pair(IterOpsClassicAlgPolicy::__iter_move(__first.offset(child)));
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
        if __comp(__first.offset(child), top.p()) {
            break;
        }
    }
    __first.offset(__start).assign_move_string_pair(top.p());
}

#[inline]
pub unsafe fn __floyd_sift_down_state_transition(
    __first: Ptr<StateTransition>,
    __comp: impl Fn(Ptr<StateTransition>, Ptr<StateTransition>) -> bool + Copy,
    __len: isize,
) -> Ptr<StateTransition> {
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
        hole.assign_move(IterOpsClassicAlgPolicy::__iter_move(child_i));
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_string(
    __first: Ptr<pair<string, Ptr<Regexp>>>,
    __comp: impl Fn(Ptr<pair<string, Ptr<Regexp>>>, Ptr<pair<string, Ptr<Regexp>>>) -> bool + Copy,
    __len: isize,
) -> Ptr<pair<string, Ptr<Regexp>>> {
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
        hole.assign_move_string_pair(IterOpsClassicAlgPolicy::__iter_move(child_i));
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

/// Sort the iterator range [__first, __last) using the comparator __comp using
/// the insertion sort algorithm.
pub unsafe fn __insertion_sort_state_transition(
    __first: Ptr<StateTransition>,
    __last: Ptr<StateTransition>,
    __comp: impl Fn(Ptr<StateTransition>, Ptr<StateTransition>) -> bool + Copy,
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
            rt::scoped!(StateTransition, t = StateTransition::new_move(IterOpsClassicAlgPolicy::__iter_move(i)));
            let mut k = j;
            j = i;
            loop {
                j.assign_move(IterOpsClassicAlgPolicy::__iter_move(k));
                j = k;
                if !(j != __first
                    && __comp(t.p(), {
                        k = k.sub(1);
                        k
                    }))
                {
                    break;
                }
            }
            j.assign_move(t.p());
        }
        i = i.add(1);
    }
}

pub unsafe fn __insertion_sort_string(
    __first: Ptr<pair<string, Ptr<Regexp>>>,
    __last: Ptr<pair<string, Ptr<Regexp>>>,
    __comp: impl Fn(Ptr<pair<string, Ptr<Regexp>>>, Ptr<pair<string, Ptr<Regexp>>>) -> bool + Copy,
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
            rt::scoped!(pair<string, Ptr<Regexp>>, t = pair::new_move(IterOpsClassicAlgPolicy::__iter_move(i)));
            let mut k = j;
            j = i;
            loop {
                j.assign_move_string_pair(IterOpsClassicAlgPolicy::__iter_move(k));
                j = k;
                if !(j != __first
                    && __comp(t.p(), {
                        k = k.sub(1);
                        k
                    }))
                {
                    break;
                }
            }
            j.assign_move_string_pair(t.p());
        }
        i = i.add(1);
    }
}

pub unsafe fn __insertion_sort_void(
    __first: __wrap_iter<Ptr<pair<usize, i32>>>,
    __last: __wrap_iter<Ptr<pair<usize, i32>>>,
    __comp: Ptr<LessVoid>,
) {
    if eq_wrap_iter(__first, __last) {
        return;
    }
    let i = __first;
    i.inc();
    while !eq_wrap_iter(i, __last) {
        let mut j = i;
        j.dec();
        if __comp.call(*i.deref(), *j.deref()) {
            let mut t = *IterOpsClassicAlgPolicy::__iter_move_2(i);
            let k = j;
            j = i;
            loop {
                j.deref().assign_move(IterOpsClassicAlgPolicy::__iter_move_2(k));
                j = k;
                if !(!eq_wrap_iter(j, __first) && {
                    let p = (*k.dec()).deref();
                    __comp.call(t, *p)
                }) {
                    break;
                }
            }
            j.deref().assign_move(t.p());
        }
        i.inc();
    }
}

/// Sort the iterator range [__first, __last) using the comparator __comp using
/// the insertion sort algorithm.  Insertion sort has two loops, outer and inner.
/// The implementation below has no bounds check (unguarded) for the inner loop.
/// Assumes that there is an element in the position (__first - 1) and that each
/// element in the input range is greater or equal to the element at __first - 1.
pub unsafe fn __insertion_sort_unguarded_state_transition(
    __first: Ptr<StateTransition>,
    __last: Ptr<StateTransition>,
    __comp: impl Fn(Ptr<StateTransition>, Ptr<StateTransition>) -> bool + Copy,
) {
    if __first == __last {
        return;
    }
    let leftmost = __first.sub(1);
    let mut i = __first.add(1);
    while i != __last {
        let mut j = i.sub(1);
        if __comp(i, j) {
            rt::scoped!(StateTransition, t = StateTransition::new_move(IterOpsClassicAlgPolicy::__iter_move(i)));
            let mut k = j;
            j = i;
            loop {
                j.assign_move(IterOpsClassicAlgPolicy::__iter_move(k));
                j = k;
                rt::check!(k != leftmost, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:293: libc++ Hardening assertion __k != __leftmost failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
                k = k.sub(1);
                if !__comp(t.p(), k) {
                    break;
                }
            } // No need for bounds check due to the assumption stated above.
            j.assign_move(t.p());
        }
        i = i.add(1);
    }
}

pub unsafe fn __insertion_sort_unguarded_string(
    __first: Ptr<pair<string, Ptr<Regexp>>>,
    __last: Ptr<pair<string, Ptr<Regexp>>>,
    __comp: impl Fn(Ptr<pair<string, Ptr<Regexp>>>, Ptr<pair<string, Ptr<Regexp>>>) -> bool + Copy,
) {
    if __first == __last {
        return;
    }
    let leftmost = __first.sub(1);
    let mut i = __first.add(1);
    while i != __last {
        let mut j = i.sub(1);
        if __comp(i, j) {
            rt::scoped!(pair<string, Ptr<Regexp>>, t = pair::new_move(IterOpsClassicAlgPolicy::__iter_move(i)));
            let mut k = j;
            j = i;
            loop {
                j.assign_move_string_pair(IterOpsClassicAlgPolicy::__iter_move(k));
                j = k;
                rt::check!(k != leftmost, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:293: libc++ Hardening assertion __k != __leftmost failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
                k = k.sub(1);
                if !__comp(t.p(), k) {
                    break;
                }
            } // No need for bounds check due to the assumption stated above.
            j.assign_move_string_pair(t.p());
        }
        i = i.add(1);
    }
}

pub unsafe fn __insertion_sort_incomplete_state_transition(
    __first: Ptr<StateTransition>,
    mut __last: Ptr<StateTransition>,
    __comp: impl Fn(Ptr<StateTransition>, Ptr<StateTransition>) -> bool + Copy,
) -> bool {
    match rt::ptr_diff(__last, __first) {
        0 | 1 => return true,
        2 => {
            __last = __last.sub(1);
            if __comp(__last, __first) {
                IterOpsClassicAlgPolicy::iter_swap(__first, __last);
            }
            return true;
        }
        3 => {
            __sort3_3(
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
            __sort4_2(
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
            __sort5_2(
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
    __sort3_3(__first, __first.add(1), j, __comp);
    let limit: u32 = 8;
    let mut count: u32 = 0;
    let mut i = j.add(1);
    while i != __last {
        if __comp(i, j) {
            rt::scoped!(StateTransition, t = StateTransition::new_move(IterOpsClassicAlgPolicy::__iter_move(i)));
            let mut k = j;
            j = i;
            loop {
                j.assign_move(IterOpsClassicAlgPolicy::__iter_move(k));
                j = k;
                if !(j != __first
                    && __comp(t.p(), {
                        k = k.sub(1);
                        k
                    }))
                {
                    break;
                }
            }
            j.assign_move(t.p());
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
    __first: Ptr<pair<string, Ptr<Regexp>>>,
    mut __last: Ptr<pair<string, Ptr<Regexp>>>,
    __comp: impl Fn(Ptr<pair<string, Ptr<Regexp>>>, Ptr<pair<string, Ptr<Regexp>>>) -> bool + Copy,
) -> bool {
    match rt::ptr_diff(__last, __first) {
        0 | 1 => return true,
        2 => {
            __last = __last.sub(1);
            if __comp(__last, __first) {
                IterOpsClassicAlgPolicy::iter_swap(__first, __last);
            }
            return true;
        }
        3 => {
            __sort3_3(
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
            __sort4_2(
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
            __sort5_2(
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
    __sort3_3(__first, __first.add(1), j, __comp);
    let limit: u32 = 8;
    let mut count: u32 = 0;
    let mut i = j.add(1);
    while i != __last {
        if __comp(i, j) {
            rt::scoped!(pair<string, Ptr<Regexp>>, t = pair::new_move(IterOpsClassicAlgPolicy::__iter_move(i)));
            let mut k = j;
            j = i;
            loop {
                j.assign_move_string_pair(IterOpsClassicAlgPolicy::__iter_move(k));
                j = k;
                if !(j != __first
                    && __comp(t.p(), {
                        k = k.sub(1);
                        k
                    }))
                {
                    break;
                }
            }
            j.assign_move_string_pair(t.p());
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
    mut __first: Ptr<StateTransition>,
    mut __last: Ptr<StateTransition>,
    __comp: impl Fn(Ptr<StateTransition>, Ptr<StateTransition>) -> bool + Copy,
) -> pair<Ptr<StateTransition>, bool> {
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    rt::scoped!(StateTransition, pivot = StateTransition::new_move(IterOpsClassicAlgPolicy::__iter_move(__first)));
    // Find the first element greater or equal to the pivot.  It will be always
    // guarded because __introsort will do the median-of-three before calling
    // this.
    loop {
        __first = __first.add(1);
        rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:603: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
        if !__comp(__first, pivot.p()) {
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
                pivot.p(),
            )
        {}
    } else {
        // Guarded.
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:615: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if __comp(__last, pivot.p()) {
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
        IterOpsClassicAlgPolicy::iter_swap(__first, __last);
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:633: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            if !__comp(__first, pivot.p()) {
                break;
            }
        }
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:638: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if __comp(__last, pivot.p()) {
                break;
            }
        }
    }
    // Move the pivot to its correct position.
    let pivot_pos = __first.sub(1);
    if begin != pivot_pos {
        begin.assign_move(IterOpsClassicAlgPolicy::__iter_move(pivot_pos));
    }
    pivot_pos.assign_move(pivot.p());
    make_pair::<Ptr<Ptr<StateTransition>>, Ptr<bool>, _, _, _, _>(pivot_pos, already_partitioned)
}

pub unsafe fn __partition_with_equals_on_right_string(
    mut __first: Ptr<pair<string, Ptr<Regexp>>>,
    mut __last: Ptr<pair<string, Ptr<Regexp>>>,
    __comp: impl Fn(Ptr<pair<string, Ptr<Regexp>>>, Ptr<pair<string, Ptr<Regexp>>>) -> bool + Copy,
) -> pair<Ptr<pair<string, Ptr<Regexp>>>, bool> {
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    rt::scoped!(pair<string, Ptr<Regexp>>, pivot = pair::new_move(IterOpsClassicAlgPolicy::__iter_move(__first)));
    // Find the first element greater or equal to the pivot.  It will be always
    // guarded because __introsort will do the median-of-three before calling
    // this.
    loop {
        __first = __first.add(1);
        rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:603: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
        if !__comp(__first, pivot.p()) {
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
                pivot.p(),
            )
        {}
    } else {
        // Guarded.
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:615: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if __comp(__last, pivot.p()) {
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
        IterOpsClassicAlgPolicy::iter_swap(__first, __last);
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:633: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            if !__comp(__first, pivot.p()) {
                break;
            }
        }
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:638: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if __comp(__last, pivot.p()) {
                break;
            }
        }
    }
    // Move the pivot to its correct position.
    let pivot_pos = __first.sub(1);
    if begin != pivot_pos {
        begin.assign_move_string_pair(IterOpsClassicAlgPolicy::__iter_move(pivot_pos));
    }
    pivot_pos.assign_move_string_pair(pivot.p());
    make_pair::<Ptr<Ptr<pair<string, Ptr<Regexp>>>>, Ptr<bool>, _, _, _, _>(pivot_pos, already_partitioned)
}

/// Similar to the above function.  Elements equivalent to the pivot are put to
/// the left of the pivot.  Returns the iterator to the pivot element.
pub unsafe fn __partition_with_equals_on_left_state_transition(
    mut __first: Ptr<StateTransition>,
    mut __last: Ptr<StateTransition>,
    __comp: impl Fn(Ptr<StateTransition>, Ptr<StateTransition>) -> bool + Copy,
) -> Ptr<StateTransition> {
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    rt::scoped!(StateTransition, pivot = StateTransition::new_move(IterOpsClassicAlgPolicy::__iter_move(__first)));
    if __comp(pivot.p(), __last.sub(1)) {
        // Guarded.
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:669: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            if __comp(pivot.p(), __first) {
                break;
            }
        }
    } else {
        while {
            __first = __first.add(1);
            __first
        } < __last
            && !__comp(pivot.p(), __first)
        {}
    }
    if __first < __last {
        // It will be always guarded because __introsort will do the
        // median-of-three before calling this.
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:682: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if !__comp(pivot.p(), __last) {
                break;
            }
        }
    }
    while __first < __last {
        IterOpsClassicAlgPolicy::iter_swap(__first, __last);
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:692: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            if __comp(pivot.p(), __first) {
                break;
            }
        }
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:697: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if !__comp(pivot.p(), __last) {
                break;
            }
        }
    }
    let pivot_pos = __first.sub(1);
    if begin != pivot_pos {
        begin.assign_move(IterOpsClassicAlgPolicy::__iter_move(pivot_pos));
    }
    pivot_pos.assign_move(pivot.p());
    __first
}

pub unsafe fn __partition_with_equals_on_left_string(
    mut __first: Ptr<pair<string, Ptr<Regexp>>>,
    mut __last: Ptr<pair<string, Ptr<Regexp>>>,
    __comp: impl Fn(Ptr<pair<string, Ptr<Regexp>>>, Ptr<pair<string, Ptr<Regexp>>>) -> bool + Copy,
) -> Ptr<pair<string, Ptr<Regexp>>> {
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    rt::scoped!(pair<string, Ptr<Regexp>>, pivot = pair::new_move(IterOpsClassicAlgPolicy::__iter_move(__first)));
    if __comp(pivot.p(), __last.sub(1)) {
        // Guarded.
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:669: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            if __comp(pivot.p(), __first) {
                break;
            }
        }
    } else {
        while {
            __first = __first.add(1);
            __first
        } < __last
            && !__comp(pivot.p(), __first)
        {}
    }
    if __first < __last {
        // It will be always guarded because __introsort will do the
        // median-of-three before calling this.
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:682: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if !__comp(pivot.p(), __last) {
                break;
            }
        }
    }
    while __first < __last {
        IterOpsClassicAlgPolicy::iter_swap(__first, __last);
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:692: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            if __comp(pivot.p(), __first) {
                break;
            }
        }
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:697: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if !__comp(pivot.p(), __last) {
                break;
            }
        }
    }
    let pivot_pos = __first.sub(1);
    if begin != pivot_pos {
        begin.assign_move_string_pair(IterOpsClassicAlgPolicy::__iter_move(pivot_pos));
    }
    pivot_pos.assign_move_string_pair(pivot.p());
    __first
}

pub unsafe fn __sort_dispatch(__first: Ptr<i8>, __last: Ptr<i8>, p3: LessVoid) {
    let mut comp = rt::room!(__less<i8>);
    __sort_i8(__first.raw(), __last.raw(), comp.p().raw());
}

pub unsafe fn __insertion_sort_move(
    __first1: __wrap_iter<Ptr<pair<usize, i32>>>,
    __last1: __wrap_iter<Ptr<pair<usize, i32>>>,
    __first2: Ptr<pair<usize, i32>>,
    __comp: Ptr<LessVoid>,
) {
    if !eq_wrap_iter(__first1, __last1) {
        let mut d = __destruct_n::new_2(0);
        rt::scoped!(unique_ptr_2<pair<usize, i32>, Ptr<__destruct_n>>, h = unique_ptr_2::with_ptr(__first2, d.p()));
        let mut last2 = __first2;
        __construct_at_with_arg(last2, *IterOpsClassicAlgPolicy::__iter_move_2(__first1));
        last2 = last2.add(1);
        while !eq_wrap_iter(*__first1.inc(), __last1) {
            let mut j2 = last2;
            let mut i2 = j2;
            i2 = i2.sub(1);
            if __comp.call(*__first1.deref(), *i2) {
                __construct_at_with_arg(j2, *i2);
                j2 = j2.sub(1);
                while i2 != __first2
                    && __comp.call(*__first1.deref(), *{
                        i2 = i2.sub(1);
                        i2
                    })
                {
                    j2.assign_move(i2);
                    j2 = j2.sub(1);
                }
                j2.assign_move(IterOpsClassicAlgPolicy::__iter_move_2(__first1));
            } else {
                __construct_at_with_arg(j2, *IterOpsClassicAlgPolicy::__iter_move_2(__first1));
            }
            last2 = last2.add(1);
        }
        h.release();
    }
}

pub unsafe fn __merge_move_construct(
    __first1: __wrap_iter<Ptr<pair<usize, i32>>>,
    __last1: __wrap_iter<Ptr<pair<usize, i32>>>,
    __first2: __wrap_iter<Ptr<pair<usize, i32>>>,
    __last2: __wrap_iter<Ptr<pair<usize, i32>>>,
    mut __result: Ptr<pair<usize, i32>>,
    __comp: Ptr<LessVoid>,
) {
    let mut d = __destruct_n::new_2(0);
    rt::scoped!(unique_ptr_2<pair<usize, i32>, Ptr<__destruct_n>>, h = unique_ptr_2::with_ptr(__result, d.p()));
    loop {
        if eq_wrap_iter(__first1, __last1) {
            while !eq_wrap_iter(__first2, __last2) {
                __construct_at_with_arg(__result, *IterOpsClassicAlgPolicy::__iter_move_2(__first2));
                __first2.inc();
                __result = __result.add(1);
            }
            h.release();
            return;
        }
        if eq_wrap_iter(__first2, __last2) {
            while !eq_wrap_iter(__first1, __last1) {
                __construct_at_with_arg(__result, *IterOpsClassicAlgPolicy::__iter_move_2(__first1));
                __first1.inc();
                __result = __result.add(1);
            }
            h.release();
            return;
        }
        if __comp.call(*__first2.deref(), *__first1.deref()) {
            __construct_at_with_arg(__result, *IterOpsClassicAlgPolicy::__iter_move_2(__first2));
            __first2.inc();
        } else {
            __construct_at_with_arg(__result, *IterOpsClassicAlgPolicy::__iter_move_2(__first1));
            __first1.inc();
        }
        __result = __result.add(1);
    }
}

pub unsafe fn __merge_move_assign(
    mut __first1: Ptr<pair<usize, i32>>,
    __last1: Ptr<pair<usize, i32>>,
    mut __first2: Ptr<pair<usize, i32>>,
    __last2: Ptr<pair<usize, i32>>,
    __result: __wrap_iter<Ptr<pair<usize, i32>>>,
    __comp: Ptr<LessVoid>,
) {
    while __first1 != __last1 {
        if __first2 == __last2 {
            while __first1 != __last1 {
                __result.deref().assign_move(IterOpsClassicAlgPolicy::__iter_move(__first1));
                __first1 = __first1.add(1);
                __result.inc();
            }
            return;
        }
        if __comp.call(*__first2, *__first1) {
            __result.deref().assign_move(IterOpsClassicAlgPolicy::__iter_move(__first2));
            __first2 = __first2.add(1);
        } else {
            __result.deref().assign_move(IterOpsClassicAlgPolicy::__iter_move(__first1));
            __first1 = __first1.add(1);
        }
        __result.inc();
    }
    while __first2 != __last2 {
        __result.deref().assign_move(IterOpsClassicAlgPolicy::__iter_move(__first2));
        __first2 = __first2.add(1);
        __result.inc();
    }
}

pub unsafe fn __stable_sort_move(
    __first1: __wrap_iter<Ptr<pair<usize, i32>>>,
    __last1: __wrap_iter<Ptr<pair<usize, i32>>>,
    __comp: Ptr<LessVoid>,
    __len: isize,
    mut __first2: Ptr<pair<usize, i32>>,
) {
    match __len {
        0 => return,
        1 => {
            __construct_at_with_arg(__first2, *IterOpsClassicAlgPolicy::__iter_move_2(__first1));
            return;
        }
        2 => {
            let mut d = __destruct_n::new_2(0);
            rt::scoped!(
                unique_ptr_2<pair<usize, i32>, Ptr<__destruct_n>>,
                h2 = unique_ptr_2::with_ptr(__first2, d.p())
            );
            let p = (*__last1.dec()).deref();
            let p_2 = __first1.deref();
            if __comp.call(*p, *p_2) {
                __construct_at_with_arg(__first2, *IterOpsClassicAlgPolicy::__iter_move_2(__last1));
                __first2 = __first2.add(1);
                __construct_at_with_arg(__first2, *IterOpsClassicAlgPolicy::__iter_move_2(__first1));
            } else {
                __construct_at_with_arg(__first2, *IterOpsClassicAlgPolicy::__iter_move_2(__first1));
                __first2 = __first2.add(1);
                __construct_at_with_arg(__first2, *IterOpsClassicAlgPolicy::__iter_move_2(__last1));
            }
            h2.release();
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
    __first: __wrap_iter<Ptr<pair<usize, i32>>>,
    __last: __wrap_iter<Ptr<pair<usize, i32>>>,
    __comp: Ptr<LessVoid>,
    __len: isize,
    __buff: Ptr<pair<usize, i32>>,
    __buff_size: isize,
) {
    match __len {
        0 | 1 => return,
        2 => {
            let p = (*__last.dec()).deref();
            let p_2 = __first.deref();
            if __comp.call(*p, *p_2) {
                IterOpsClassicAlgPolicy::iter_swap(__first, __last);
            }
            return;
        }
        _ => {}
    }
    if __len <= 0 {
        __insertion_sort_void(__first, __last, __comp);
        return;
    }
    let l2 = __len / 2;
    let m = __first.add(l2);
    if __len <= __buff_size {
        let mut d = __destruct_n::new_2(0);
        let _h2 = rt::scoped(unique_ptr_2::with_ptr(__buff, d.p()));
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

pub unsafe fn stable_sort(__first: __wrap_iter<Ptr<pair<usize, i32>>>, __last: __wrap_iter<Ptr<pair<usize, i32>>>) {
    algorithm::stable_sort::<_, LessVoid, 0>(__first, __last, rt::zeroed!(LessVoid));
}

#[inline]
pub unsafe fn transform(
    mut __first: Ptr<usize>,
    __last: Ptr<usize>,
    mut __result: Ptr<usize>,
    __op: impl Fn(usize) -> usize + Copy,
) -> Ptr<usize> {
    while __first != __last {
        *__result.m() = __op(*__first);
        __first = __first.add(1);
        __result = __result.add(1);
    }
    __result
}

// unique

#[inline]
pub unsafe fn __unique(
    mut __first: __wrap_iter<Ptr<string>>,
    __last: __wrap_iter<Ptr<string>>,
    __pred: Ptr<__equal_to>,
) -> pair<__wrap_iter<Ptr<string>>, __wrap_iter<Ptr<string>>> {
    let proj = rt::room!(__identity);
    __first = __adjacent_find(__first, __last, *__pred, proj);
    if !eq_wrap_iter(__first, __last) {
        // ...  a  a  ?  ...
        //      f     i
        let i = __first;
        i.inc();
        while !eq_wrap_iter(*i.inc(), __last) {
            if !__pred.call_string(__first.deref(), i.deref()) {
                let a = IterOpsClassicAlgPolicy::__iter_move_2(i);
                (*__first.inc()).deref().assign_move(a);
            }
        }
        __first.inc();
        return pair::with_u1(__first, i);
    }
    pair::with_u1(__first, __first)
}

#[inline]
pub unsafe fn unique_with_pred(
    __first: __wrap_iter<Ptr<string>>,
    __last: __wrap_iter<Ptr<string>>,
    mut __pred: __equal_to,
) -> __wrap_iter<Ptr<string>> {
    __unique(__first, __last, __pred.p()).first
}

#[inline]
pub unsafe fn unique(__first: __wrap_iter<Ptr<string>>, __last: __wrap_iter<Ptr<string>>) -> __wrap_iter<Ptr<string>> {
    unique_with_pred(__first, __last, rt::zeroed!(__equal_to))
}
