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
// From third_party/libc++/src/include/__algorithm/any_of.h, third_party/libc++/src/include/__algorithm/comp.h, third_party/libc++/src/include/__algorithm/copy.h, third_party/libc++/src/include/__algorithm/copy_if.h, third_party/libc++/src/include/__algorithm/copy_move_common.h, third_party/libc++/src/include/__algorithm/copy_n.h, third_party/libc++/src/include/__algorithm/find.h, third_party/libc++/src/include/__algorithm/find_if.h, third_party/libc++/src/include/__algorithm/inplace_merge.h, third_party/libc++/src/include/__algorithm/lower_bound.h, third_party/libc++/src/include/__algorithm/move.h, third_party/libc++/src/include/__algorithm/move_backward.h, third_party/libc++/src/include/__algorithm/partial_sort.h, third_party/libc++/src/include/__algorithm/pop_heap.h, third_party/libc++/src/include/__algorithm/push_heap.h, third_party/libc++/src/include/__algorithm/remove_if.h, third_party/libc++/src/include/__algorithm/replace_if.h, third_party/libc++/src/include/__algorithm/rotate.h, third_party/libc++/src/include/__algorithm/sift_down.h, third_party/libc++/src/include/__algorithm/sort.h, third_party/libc++/src/include/__algorithm/stable_sort.h, third_party/libc++/src/include/__algorithm/transform.h, third_party/libc++/src/include/__algorithm/unique_copy.h, third_party/libc++/src/include/__algorithm/upper_bound.h

use crate::imports::__libcpp_verbose_abort;
use crate::lib::algorithm;
use crate::lib::algorithm::{
    FindGenericClosure, InOutResultClassFieldExpression, InOutResultExternMacro, InOutResultMethod,
    IterOpsClassicAlgPolicy, LessVoid, UnwrapIterImplFalse, __copy_impl, __copy_ptr_3, __copy_ptr_4,
    __floyd_sift_down_void_ptr, __half_positive, __in_out_result, __insertion_sort, __invert, __make_heap,
    __move_backward, __move_backward_impl, __move_impl, __partial_sort_void, __reread_from_input_tag, __rewrap_iter,
    __rewrap_range, __sift_up_void_ptr, __sort3_2, __sort_heap, __swap_ranges, __unwrap_iter, __unwrap_iter_2,
    __unwrap_iter_impl, __unwrap_range, __unwrap_range_2, find_if_ref,
};
use crate::lib::bit::__bit_log2;
use crate::lib::compare::{CmpUnspecifiedParam, lt_strong_ordering};
use crate::lib::functional::__identity;
use crate::lib::iterator::{
    __wrap_iter, back_insert_iterator, eq_reverse_iterator, eq_wrap_iter, ne, ne_ptr___wrap_iter,
    random_access_iterator_tag, reverse_iterator, sub_wrap_iter,
};
use crate::lib::memory::{
    __assume_valid_range_wrap_iter, __construct_at_with_arg_4, __destruct_n, __temporary_buffer_deleter, allocator,
    unique_ptr_2,
};
use crate::lib::optional::optional_2;
use crate::lib::string::{cmp, eq_str, string};
use crate::lib::string_view::string_view;
use crate::lib::type_traits::{__invoke_identity, __invoke_name_overloads_closure, __to_unsigned_like};
use crate::lib::utility::{make_pair, pair};
use crate::lib::vector::{VectorTypePtr, vector};
use crate::src::torque::ast::{ClassFieldExpression, ConditionalAnnotation, Declaration};
use crate::src::torque::cfg::{Block, OptimizeCfgClosure};
use crate::src::torque::copies::lib::memory::__allocate_unique_temporary_buffer;
use crate::src::torque::copies::lib::string_view::eq;
use crate::src::torque::copies::lib::type_traits::{
    __invoke_contains_upper_case_closure, __invoke_expression_key_closure, __invoke_make_class_declaration_closure,
    __invoke_methods_closure,
};
use crate::src::torque::cpp_builder::{FunctionParameter, GetParameterNamesClosure};
use crate::src::torque::declarable::{ExternMacro, Method};
use crate::src::torque::implementation_visitor::{FormatAssertSourceClosure, FormatAssertSourceClosure_2};
use crate::src::torque::instructions::Instruction;
use crate::src::torque::layout_loader::ExpressionKeyClosure;
use crate::src::torque::rust_generator::NameOverloadsClosure;
use crate::src::torque::torque_parser::MakeClassDeclarationClosure;
use crate::src::torque::type_inference::GetResultClosure;
use crate::src::torque::types::{Field, MethodsClosure, ObjectSlotKind, Type, TypeChecker, VisitResult};
use crate::src::torque::utils::{ContainsUpperCaseClosure, TransformVectorClosure};
use rt::{Place as _, Ptr, Text as _};

#[inline]
pub unsafe fn __any_of(
    __first: __wrap_iter<Ptr<i8>>,
    __last: __wrap_iter<Ptr<i8>>,
    __pred: Ptr<ContainsUpperCaseClosure>,
    __proj: __identity,
) -> bool {
    !eq_wrap_iter(__find_if_contains_upper_case_closure(__first, __last, __pred, __proj), __last)
}

impl LessVoid {
    #[inline]
    pub unsafe fn call_string(self, __lhs: Ptr<string>, __rhs: Ptr<string>) -> bool {
        lt_strong_ordering(cmp(__lhs, __rhs), CmpUnspecifiedParam { _empty: 0 })
    }

    #[inline]
    pub unsafe fn call_object_slot_kind(self, __lhs: ObjectSlotKind, __rhs: ObjectSlotKind) -> bool {
        (__lhs as u8) < __rhs as u8
    }
}

impl __copy_impl {
    #[inline]
    pub unsafe fn call_class_field_expression(
        self,
        mut __first: Ptr<ClassFieldExpression>,
        __last: Ptr<ClassFieldExpression>,
        mut __result: Ptr<ClassFieldExpression>,
    ) -> __in_out_result<Ptr<ClassFieldExpression>, Ptr<ClassFieldExpression>> {
        while __first != __last {
            __result.assign(__first);
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result::<Ptr<ClassFieldExpression>, Ptr<ClassFieldExpression>> { __in: __first, __out: __result }
    }

    #[inline]
    pub unsafe fn call_conditional_annotation(
        self,
        mut __first: Ptr<ConditionalAnnotation>,
        __last: Ptr<ConditionalAnnotation>,
        mut __result: Ptr<ConditionalAnnotation>,
    ) -> __in_out_result<Ptr<ConditionalAnnotation>, Ptr<ConditionalAnnotation>> {
        while __first != __last {
            __result.assign(__first);
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result::<Ptr<ConditionalAnnotation>, Ptr<ConditionalAnnotation>> { __in: __first, __out: __result }
    }

    #[inline]
    pub unsafe fn call_field(
        self,
        mut __first: Ptr<Field>,
        __last: Ptr<Field>,
        mut __result: Ptr<Field>,
    ) -> __in_out_result<Ptr<Field>, Ptr<Field>> {
        while __first != __last {
            __result.assign(__first);
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result::<Ptr<Field>, Ptr<Field>> { __in: __first, __out: __result }
    }

    #[inline]
    pub unsafe fn call_string_wrap_iter(
        self,
        __first: reverse_iterator<__wrap_iter<Ptr<string>>>,
        __last: reverse_iterator<__wrap_iter<Ptr<string>>>,
        mut __result: Ptr<string>,
    ) -> __in_out_result<reverse_iterator<__wrap_iter<Ptr<string>>>, Ptr<string>> {
        while ne_ptr___wrap_iter(__first, __last) {
            __result.assign_str_str_2(__first.deref());
            __first.inc();
            __result = __result.add(1);
        }
        __in_out_result::<reverse_iterator<__wrap_iter<Ptr<string>>>, Ptr<string>> { __in: __first, __out: __result }
    }

    #[inline]
    pub unsafe fn call_instruction(
        self,
        mut __first: Ptr<Instruction>,
        __last: Ptr<Instruction>,
        mut __result: Ptr<Instruction>,
    ) -> __in_out_result<Ptr<Instruction>, Ptr<Instruction>> {
        while __first != __last {
            __result.assign(__first);
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result::<Ptr<Instruction>, Ptr<Instruction>> { __in: __first, __out: __result }
    }

    #[inline]
    pub unsafe fn call_type_checker(
        self,
        mut __first: Ptr<TypeChecker>,
        __last: Ptr<TypeChecker>,
        mut __result: Ptr<TypeChecker>,
    ) -> __in_out_result<Ptr<TypeChecker>, Ptr<TypeChecker>> {
        while __first != __last {
            __result.assign(__first);
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result::<Ptr<TypeChecker>, Ptr<TypeChecker>> { __in: __first, __out: __result }
    }

    #[inline]
    pub unsafe fn call_visit_result(
        self,
        mut __first: Ptr<VisitResult>,
        __last: Ptr<VisitResult>,
        mut __result: Ptr<VisitResult>,
    ) -> __in_out_result<Ptr<VisitResult>, Ptr<VisitResult>> {
        while __first != __last {
            __result.assign(__first);
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result::<Ptr<VisitResult>, Ptr<VisitResult>> { __in: __first, __out: __result }
    }
}

#[inline]
pub unsafe fn __copy_if_class_field_expression(
    __first: __wrap_iter<Ptr<ClassFieldExpression>>,
    __last: __wrap_iter<Ptr<ClassFieldExpression>>,
    __result: back_insert_iterator<vector<ClassFieldExpression, allocator<ClassFieldExpression>>>,
    __pred: Ptr<MakeClassDeclarationClosure>,
    __proj: Ptr<__identity>,
) -> InOutResultClassFieldExpression {
    while !eq_wrap_iter(__first, __last) {
        if rt::ok!(__invoke_make_class_declaration_closure(
            __pred,
            __invoke_identity::<ClassFieldExpression>(*__proj, __first.deref())
        )) {
            __result.deref().assign_copy_class_field_expression(__first.deref());
        }
        __first.inc();
    }
    InOutResultClassFieldExpression { __in: __first, __out: __result }
}

#[inline]
pub unsafe fn __copy_if_method(
    __first: __wrap_iter<Ptr<Ptr<Method>>>,
    __last: __wrap_iter<Ptr<Ptr<Method>>>,
    __result: back_insert_iterator<vector<Ptr<Method>, allocator<Ptr<Method>>>>,
    __pred: Ptr<MethodsClosure>,
    __proj: Ptr<__identity>,
) -> InOutResultMethod {
    while !eq_wrap_iter(__first, __last) {
        if __invoke_methods_closure(__pred, *__invoke_identity::<Ptr<Method>>(*__proj, __first.deref())) {
            __result.deref().assign_copy_method(*__first.deref());
        }
        __first.inc();
    }
    InOutResultMethod { __in: __first, __out: __result }
}

#[inline]
pub unsafe fn copy_if_class_field_expression(
    __first: __wrap_iter<Ptr<ClassFieldExpression>>,
    __last: __wrap_iter<Ptr<ClassFieldExpression>>,
    __result: back_insert_iterator<vector<ClassFieldExpression, allocator<ClassFieldExpression>>>,
    mut __pred: MakeClassDeclarationClosure,
) -> back_insert_iterator<vector<ClassFieldExpression, allocator<ClassFieldExpression>>> {
    let mut proj = rt::room!(__identity);
    rt::ok!(__copy_if_class_field_expression(__first, __last, __result, __pred.p(), proj.p())).__out
}

#[inline]
pub unsafe fn copy_if_method(
    __first: __wrap_iter<Ptr<Ptr<Method>>>,
    __last: __wrap_iter<Ptr<Ptr<Method>>>,
    __result: back_insert_iterator<vector<Ptr<Method>, allocator<Ptr<Method>>>>,
    __pred: Ptr<MethodsClosure>,
) -> back_insert_iterator<vector<Ptr<Method>, allocator<Ptr<Method>>>> {
    let mut proj = rt::room!(__identity);
    __copy_if_method(__first, __last, __result, __pred, proj.p()).__out
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_extern_macro_wrap_iter(
    __first: __wrap_iter<Ptr<Ptr<ExternMacro>>>,
    __last: __wrap_iter<Ptr<Ptr<ExternMacro>>>,
    __out_first: __wrap_iter<Ptr<Ptr<ExternMacro>>>,
) -> __in_out_result<__wrap_iter<Ptr<Ptr<ExternMacro>>>, __wrap_iter<Ptr<Ptr<ExternMacro>>>> {
    let range: pair<Ptr<Ptr<ExternMacro>>, Ptr<Ptr<ExternMacro>>> =
        __unwrap_range::<_, Ptr<Ptr<ExternMacro>>, __unwrap_iter_impl<__wrap_iter<Ptr<Ptr<ExternMacro>>>>>(
            __first, __last,
        );
    let result: __in_out_result<Ptr<Ptr<ExternMacro>>, Ptr<Ptr<ExternMacro>>> = rt::zeroed!(__move_backward_impl)
        .call_0(
            range.first,
            range.second,
            __unwrap_iter_2::<_, __unwrap_iter_impl<__wrap_iter<Ptr<Ptr<ExternMacro>>>>, _>(__out_first),
        );
    __in_out_result::<__wrap_iter<Ptr<Ptr<ExternMacro>>>, __wrap_iter<Ptr<Ptr<ExternMacro>>>> {
        __in: __rewrap_range::<_, _, __unwrap_iter_impl<__wrap_iter<Ptr<Ptr<ExternMacro>>>>>(__first, result.__in),
        __out: __rewrap_iter::<_, _, __unwrap_iter_impl<__wrap_iter<Ptr<Ptr<ExternMacro>>>>>(__out_first, result.__out),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_extern_macro_reverse_iterator(
    __first: reverse_iterator<Ptr<Ptr<ExternMacro>>>,
    __last: reverse_iterator<Ptr<Ptr<ExternMacro>>>,
    __out_first: reverse_iterator<__wrap_iter<Ptr<Ptr<ExternMacro>>>>,
) -> InOutResultExternMacro {
    let range: pair<reverse_iterator<Ptr<Ptr<ExternMacro>>>, reverse_iterator<Ptr<Ptr<ExternMacro>>>> =
        __unwrap_range::<
            _,
            reverse_iterator<Ptr<Ptr<ExternMacro>>>,
            UnwrapIterImplFalse<reverse_iterator<Ptr<Ptr<ExternMacro>>>>,
        >(__first, __last);
    let result: InOutResultExternMacro = rt::zeroed!(__move_impl).call::<_, __wrap_iter<Ptr<Ptr<ExternMacro>>>>(
        range.first,
        range.second,
        __unwrap_iter_2::<_, UnwrapIterImplFalse<reverse_iterator<__wrap_iter<Ptr<Ptr<ExternMacro>>>>>, _>(__out_first),
    );
    InOutResultExternMacro {
        __in: __rewrap_range::<_, _, UnwrapIterImplFalse<reverse_iterator<Ptr<Ptr<ExternMacro>>>>>(
            __first,
            result.__in,
        ),
        __out: __rewrap_iter::<_, _, UnwrapIterImplFalse<reverse_iterator<__wrap_iter<Ptr<Ptr<ExternMacro>>>>>>(
            __out_first,
            result.__out,
        ),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_string(
    __first: Ptr<string>,
    __last: Ptr<string>,
    __out_first: Ptr<string>,
) -> __in_out_result<Ptr<string>, Ptr<string>> {
    let range: pair<Ptr<string>, Ptr<string>> = __unwrap_range_2(__first, __last);
    let result: __in_out_result<Ptr<string>, Ptr<string>> =
        rt::zeroed!(__move_impl).call_string_string(range.first, range.second, __unwrap_iter(__out_first));
    __in_out_result::<Ptr<string>, Ptr<string>> {
        __in: __rewrap_range::<_, _, __unwrap_iter_impl<Ptr<string>>>(__first, result.__in),
        __out: __rewrap_iter::<_, _, __unwrap_iter_impl<Ptr<string>>>(__out_first, result.__out),
    }
}

#[inline]
pub unsafe fn __copy_n_declaration(
    __first: __wrap_iter<Ptr<Ptr<Declaration>>>,
    __n: isize,
    __result: Ptr<Ptr<Declaration>>,
) -> __in_out_result<__wrap_iter<Ptr<Ptr<Declaration>>>, Ptr<Ptr<Declaration>>> {
    if __n <= 0 {
        return __in_out_result::<__wrap_iter<Ptr<Ptr<Declaration>>>, Ptr<Ptr<Declaration>>> {
            __in: __first,
            __out: __result,
        };
    }
    __copy_ptr_3::<__wrap_iter<Ptr<Ptr<Declaration>>>, _>(__first, __first.add(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_string(
    __first: reverse_iterator<__wrap_iter<Ptr<string>>>,
    __n: isize,
    __result: Ptr<string>,
) -> __in_out_result<reverse_iterator<__wrap_iter<Ptr<string>>>, Ptr<string>> {
    if __n <= 0 {
        return __in_out_result::<reverse_iterator<__wrap_iter<Ptr<string>>>, Ptr<string>> {
            __in: __first,
            __out: __result,
        };
    }
    __copy_ptr_4::<
        reverse_iterator<__wrap_iter<Ptr<string>>>,
        _,
        _,
        UnwrapIterImplFalse<reverse_iterator<__wrap_iter<Ptr<string>>>>,
    >(__first, __first.add(__n), __result)
}

impl FindGenericClosure<Ptr<Ptr<i8>>, string> {
    #[inline]
    pub unsafe fn call(&self, __val: Ptr<i8>) -> bool { eq_str(self.__value, __val) }
}

impl FindGenericClosure<Ptr<Ptr<i8>>, string_view> {
    #[inline]
    pub unsafe fn call(&self, __val: Ptr<i8>) -> bool { eq(*self.__value, string_view::from_value_i8(__val)) }
}

#[inline]
pub unsafe fn __find_if_expression_key_closure(
    mut __first: __wrap_iter<Ptr<i8>>,
    mut __last: __wrap_iter<Ptr<i8>>,
    __pred: Ptr<ExpressionKeyClosure>,
    __proj: __identity,
) -> __wrap_iter<Ptr<i8>> {
    __assume_valid_range_wrap_iter(__first.p(), __last.p());
    while !eq_wrap_iter(__first, __last) {
        if __invoke_expression_key_closure(__pred, *__invoke_identity::<i8>(__proj, __first.deref())) {
            break;
        }
        __first.inc();
    }
    __first
}

#[inline]
pub unsafe fn __find_if_contains_upper_case_closure(
    mut __first: __wrap_iter<Ptr<i8>>,
    mut __last: __wrap_iter<Ptr<i8>>,
    __pred: Ptr<ContainsUpperCaseClosure>,
    __proj: __identity,
) -> __wrap_iter<Ptr<i8>> {
    __assume_valid_range_wrap_iter(__first.p(), __last.p());
    while !eq_wrap_iter(__first, __last) {
        if __invoke_contains_upper_case_closure(__pred, *__invoke_identity::<i8>(__proj, __first.deref())) != 0 {
            break;
        }
        __first.inc();
    }
    __first
}

impl __invert<Ptr<NameOverloadsClosure>> {
    #[inline]
    pub unsafe fn call(&self, __x: Ptr<ExternMacro>, __y: Ptr<ExternMacro>) -> bool { self.__p.call(__y, __x) }
}

pub unsafe fn __half_inplace_merge(
    mut __first1: Ptr<Ptr<ExternMacro>>,
    __last1: Ptr<Ptr<ExternMacro>>,
    __first2: __wrap_iter<Ptr<Ptr<ExternMacro>>>,
    __last2: __wrap_iter<Ptr<Ptr<ExternMacro>>>,
    __result: __wrap_iter<Ptr<Ptr<ExternMacro>>>,
    __comp: Ptr<NameOverloadsClosure>,
) {
    while __first1 != __last1 {
        if eq_wrap_iter(__first2, __last2) {
            algorithm::__move(__first1, __last1, __result);
            return;
        }
        if __comp.call(*__first2.deref(), *__first1) {
            *__result.deref().m() = *IterOpsClassicAlgPolicy::__iter_move_2(__first2);
            __first2.inc();
        } else {
            *__result.deref().m() = *IterOpsClassicAlgPolicy::__iter_move(__first1);
            __first1 = __first1.add(1);
        }
        __result.inc();
    }
    // __first2 through __last2 are already in the right spot.
}

pub unsafe fn __half_inplace_merge_invert(
    __first1: reverse_iterator<Ptr<Ptr<ExternMacro>>>,
    __last1: reverse_iterator<Ptr<Ptr<ExternMacro>>>,
    __first2: reverse_iterator<__wrap_iter<Ptr<Ptr<ExternMacro>>>>,
    __last2: reverse_iterator<__wrap_iter<Ptr<Ptr<ExternMacro>>>>,
    __result: reverse_iterator<__wrap_iter<Ptr<Ptr<ExternMacro>>>>,
    __comp: Ptr<__invert<Ptr<NameOverloadsClosure>>>,
) {
    while ne(__first1, __last1) {
        if eq_reverse_iterator(__first2, __last2) {
            algorithm::__move(__first1, __last1, __result);
            return;
        }
        if __comp.call(*__first2.deref(), *__first1.deref()) {
            *__result.deref().m() = *IterOpsClassicAlgPolicy::__iter_move_reverse_iterator_ref(__first2);
            __first2.inc();
        } else {
            *__result.deref().m() = *IterOpsClassicAlgPolicy::__iter_move_reverse_iterator_ref(__first1);
            __first1.inc();
        }
        __result.inc();
    }
    // __first2 through __last2 are already in the right spot.
}

pub unsafe fn __buffered_inplace_merge(
    __first: __wrap_iter<Ptr<Ptr<ExternMacro>>>,
    __middle: __wrap_iter<Ptr<Ptr<ExternMacro>>>,
    __last: __wrap_iter<Ptr<Ptr<ExternMacro>>>,
    __comp: Ptr<NameOverloadsClosure>,
    __len1: isize,
    __len2: isize,
    __buff: Ptr<Ptr<ExternMacro>>,
) {
    let mut d: __destruct_n = __destruct_n::new(0);
    let _h2 = rt::scoped(unique_ptr_2::with_ptr(__buff, d.p()));
    if __len1 <= __len2 {
        let mut p = __buff;
        let i = __first;
        while !eq_wrap_iter(i, __middle) {
            __construct_at_with_arg_4::<_, Ptr<ExternMacro>, _>(p, *IterOpsClassicAlgPolicy::__iter_move_2(i));
            i.inc();
            p = p.add(1);
        }
        __half_inplace_merge(__buff, p, __middle, __last, __first, __comp);
    } else {
        let mut p = __buff;
        let i = __middle;
        while !eq_wrap_iter(i, __last) {
            __construct_at_with_arg_4::<_, Ptr<ExternMacro>, _>(p, *IterOpsClassicAlgPolicy::__iter_move_2(i));
            i.inc();
            p = p.add(1);
        }
        __half_inplace_merge_invert(
            reverse_iterator::new(p),
            reverse_iterator::new(__buff),
            reverse_iterator::new(__middle),
            reverse_iterator::new(__first),
            reverse_iterator::new(__last),
            Ptr::to(&mut __invert::new(__comp)),
        );
    }
}

pub unsafe fn __inplace_merge(
    mut __first: __wrap_iter<Ptr<Ptr<ExternMacro>>>,
    mut __middle: __wrap_iter<Ptr<Ptr<ExternMacro>>>,
    mut __last: __wrap_iter<Ptr<Ptr<ExternMacro>>>,
    __comp: Ptr<NameOverloadsClosure>,
    mut __len1: isize,
    mut __len2: isize,
    __buff: Ptr<Ptr<ExternMacro>>,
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
        let mut m1: __wrap_iter<Ptr<Ptr<ExternMacro>>>; // "median" of [__first, __middle)
        let mut m2: __wrap_iter<Ptr<Ptr<ExternMacro>>>; // "median" of [__middle, __last)
        let len11: isize; // distance(__first, __m1)
        let len21: isize; // distance(__middle, __m2)
        if __len1 < __len2 {
            // __len >= 1, __len2 >= 2
            len21 = __len2 / 2;
            m2 = __middle;
            IterOpsClassicAlgPolicy::advance(m2.p(), len21);
            m1 = __upper_bound(__first, __middle, m2.deref(), __comp, Ptr::to(&mut rt::zeroed!(__identity)));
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
            m2 = lower_bound(__middle, __last, m1.deref(), *__comp);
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
pub unsafe fn __lower_bound_bisecting(
    mut __first: __wrap_iter<Ptr<Ptr<ExternMacro>>>,
    __value: Ptr<Ptr<ExternMacro>>,
    mut __len: isize,
    __comp: Ptr<NameOverloadsClosure>,
    __proj: Ptr<__identity>,
) -> __wrap_iter<Ptr<Ptr<ExternMacro>>> {
    while __len != 0 {
        let l2: isize = __half_positive(__len);
        let mut m = __first;
        IterOpsClassicAlgPolicy::advance(m.p(), l2);
        if __invoke_name_overloads_closure(__comp, *__invoke_identity::<Ptr<ExternMacro>>(*__proj, m.deref()), *__value)
        {
            __first = *m.inc();
            __len = __len.wrapping_sub(l2.wrapping_add(1));
        } else {
            __len = l2;
        }
    }
    __first
}

#[inline]
pub unsafe fn __lower_bound(
    __first: __wrap_iter<Ptr<Ptr<ExternMacro>>>,
    __last: __wrap_iter<Ptr<Ptr<ExternMacro>>>,
    __value: Ptr<Ptr<ExternMacro>>,
    __comp: Ptr<NameOverloadsClosure>,
    __proj: Ptr<__identity>,
) -> __wrap_iter<Ptr<Ptr<ExternMacro>>> {
    let dist: isize = IterOpsClassicAlgPolicy::distance(__first, __last);
    __lower_bound_bisecting(__first, __value, dist, __comp, __proj)
}

#[inline]
pub unsafe fn lower_bound(
    __first: __wrap_iter<Ptr<Ptr<ExternMacro>>>,
    __last: __wrap_iter<Ptr<Ptr<ExternMacro>>>,
    __value: Ptr<Ptr<ExternMacro>>,
    mut __comp: NameOverloadsClosure,
) -> __wrap_iter<Ptr<Ptr<ExternMacro>>> {
    let mut proj: __identity = rt::zeroed!(__identity);
    __lower_bound(__first, __last, __value, __comp.p(), proj.p())
}

#[inline]
pub unsafe fn __move(
    __first: Ptr<string>,
    __last: Ptr<string>,
    __result: Ptr<string>,
) -> __in_out_result<Ptr<string>, Ptr<string>> {
    __copy_move_unwrap_iters_string(__first, __last, __result)
}

#[inline]
pub unsafe fn move_(__first: Ptr<string>, __last: Ptr<string>, __result: Ptr<string>) -> Ptr<string> {
    __move(__first, __last, __result).__out
}

impl __move_backward_impl {
    #[inline]
    pub unsafe fn call_string(
        self,
        __first: Ptr<string>,
        __last: Ptr<string>,
        mut __result: Ptr<string>,
    ) -> __in_out_result<Ptr<string>, Ptr<string>> {
        let mut last_iter: Ptr<string> = IterOpsClassicAlgPolicy::next(__first, __last);
        let original_last_iter = last_iter;
        while __first != last_iter {
            let a = IterOpsClassicAlgPolicy::__iter_move::<string>({
                last_iter = last_iter.sub(1);
                last_iter
            });
            ({
                __result = __result.sub(1);
                __result
            })
            .assign_move(a);
        }
        __in_out_result::<Ptr<string>, Ptr<string>> { __in: original_last_iter, __out: __result }
    }

    #[inline]
    pub unsafe fn call_field(
        self,
        __first: Ptr<Field>,
        __last: Ptr<Field>,
        mut __result: Ptr<Field>,
    ) -> __in_out_result<Ptr<Field>, Ptr<Field>> {
        let mut last_iter: Ptr<Field> = IterOpsClassicAlgPolicy::next(__first, __last);
        let original_last_iter = last_iter;
        while __first != last_iter {
            let a = IterOpsClassicAlgPolicy::__iter_move::<Field>({
                last_iter = last_iter.sub(1);
                last_iter
            });
            ({
                __result = __result.sub(1);
                __result
            })
            .assign_move(a);
        }
        __in_out_result::<Ptr<Field>, Ptr<Field>> { __in: original_last_iter, __out: __result }
    }

    #[inline]
    pub unsafe fn call_instruction(
        self,
        __first: Ptr<Instruction>,
        __last: Ptr<Instruction>,
        mut __result: Ptr<Instruction>,
    ) -> __in_out_result<Ptr<Instruction>, Ptr<Instruction>> {
        let mut last_iter: Ptr<Instruction> = IterOpsClassicAlgPolicy::next(__first, __last);
        let original_last_iter = last_iter;
        while __first != last_iter {
            let a = IterOpsClassicAlgPolicy::__iter_move::<Instruction>({
                last_iter = last_iter.sub(1);
                last_iter
            });
            ({
                __result = __result.sub(1);
                __result
            })
            .assign(a);
        }
        __in_out_result::<Ptr<Instruction>, Ptr<Instruction>> { __in: original_last_iter, __out: __result }
    }

    #[inline]
    pub unsafe fn call_type_checker(
        self,
        __first: Ptr<TypeChecker>,
        __last: Ptr<TypeChecker>,
        mut __result: Ptr<TypeChecker>,
    ) -> __in_out_result<Ptr<TypeChecker>, Ptr<TypeChecker>> {
        let mut last_iter: Ptr<TypeChecker> = IterOpsClassicAlgPolicy::next(__first, __last);
        let original_last_iter = last_iter;
        while __first != last_iter {
            let a = IterOpsClassicAlgPolicy::__iter_move::<TypeChecker>({
                last_iter = last_iter.sub(1);
                last_iter
            });
            ({
                __result = __result.sub(1);
                __result
            })
            .assign_move(a);
        }
        __in_out_result::<Ptr<TypeChecker>, Ptr<TypeChecker>> { __in: original_last_iter, __out: __result }
    }

    #[inline]
    pub unsafe fn call_visit_result(
        self,
        __first: Ptr<VisitResult>,
        __last: Ptr<VisitResult>,
        mut __result: Ptr<VisitResult>,
    ) -> __in_out_result<Ptr<VisitResult>, Ptr<VisitResult>> {
        let mut last_iter: Ptr<VisitResult> = IterOpsClassicAlgPolicy::next(__first, __last);
        let original_last_iter = last_iter;
        while __first != last_iter {
            let a = IterOpsClassicAlgPolicy::__iter_move::<VisitResult>({
                last_iter = last_iter.sub(1);
                last_iter
            });
            ({
                __result = __result.sub(1);
                __result
            })
            .assign_move(a);
        }
        __in_out_result::<Ptr<VisitResult>, Ptr<VisitResult>> { __in: original_last_iter, __out: __result }
    }
}

#[inline]
pub unsafe fn __partial_sort_impl(
    __first: Ptr<string>,
    __middle: Ptr<string>,
    __last: Ptr<string>,
    __comp: Ptr<LessVoid>,
) -> Ptr<string> {
    if __first == __middle {
        return IterOpsClassicAlgPolicy::next(__middle, __last);
    }
    __make_heap(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if __comp.call_string(i, __first) {
            IterOpsClassicAlgPolicy::iter_swap(i, __first);
            __sift_down(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __sort_heap(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __pop_heap_string(__first: Ptr<string>, mut __last: Ptr<string>, __comp: Ptr<LessVoid>, __len: isize) {
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr() as *mut i8));
    let comp_ref = __comp;
    if __len > 1 {
        rt::scoped!(string, top = string::new_move(IterOpsClassicAlgPolicy::__iter_move(__first))); // create a hole at __first
        let mut hole: Ptr<string> = __floyd_sift_down(__first, comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            hole.assign_move(top.p());
        } else {
            hole.assign_move(IterOpsClassicAlgPolicy::__iter_move(__last));
            hole = hole.add(1);
            __last.assign_move(top.p());
            __sift_up(__first, hole, comp_ref, rt::ptr_diff(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_object_slot_kind(
    __first: Ptr<ObjectSlotKind>,
    mut __last: Ptr<ObjectSlotKind>,
    __comp: Ptr<LessVoid>,
    __len: isize,
) {
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr() as *mut i8));
    let comp_ref = __comp;
    if __len > 1 {
        let top = *IterOpsClassicAlgPolicy::__iter_move(__first); // create a hole at __first
        let mut hole: Ptr<ObjectSlotKind> = __floyd_sift_down_void_ptr(__first, comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            *hole.m() = top;
        } else {
            *hole.m() = *IterOpsClassicAlgPolicy::__iter_move(__last);
            hole = hole.add(1);
            *__last.m() = top;
            __sift_up_void_ptr(__first, hole, comp_ref, rt::ptr_diff(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __sift_up(__first: Ptr<string>, mut __last: Ptr<string>, __comp: Ptr<LessVoid>, mut __len: isize) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = __first.offset(__len);
        let ptr_2 = ptr;
        __last = __last.sub(1);
        let a = __last;
        if __comp.call_string(ptr_2, a) {
            rt::scoped!(string, t = string::new_move(IterOpsClassicAlgPolicy::__iter_move(__last)));
            loop {
                __last.assign_move(IterOpsClassicAlgPolicy::__iter_move(ptr));
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.offset(__len);
                if !__comp.call_string(ptr, t.p()) {
                    break;
                }
            }
            __last.assign_move(t.p());
        }
    }
}

#[inline]
pub unsafe fn remove_if(
    mut __first: __wrap_iter<Ptr<Ptr<Block>>>,
    __last: __wrap_iter<Ptr<Ptr<Block>>>,
    mut __pred: OptimizeCfgClosure,
) -> __wrap_iter<Ptr<Ptr<Block>>> {
    __first = find_if_ref::<_, _, *mut Block>(__first, __last, __pred.p());
    if !eq_wrap_iter(__first, __last) {
        let i = __first;
        while !{
            let p = i.inc();
            eq_wrap_iter(*p, __last)
        } {
            if !__pred.call(*i.deref()) {
                *__first.deref().m() = *i.deref();
                __first.inc();
            }
        }
    }
    __first
}

#[inline]
pub unsafe fn replace_if(
    __first: __wrap_iter<Ptr<i8>>,
    __last: __wrap_iter<Ptr<i8>>,
    __pred: FormatAssertSourceClosure_2,
    __new_value: Ptr<i8>,
) {
    while !eq_wrap_iter(__first, __last) {
        if __pred.call(*__first.deref() as u8) != 0 {
            *__first.deref().m() = *__new_value;
        }
        __first.inc();
    }
}

#[inline]
pub unsafe fn __rotate_left(
    __first: __wrap_iter<Ptr<Ptr<ExternMacro>>>,
    __last: __wrap_iter<Ptr<Ptr<ExternMacro>>>,
) -> __wrap_iter<Ptr<Ptr<ExternMacro>>> {
    let tmp = *IterOpsClassicAlgPolicy::__iter_move_2(__first);
    let lm1 = algorithm::__move::<__wrap_iter<Ptr<Ptr<ExternMacro>>>, _>(
        IterOpsClassicAlgPolicy::next_mut(__first, 1),
        __last,
        __first,
    )
    .__out;
    *lm1.deref().m() = tmp;
    lm1
}

#[inline]
pub unsafe fn __rotate_right(
    __first: __wrap_iter<Ptr<Ptr<ExternMacro>>>,
    __last: __wrap_iter<Ptr<Ptr<ExternMacro>>>,
) -> __wrap_iter<Ptr<Ptr<ExternMacro>>> {
    let lm1: __wrap_iter<Ptr<Ptr<ExternMacro>>> = IterOpsClassicAlgPolicy::prev(__last, 1);
    let tmp = *IterOpsClassicAlgPolicy::__iter_move_2(lm1);
    let fp1 = __move_backward(__first, lm1, __last).__out;
    *__first.deref().m() = tmp;
    fp1
}

#[inline]
pub unsafe fn __rotate_random_access(
    __first: __wrap_iter<Ptr<Ptr<ExternMacro>>>,
    __middle: __wrap_iter<Ptr<Ptr<ExternMacro>>>,
    __sent: __wrap_iter<Ptr<Ptr<ExternMacro>>>,
) -> __wrap_iter<Ptr<Ptr<ExternMacro>>> {
    let mut left: isize = IterOpsClassicAlgPolicy::distance(__first, __middle);
    let mut right: isize = IterOpsClassicAlgPolicy::distance(__middle, __sent);
    let last: __wrap_iter<Ptr<Ptr<ExternMacro>>> = __first.add(right);
    let mut min_len = left.min(right);
    while min_len > 0 {
        if left <= right {
            loop {
                __swap_ranges(__first, __first.add(left), __first.add(left));
                __first.add_assign(left);
                right = right.wrapping_sub(left);
                if left > right {
                    break;
                }
            }
            min_len = right;
        } else {
            loop {
                __swap_ranges::<Ptr<ExternMacro>>(
                    __first.add(left.wrapping_sub(right)),
                    __first.add(left),
                    __first.add(left),
                );
                left = left.wrapping_sub(right);
                if left <= right {
                    break;
                }
            }
            min_len = left;
        }
    }
    last
}

#[inline]
pub unsafe fn __rotate_impl(
    __first: __wrap_iter<Ptr<Ptr<ExternMacro>>>,
    __middle: __wrap_iter<Ptr<Ptr<ExternMacro>>>,
    __last: __wrap_iter<Ptr<Ptr<ExternMacro>>>,
    p4: random_access_iterator_tag,
) -> __wrap_iter<Ptr<Ptr<ExternMacro>>> {
    if eq_wrap_iter(IterOpsClassicAlgPolicy::next_mut(__first, 1), __middle) {
        return __rotate_left(__first, __last);
    }
    if eq_wrap_iter(IterOpsClassicAlgPolicy::next_mut(__middle, 1), __last) {
        return __rotate_right(__first, __last);
    }
    __rotate_random_access(__first, __middle, __last)
}

#[inline]
pub unsafe fn __rotate(
    __first: __wrap_iter<Ptr<Ptr<ExternMacro>>>,
    __middle: __wrap_iter<Ptr<Ptr<ExternMacro>>>,
    __last: __wrap_iter<Ptr<Ptr<ExternMacro>>>,
) -> pair<__wrap_iter<Ptr<Ptr<ExternMacro>>>, __wrap_iter<Ptr<Ptr<ExternMacro>>>> {
    let last_iter: __wrap_iter<Ptr<Ptr<ExternMacro>>> = IterOpsClassicAlgPolicy::next(__middle, __last);
    if eq_wrap_iter(__first, __middle) {
        return pair::with_u1(last_iter, last_iter);
    }
    if eq_wrap_iter(__middle, __last) {
        return pair::with_u1(__first, last_iter);
    }
    let result: __wrap_iter<Ptr<Ptr<ExternMacro>>> =
        __rotate_impl(__first, __middle, last_iter, rt::zeroed!(random_access_iterator_tag));
    pair::with_u1(result, last_iter)
}

#[inline]
pub unsafe fn __sift_down(__first: Ptr<string>, __comp: Ptr<LessVoid>, __len: isize, mut __start: isize) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len && __comp.call_string(__first.offset(child), __first.offset(child.wrapping_add(1)))
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if __comp.call_string(__first.offset(child), __first.offset(__start)) {
        // we are, __start is larger than its largest child
        return;
    }
    rt::scoped!(string, top = string::new_move(IterOpsClassicAlgPolicy::__iter_move(__first.offset(__start))));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        __first.offset(__start).assign_move(IterOpsClassicAlgPolicy::__iter_move(__first.offset(child)));
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && __comp.call_string(__first.offset(child), __first.offset(child.wrapping_add(1)))
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        // check if we are in heap-order
        if __comp.call_string(__first.offset(child), top.p()) {
            break;
        }
    }
    __first.offset(__start).assign_move(top.p());
}

#[inline]
pub unsafe fn __floyd_sift_down(__first: Ptr<string>, __comp: Ptr<LessVoid>, __len: isize) -> Ptr<string> {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: isize = 0;
    loop {
        child_i = child_i.offset(child.wrapping_add(1));
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len && __comp.call_string(child_i, child_i.add(1)) {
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

/// x <= y && y <= z
#[inline]
pub unsafe fn __sort3(__x: Ptr<string>, __y: Ptr<string>, __z: Ptr<string>, __c: Ptr<LessVoid>) -> bool {
    // if x <= y
    if !__c.call_string(__y, __x) {
        // if y <= z
        if !__c.call_string(__z, __y) {
            // x <= y && y <= z
            // x <= y && y > z
            return false;
        }
        IterOpsClassicAlgPolicy::iter_swap(__y, __z); // x <= z && y < z
        // if x > y
        if __c.call_string(__y, __x) {
            IterOpsClassicAlgPolicy::iter_swap(__x, __y); // x < y && y <= z
        }
        // x <= y && y < z
        return true;
    }
    // x > y, if y > z
    if __c.call_string(__z, __y) {
        IterOpsClassicAlgPolicy::iter_swap(__x, __z); // x < y && y < z
        return true;
    }
    IterOpsClassicAlgPolicy::iter_swap(__x, __y); // x > y && y <= z
    // x < y && x <= z
    // if y > z
    if __c.call_string(__z, __y) {
        IterOpsClassicAlgPolicy::iter_swap(__y, __z); // x <= y && y < z
    }
    true
}

#[inline]
pub unsafe fn __sort4(__x1: Ptr<string>, __x2: Ptr<string>, __x3: Ptr<string>, __x4: Ptr<string>, __c: Ptr<LessVoid>) {
    __sort3(__x1, __x2, __x3, __c);
    if __c.call_string(__x4, __x3) {
        IterOpsClassicAlgPolicy::iter_swap(__x3, __x4);
        if __c.call_string(__x3, __x2) {
            IterOpsClassicAlgPolicy::iter_swap(__x2, __x3);
            if __c.call_string(__x2, __x1) {
                IterOpsClassicAlgPolicy::iter_swap(__x1, __x2);
            }
        }
    }
}

#[inline]
pub unsafe fn __sort5(
    __x1: Ptr<string>,
    __x2: Ptr<string>,
    __x3: Ptr<string>,
    __x4: Ptr<string>,
    __x5: Ptr<string>,
    __comp: Ptr<LessVoid>,
) {
    __sort4(__x1, __x2, __x3, __x4, __comp);
    if __comp.call_string(__x5, __x4) {
        IterOpsClassicAlgPolicy::iter_swap(__x4, __x5);
        if __comp.call_string(__x4, __x3) {
            IterOpsClassicAlgPolicy::iter_swap(__x3, __x4);
            if __comp.call_string(__x3, __x2) {
                IterOpsClassicAlgPolicy::iter_swap(__x2, __x3);
                if __comp.call_string(__x2, __x1) {
                    IterOpsClassicAlgPolicy::iter_swap(__x1, __x2);
                }
            }
        }
    }
}

/// Sort the iterator range [__first, __last) using the comparator __comp using
/// the insertion sort algorithm.
pub unsafe fn __insertion_sort_name_overloads_closure(
    __first: __wrap_iter<Ptr<Ptr<ExternMacro>>>,
    __last: __wrap_iter<Ptr<Ptr<ExternMacro>>>,
    __comp: Ptr<NameOverloadsClosure>,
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
            let t = *IterOpsClassicAlgPolicy::__iter_move_2(i);
            let k = j;
            j = i;
            loop {
                *j.deref().m() = *IterOpsClassicAlgPolicy::__iter_move_2(k);
                j = k;
                if !(!eq_wrap_iter(j, __first) && __comp.call(t, *(*k.dec()).deref())) {
                    break;
                }
            }
            *j.deref().m() = t;
        }
        i.inc();
    }
}

pub unsafe fn __insertion_sort_void(__first: Ptr<string>, __last: Ptr<string>, __comp: Ptr<LessVoid>) {
    if __first == __last {
        return;
    }
    let mut i = __first;
    i = i.add(1);
    while i != __last {
        let mut j = i;
        j = j.sub(1);
        if __comp.call_string(i, j) {
            rt::scoped!(string, t = string::new_move(IterOpsClassicAlgPolicy::__iter_move(i)));
            let mut k = j;
            j = i;
            loop {
                j.assign_move(IterOpsClassicAlgPolicy::__iter_move(k));
                j = k;
                if !(j != __first && {
                    k = k.sub(1);
                    let a = k;
                    __comp.call_string(t.p(), a)
                }) {
                    break;
                }
            }
            j.assign_move(t.p());
        }
        i = i.add(1);
    }
}

/// Sort the iterator range [__first, __last) using the comparator __comp using
/// the insertion sort algorithm.  Insertion sort has two loops, outer and inner.
/// The implementation below has no bounds check (unguarded) for the inner loop.
/// Assumes that there is an element in the position (__first - 1) and that each
/// element in the input range is greater or equal to the element at __first - 1.
pub unsafe fn __insertion_sort_unguarded(__first: Ptr<string>, __last: Ptr<string>, __comp: Ptr<LessVoid>) {
    if __first == __last {
        return;
    }
    let leftmost = __first.sub(1);
    let mut i = __first.add(1);
    while i != __last {
        let mut j = i.sub(1);
        if __comp.call_string(i, j) {
            rt::scoped!(string, t = string::new_move(IterOpsClassicAlgPolicy::__iter_move(i)));
            let mut k = j;
            j = i;
            loop {
                j.assign_move(IterOpsClassicAlgPolicy::__iter_move(k));
                j = k;
                rt::check!(k != leftmost, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:293: libc++ Hardening assertion __k != __leftmost failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
                k = k.sub(1);
                let a = k;
                if !__comp.call_string(t.p(), a) {
                    break;
                }
            } // No need for bounds check due to the assumption stated above.
            j.assign_move(t.p());
        }
        i = i.add(1);
    }
}

pub unsafe fn __insertion_sort_incomplete(
    __first: Ptr<string>,
    mut __last: Ptr<string>,
    __comp: Ptr<LessVoid>,
) -> bool {
    match rt::ptr_diff(__last, __first) {
        0 | 1 => return true,
        2 => {
            __last = __last.sub(1);
            let a = __last;
            if __comp.call_string(a, __first) {
                IterOpsClassicAlgPolicy::iter_swap(__first, __last);
            }
            return true;
        }
        3 => {
            __sort3(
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
            __sort4(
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
            __sort5(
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
    __sort3(__first, __first.add(1), j, __comp);
    let limit: u32 = 8;
    let mut count: u32 = 0;
    let mut i = j.add(1);
    while i != __last {
        if __comp.call_string(i, j) {
            rt::scoped!(string, t = string::new_move(IterOpsClassicAlgPolicy::__iter_move(i)));
            let mut k = j;
            j = i;
            loop {
                j.assign_move(IterOpsClassicAlgPolicy::__iter_move(k));
                j = k;
                if !(j != __first && {
                    k = k.sub(1);
                    let a = k;
                    __comp.call_string(t.p(), a)
                }) {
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

/// Partition [__first, __last) using the comparator __comp.  *__first has the
/// chosen pivot.  Elements that are equivalent are kept to the right of the
/// pivot.  Returns the iterator for the pivot and a bool value which is true if
/// the provided range is already sorted, false otherwise.  We assume that the
/// length of the range is at least three elements.
pub unsafe fn __partition_with_equals_on_right(
    mut __first: Ptr<string>,
    mut __last: Ptr<string>,
    __comp: Ptr<LessVoid>,
) -> pair<Ptr<string>, bool> {
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    rt::scoped!(string, pivot = string::new_move(IterOpsClassicAlgPolicy::__iter_move(__first)));
    // Find the first element greater or equal to the pivot.  It will be always
    // guarded because __introsort will do the median-of-three before calling
    // this.
    loop {
        __first = __first.add(1);
        rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:603: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
        if !__comp.call_string(__first, pivot.p()) {
            break;
        }
    }
    // Find the last element less than the pivot.
    if begin == __first.sub(1) {
        while __first < __last
            && !{
                __last = __last.sub(1);
                let a = __last;
                __comp.call_string(a, pivot.p())
            }
        {}
    } else {
        // Guarded.
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:615: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if __comp.call_string(__last, pivot.p()) {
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
            if !__comp.call_string(__first, pivot.p()) {
                break;
            }
        }
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:638: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if __comp.call_string(__last, pivot.p()) {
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
    make_pair::<Ptr<Ptr<string>>, Ptr<bool>, _, _, _, _>(pivot_pos, already_partitioned)
}

/// Similar to the above function.  Elements equivalent to the pivot are put to
/// the left of the pivot.  Returns the iterator to the pivot element.
pub unsafe fn __partition_with_equals_on_left(
    mut __first: Ptr<string>,
    mut __last: Ptr<string>,
    __comp: Ptr<LessVoid>,
) -> Ptr<string> {
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    rt::scoped!(string, pivot = string::new_move(IterOpsClassicAlgPolicy::__iter_move(__first)));
    if __comp.call_string(pivot.p(), __last.sub(1)) {
        // Guarded.
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:669: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            if __comp.call_string(pivot.p(), __first) {
                break;
            }
        }
    } else {
        while {
            __first = __first.add(1);
            __first
        } < __last
            && !__comp.call_string(pivot.p(), __first)
        {}
    }
    if __first < __last {
        // It will be always guarded because __introsort will do the
        // median-of-three before calling this.
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:682: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if !__comp.call_string(pivot.p(), __last) {
                break;
            }
        }
    }
    while __first < __last {
        IterOpsClassicAlgPolicy::iter_swap(__first, __last);
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:692: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            if __comp.call_string(pivot.p(), __first) {
                break;
            }
        }
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:697: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr() as *mut i8));
            __last = __last.sub(1);
            if !__comp.call_string(pivot.p(), __last) {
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

/// The main sorting function.  Implements introsort combined with other ideas:
///  - option of using block quick sort for partitioning,
///  - guarded and unguarded insertion sort for small lengths,
///  - Tuckey's ninther technique for computing the pivot,
///  - check on whether partition was not required.
/// The implementation is partly based on Orson Peters' pattern-defeating
/// quicksort, published at: <https://github.com/orlp/pdqsort>.
pub unsafe fn __introsort_string(
    mut __first: Ptr<string>,
    mut __last: Ptr<string>,
    __comp: Ptr<LessVoid>,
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
                let a = __last;
                if __comp.call_string(a, __first) {
                    IterOpsClassicAlgPolicy::iter_swap(__first, __last);
                }
                return;
            }
            3 => {
                __sort3(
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
                __sort4(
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
                __sort5(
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
                __insertion_sort_void(__first, __last, __comp);
            } else {
                __insertion_sort_unguarded(__first, __last, __comp);
            }
            return;
        }
        if __depth == 0 {
            // Fallback to heap sort as Introsort suggests.
            __partial_sort_void(__first, __last, __last, __comp);
            return;
        }
        __depth = __depth.wrapping_sub(1);
        let half_len = len / 2;
        // Use Tuckey's ninther technique or median of 3 for pivot selection
        // depending on the length of the range being sorted.
        if len > ninther_threshold {
            __sort3(__first, __first.offset(half_len), __last.sub(1), __comp);
            __sort3(__first.add(1), __first.offset(half_len - 1), __last.sub(2), __comp);
            __sort3(__first.add(2), __first.offset(half_len + 1), __last.sub(3), __comp);
            __sort3(__first.offset(half_len - 1), __first.offset(half_len), __first.offset(half_len + 1), __comp);
            IterOpsClassicAlgPolicy::iter_swap(__first, __first.offset(half_len));
        } else {
            __sort3(__first.offset(half_len), __first, __last.sub(1), __comp);
        }
        // The elements to the left of the current iterator range are already
        // sorted.  If the current iterator range to be sorted is not the
        // leftmost part of the entire iterator range and the pivot is same as
        // the highest element in the range to the left, then we know that all
        // the elements in the range [first, pivot] would be equal to the pivot,
        // assuming the equal elements are put on the left side when
        // partitioned.  This also means that we do not need to sort the left
        // side of the partition.
        if !__leftmost && !__comp.call_string(__first.sub(1), __first) {
            __first = __partition_with_equals_on_left(__first, __last, __comp);
            continue;
        }
        // Use bitset partition only if asked for.
        let ret_: pair<Ptr<string>, bool> = __partition_with_equals_on_right(__first, __last, __comp);
        let mut i = ret_.first;
        // [__first, __i) < *__i and *__i <= [__i+1, __last)
        // If we were given a perfect partition, see if insertion sort is quick...
        if ret_.second {
            let fs: bool = __insertion_sort_incomplete(__first, i, __comp);
            if __insertion_sort_incomplete(i.add(1), __last, __comp) {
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

pub unsafe fn __introsort_object_slot_kind(
    mut __first: Ptr<ObjectSlotKind>,
    mut __last: Ptr<ObjectSlotKind>,
    __comp: Ptr<LessVoid>,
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
                let p = __last;
                let p_2 = __first;
                if __comp.call_object_slot_kind(*p, *p_2) {
                    IterOpsClassicAlgPolicy::iter_swap(__first, __last);
                }
                return;
            }
            3 => {
                __sort3_2(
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
                algorithm::__sort4(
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
                algorithm::__sort5(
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
                __insertion_sort(__first, __last, __comp);
            } else {
                algorithm::__insertion_sort_unguarded(__first, __last, __comp);
            }
            return;
        }
        if __depth == 0 {
            // Fallback to heap sort as Introsort suggests.
            __partial_sort_void(__first, __last, __last, __comp);
            return;
        }
        __depth = __depth.wrapping_sub(1);
        let half_len = len / 2;
        // Use Tuckey's ninther technique or median of 3 for pivot selection
        // depending on the length of the range being sorted.
        if len > ninther_threshold {
            __sort3_2(__first, __first.offset(half_len), __last.sub(1), __comp);
            __sort3_2(__first.add(1), __first.offset(half_len - 1), __last.sub(2), __comp);
            __sort3_2(__first.add(2), __first.offset(half_len + 1), __last.sub(3), __comp);
            __sort3_2(__first.offset(half_len - 1), __first.offset(half_len), __first.offset(half_len + 1), __comp);
            IterOpsClassicAlgPolicy::iter_swap(__first, __first.offset(half_len));
        } else {
            __sort3_2(__first.offset(half_len), __first, __last.sub(1), __comp);
        }
        // The elements to the left of the current iterator range are already
        // sorted.  If the current iterator range to be sorted is not the
        // leftmost part of the entire iterator range and the pivot is same as
        // the highest element in the range to the left, then we know that all
        // the elements in the range [first, pivot] would be equal to the pivot,
        // assuming the equal elements are put on the left side when
        // partitioned.  This also means that we do not need to sort the left
        // side of the partition.
        if !__leftmost && !__comp.call_object_slot_kind(*__first.sub(1), *__first) {
            __first = algorithm::__partition_with_equals_on_left(__first, __last, __comp);
            continue;
        }
        // Use bitset partition only if asked for.
        let ret_: pair<Ptr<ObjectSlotKind>, bool> =
            algorithm::__partition_with_equals_on_right(__first, __last, __comp);
        let mut i = ret_.first;
        // [__first, __i) < *__i and *__i <= [__i+1, __last)
        // If we were given a perfect partition, see if insertion sort is quick...
        if ret_.second {
            let fs: bool = algorithm::__insertion_sort_incomplete(__first, i, __comp);
            if algorithm::__insertion_sort_incomplete(i.add(1), __last, __comp) {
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
        __introsort_object_slot_kind(__first, i, __comp, __depth, __leftmost);
        __leftmost = false;
        i = i.add(1);
        __first = i;
    }
}

#[inline]
pub unsafe fn __sort_dispatch(__first: Ptr<string>, __last: Ptr<string>, __comp: Ptr<LessVoid>) {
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

#[inline]
pub unsafe fn __sort_impl(__first: __wrap_iter<Ptr<string>>, __last: __wrap_iter<Ptr<string>>, __comp: Ptr<LessVoid>) {
    __sort_dispatch(
        __unwrap_iter_2::<_, __unwrap_iter_impl<__wrap_iter<Ptr<string>>>, _>(__first),
        __unwrap_iter_2::<_, __unwrap_iter_impl<__wrap_iter<Ptr<string>>>, _>(__last),
        __comp,
    );
}

#[inline]
pub unsafe fn sort_with_comp(
    __first: __wrap_iter<Ptr<string>>,
    __last: __wrap_iter<Ptr<string>>,
    mut __comp: LessVoid,
) {
    __sort_impl(__first, __last, __comp.p());
}

#[inline]
pub unsafe fn sort(__first: __wrap_iter<Ptr<string>>, __last: __wrap_iter<Ptr<string>>) {
    sort_with_comp(__first, __last, rt::zeroed!(LessVoid));
}

pub unsafe fn __insertion_sort_move(
    __first1: __wrap_iter<Ptr<Ptr<ExternMacro>>>,
    __last1: __wrap_iter<Ptr<Ptr<ExternMacro>>>,
    __first2: Ptr<Ptr<ExternMacro>>,
    __comp: Ptr<NameOverloadsClosure>,
) {
    if !eq_wrap_iter(__first1, __last1) {
        let mut d: __destruct_n = __destruct_n::new(0);
        rt::scoped!(unique_ptr_2<Ptr<ExternMacro>, Ptr<__destruct_n>>, h = unique_ptr_2::with_ptr(__first2, d.p()));
        let mut last2 = __first2;
        __construct_at_with_arg_4::<_, Ptr<ExternMacro>, _>(last2, *IterOpsClassicAlgPolicy::__iter_move_2(__first1));
        last2 = last2.add(1);
        while !{
            let p = __first1.inc();
            eq_wrap_iter(*p, __last1)
        } {
            let mut j2 = last2;
            let mut i2 = j2;
            i2 = i2.sub(1);
            if __comp.call(*__first1.deref(), *i2) {
                __construct_at_with_arg_4::<_, Ptr<ExternMacro>, _>(j2, *i2);
                j2 = j2.sub(1);
                while i2 != __first2
                    && __comp.call(*__first1.deref(), *{
                        i2 = i2.sub(1);
                        i2
                    })
                {
                    *j2.m() = *i2;
                    j2 = j2.sub(1);
                }
                *j2.m() = *IterOpsClassicAlgPolicy::__iter_move_2(__first1);
            } else {
                __construct_at_with_arg_4::<_, Ptr<ExternMacro>, _>(
                    j2,
                    *IterOpsClassicAlgPolicy::__iter_move_2(__first1),
                );
            }
            last2 = last2.add(1);
        }
        h.release();
    }
}

pub unsafe fn __merge_move_construct(
    __first1: __wrap_iter<Ptr<Ptr<ExternMacro>>>,
    __last1: __wrap_iter<Ptr<Ptr<ExternMacro>>>,
    __first2: __wrap_iter<Ptr<Ptr<ExternMacro>>>,
    __last2: __wrap_iter<Ptr<Ptr<ExternMacro>>>,
    mut __result: Ptr<Ptr<ExternMacro>>,
    __comp: Ptr<NameOverloadsClosure>,
) {
    let mut d: __destruct_n = __destruct_n::new(0);
    rt::scoped!(unique_ptr_2<Ptr<ExternMacro>, Ptr<__destruct_n>>, h = unique_ptr_2::with_ptr(__result, d.p()));
    loop {
        if eq_wrap_iter(__first1, __last1) {
            while !eq_wrap_iter(__first2, __last2) {
                __construct_at_with_arg_4::<_, Ptr<ExternMacro>, _>(
                    __result,
                    *IterOpsClassicAlgPolicy::__iter_move_2(__first2),
                );
                __first2.inc();
                __result = __result.add(1);
            }
            h.release();
            return;
        }
        if eq_wrap_iter(__first2, __last2) {
            while !eq_wrap_iter(__first1, __last1) {
                __construct_at_with_arg_4::<_, Ptr<ExternMacro>, _>(
                    __result,
                    *IterOpsClassicAlgPolicy::__iter_move_2(__first1),
                );
                __first1.inc();
                __result = __result.add(1);
            }
            h.release();
            return;
        }
        if __comp.call(*__first2.deref(), *__first1.deref()) {
            __construct_at_with_arg_4::<_, Ptr<ExternMacro>, _>(
                __result,
                *IterOpsClassicAlgPolicy::__iter_move_2(__first2),
            );
            __first2.inc();
        } else {
            __construct_at_with_arg_4::<_, Ptr<ExternMacro>, _>(
                __result,
                *IterOpsClassicAlgPolicy::__iter_move_2(__first1),
            );
            __first1.inc();
        }
        __result = __result.add(1);
    }
}

pub unsafe fn __merge_move_assign(
    mut __first1: Ptr<Ptr<ExternMacro>>,
    __last1: Ptr<Ptr<ExternMacro>>,
    mut __first2: Ptr<Ptr<ExternMacro>>,
    __last2: Ptr<Ptr<ExternMacro>>,
    __result: __wrap_iter<Ptr<Ptr<ExternMacro>>>,
    __comp: Ptr<NameOverloadsClosure>,
) {
    while __first1 != __last1 {
        if __first2 == __last2 {
            while __first1 != __last1 {
                *__result.deref().m() = *IterOpsClassicAlgPolicy::__iter_move(__first1);
                __first1 = __first1.add(1);
                __result.inc();
            }
            return;
        }
        if __comp.call(*__first2, *__first1) {
            *__result.deref().m() = *IterOpsClassicAlgPolicy::__iter_move(__first2);
            __first2 = __first2.add(1);
        } else {
            *__result.deref().m() = *IterOpsClassicAlgPolicy::__iter_move(__first1);
            __first1 = __first1.add(1);
        }
        __result.inc();
    }
    while __first2 != __last2 {
        *__result.deref().m() = *IterOpsClassicAlgPolicy::__iter_move(__first2);
        __first2 = __first2.add(1);
        __result.inc();
    }
}

pub unsafe fn __stable_sort_move(
    __first1: __wrap_iter<Ptr<Ptr<ExternMacro>>>,
    __last1: __wrap_iter<Ptr<Ptr<ExternMacro>>>,
    __comp: Ptr<NameOverloadsClosure>,
    __len: isize,
    mut __first2: Ptr<Ptr<ExternMacro>>,
) {
    match __len {
        0 => return,
        1 => {
            __construct_at_with_arg_4::<_, Ptr<ExternMacro>, _>(
                __first2,
                *IterOpsClassicAlgPolicy::__iter_move_2(__first1),
            );
            return;
        }
        2 => {
            let mut d: __destruct_n = __destruct_n::new(0);
            rt::scoped!(
                unique_ptr_2<Ptr<ExternMacro>, Ptr<__destruct_n>>,
                h2 = unique_ptr_2::with_ptr(__first2, d.p())
            );
            if __comp.call(*(*__last1.dec()).deref(), *__first1.deref()) {
                __construct_at_with_arg_4::<_, Ptr<ExternMacro>, _>(
                    __first2,
                    *IterOpsClassicAlgPolicy::__iter_move_2(__last1),
                );
                __first2 = __first2.add(1);
                __construct_at_with_arg_4::<_, Ptr<ExternMacro>, _>(
                    __first2,
                    *IterOpsClassicAlgPolicy::__iter_move_2(__first1),
                );
            } else {
                __construct_at_with_arg_4::<_, Ptr<ExternMacro>, _>(
                    __first2,
                    *IterOpsClassicAlgPolicy::__iter_move_2(__first1),
                );
                __first2 = __first2.add(1);
                __construct_at_with_arg_4::<_, Ptr<ExternMacro>, _>(
                    __first2,
                    *IterOpsClassicAlgPolicy::__iter_move_2(__last1),
                );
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
    let m: __wrap_iter<Ptr<Ptr<ExternMacro>>> = __first1.add(l2);
    __stable_sort(__first1, m, __comp, l2, __first2, l2);
    __stable_sort(m, __last1, __comp, __len - l2, __first2.offset(l2), __len - l2);
    __merge_move_construct(__first1, m, m, __last1, __first2, __comp);
}

pub unsafe fn __stable_sort(
    __first: __wrap_iter<Ptr<Ptr<ExternMacro>>>,
    __last: __wrap_iter<Ptr<Ptr<ExternMacro>>>,
    __comp: Ptr<NameOverloadsClosure>,
    __len: isize,
    __buff: Ptr<Ptr<ExternMacro>>,
    __buff_size: isize,
) {
    match __len {
        0 | 1 => return,
        2 => {
            if __comp.call(*(*__last.dec()).deref(), *__first.deref()) {
                IterOpsClassicAlgPolicy::iter_swap(__first, __last);
            }
            return;
        }
        _ => {}
    }
    if __len <= 128 {
        __insertion_sort_name_overloads_closure(__first, __last, __comp);
        return;
    }
    let l2 = __len / 2;
    let m: __wrap_iter<Ptr<Ptr<ExternMacro>>> = __first.add(l2);
    if __len <= __buff_size {
        let mut d: __destruct_n = __destruct_n::new(0);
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

pub unsafe fn __stable_sort_impl(
    __first: __wrap_iter<Ptr<Ptr<ExternMacro>>>,
    __last: __wrap_iter<Ptr<Ptr<ExternMacro>>>,
    __comp: Ptr<NameOverloadsClosure>,
) {
    let len: isize = sub_wrap_iter(__last, __first);
    rt::scoped!(
        unique_ptr_2<Ptr<ExternMacro>, __temporary_buffer_deleter<Ptr<ExternMacro>>>,
        unique_buf = <unique_ptr_2<Ptr<ExternMacro>, __temporary_buffer_deleter<Ptr<ExternMacro>>>>::new()
    );
    let mut buf: pair<Ptr<Ptr<ExternMacro>>, isize> = pair::<Ptr<Ptr<ExternMacro>>, isize>::with_t1(Ptr::null(), 0);
    if len > 128 {
        unique_buf.assign_move(Ptr::to(&mut rt::scoped(__allocate_unique_temporary_buffer(len)).0));
        buf.first = unique_buf.get_2();
        buf.second = unique_buf.get_deleter().__count;
    }
    __stable_sort(__first, __last, __comp, len, buf.first, buf.second);
}

pub unsafe fn stable_sort(
    __first: __wrap_iter<Ptr<Ptr<ExternMacro>>>,
    __last: __wrap_iter<Ptr<Ptr<ExternMacro>>>,
    mut __comp: NameOverloadsClosure,
) {
    __stable_sort_impl(__first, __last, __comp.p());
}

#[inline]
pub unsafe fn transform_type_optional(
    __first: __wrap_iter<Ptr<optional_2<Ptr<Type>>>>,
    __last: __wrap_iter<Ptr<optional_2<Ptr<Type>>>>,
    __result: __wrap_iter<Ptr<Ptr<Type>>>,
    __op: GetResultClosure,
) -> __wrap_iter<Ptr<Ptr<Type>>> {
    while !eq_wrap_iter(__first, __last) {
        *__result.deref().m() = __op.call(*__first.deref());
        __first.inc();
        __result.inc();
    }
    __result
}

#[inline]
pub unsafe fn transform_type_ptr(
    __first: __wrap_iter<Ptr<Ptr<Type>>>,
    __last: __wrap_iter<Ptr<Ptr<Type>>>,
    __result: back_insert_iterator<VectorTypePtr>,
    __op: TransformVectorClosure,
) -> back_insert_iterator<VectorTypePtr> {
    while !eq_wrap_iter(__first, __last) {
        __result.deref().assign_type(__op.call(*__first.deref()));
        __first.inc();
    }
    __result
}

#[inline]
pub unsafe fn transform_function_parameter(
    __first: __wrap_iter<Ptr<FunctionParameter>>,
    __last: __wrap_iter<Ptr<FunctionParameter>>,
    __result: back_insert_iterator<vector<string, allocator<string>>>,
    __op: GetParameterNamesClosure,
) -> back_insert_iterator<vector<string, allocator<string>>> {
    while !eq_wrap_iter(__first, __last) {
        {
            rt::temp!(t, string);
            __op.call(t.p(), __first.deref());
            let a = t.live();
            __result.deref().assign_string(a);
        }
        __first.inc();
    }
    __result
}

#[inline]
pub unsafe fn __unique_copy(
    __first: __wrap_iter<Ptr<i8>>,
    __last: __wrap_iter<Ptr<i8>>,
    __result: back_insert_iterator<string>,
    __pred: Ptr<FormatAssertSourceClosure>,
    p5: __reread_from_input_tag,
) -> __in_out_result<__wrap_iter<Ptr<i8>>, back_insert_iterator<string>> {
    if !eq_wrap_iter(__first, __last) {
        let mut i = __first;
        __result.deref().assign_copy(*i.deref());
        while !{
            let p = __first.inc();
            eq_wrap_iter(*p, __last)
        } {
            if !__pred.call(*i.deref(), *__first.deref()) {
                __result.deref().assign_copy(*__first.deref());
                i = __first;
            }
        }
    }
    __in_out_result::<__wrap_iter<Ptr<i8>>, back_insert_iterator<string>> { __in: __first, __out: __result }
}

#[inline]
pub unsafe fn unique_copy(
    __first: __wrap_iter<Ptr<i8>>,
    __last: __wrap_iter<Ptr<i8>>,
    __result: back_insert_iterator<string>,
    mut __pred: FormatAssertSourceClosure,
) -> back_insert_iterator<string> {
    __unique_copy(__first, __last, __result, __pred.p(), rt::zeroed!(__reread_from_input_tag)).__out
}

#[inline]
pub unsafe fn __upper_bound(
    mut __first: __wrap_iter<Ptr<Ptr<ExternMacro>>>,
    __last: __wrap_iter<Ptr<Ptr<ExternMacro>>>,
    __value: Ptr<Ptr<ExternMacro>>,
    __comp: Ptr<NameOverloadsClosure>,
    __proj: Ptr<__identity>,
) -> __wrap_iter<Ptr<Ptr<ExternMacro>>> {
    let mut len: isize = IterOpsClassicAlgPolicy::distance(__first, __last);
    while len != 0 {
        let half_len: isize = __half_positive(len);
        let mid: __wrap_iter<Ptr<Ptr<ExternMacro>>> = IterOpsClassicAlgPolicy::next_mut(__first, half_len);
        if __invoke_name_overloads_closure(
            __comp,
            *__value,
            *__invoke_identity::<Ptr<ExternMacro>>(*__proj, mid.deref()),
        ) {
            len = half_len;
        } else {
            __first = *mid.inc();
            len = len.wrapping_sub(half_len.wrapping_add(1));
        }
    }
    __first
}
