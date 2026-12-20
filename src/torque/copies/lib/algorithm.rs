//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/comp.h, third_party/libc++/src/include/__algorithm/copy.h, third_party/libc++/src/include/__algorithm/copy_if.h, third_party/libc++/src/include/__algorithm/copy_move_common.h, third_party/libc++/src/include/__algorithm/copy_n.h, third_party/libc++/src/include/__algorithm/count_if.h, third_party/libc++/src/include/__algorithm/find.h, third_party/libc++/src/include/__algorithm/find_if.h, third_party/libc++/src/include/__algorithm/inplace_merge.h, third_party/libc++/src/include/__algorithm/lower_bound.h, third_party/libc++/src/include/__algorithm/move.h, third_party/libc++/src/include/__algorithm/move_backward.h, third_party/libc++/src/include/__algorithm/partial_sort.h, third_party/libc++/src/include/__algorithm/pop_heap.h, third_party/libc++/src/include/__algorithm/push_heap.h, third_party/libc++/src/include/__algorithm/remove_if.h, third_party/libc++/src/include/__algorithm/replace_if.h, third_party/libc++/src/include/__algorithm/reverse.h, third_party/libc++/src/include/__algorithm/rotate.h, third_party/libc++/src/include/__algorithm/sift_down.h, third_party/libc++/src/include/__algorithm/sort.h, third_party/libc++/src/include/__algorithm/sort_heap.h, third_party/libc++/src/include/__algorithm/stable_sort.h, third_party/libc++/src/include/__algorithm/transform.h, third_party/libc++/src/include/__algorithm/unique_copy.h, third_party/libc++/src/include/__algorithm/upper_bound.h

use crate::imports::__libcpp_verbose_abort;
use crate::lib::algorithm;
use crate::lib::algorithm::{
    FindGenericClosure, InOutResultClassFieldExpression, InOutResultExternMacro, InOutResultMethod,
    IterOpsClassicAlgPolicy, LessVoid, UnwrapIterImplFalse, __copy_5, __copy_8, __copy_impl, __equal_to,
    __find_if_ptr_wrap_iter, __half_positive, __in_out_result, __inplace_merge_first, __insertion_sort_wrap_iter,
    __invert, __make_heap, __merge_move_assign, __move_backward_impl, __move_extern_macro, __move_impl,
    __partial_sort_void, __reread_from_input_tag, __rewrap_iter, __rewrap_range, __swap_ranges, __unwrap_iter,
    __unwrap_iter_2, __unwrap_iter_impl, __unwrap_range, __unwrap_range_2,
};
use crate::lib::compare::{CmpUnspecifiedParam, lt_strong_ordering};
use crate::lib::functional::__identity;
use crate::lib::iterator::{
    __wrap_iter, back_insert_iterator, cmp_ptr, eq_reverse_iterator, eq_wrap_iter, eq_wrap_iter_wrap_iter, ne,
    ne_wrap_iter, random_access_iterator_tag, reverse_iterator, sub_wrap_iter_ptr_ptr,
};
use crate::lib::memory::{
    __assume_valid_range, __construct_at_ptr_3, __destruct_n, __temporary_buffer_deleter, allocator, unique_ptr_2,
};
use crate::lib::optional::optional;
use crate::lib::string::{cmp, eq_str, string};
use crate::lib::string_view::string_view;
use crate::lib::type_traits::{__invoke_identity, __invoke_ref_4, __invoke_ref_7, __invoke_ref_ref_ref};
use crate::lib::utility::{PairStringPtr, make_pair, pair};
use crate::lib::vector::{VectorTypePtr, vector};
use crate::src::torque::ast::{ClassFieldExpression, Declaration};
use crate::src::torque::cfg::{Block, OptimizeCfgClosure};
use crate::src::torque::copies::lib::memory::__allocate_unique_temporary_buffer;
use crate::src::torque::copies::lib::string_view::eq;
use crate::src::torque::copies::lib::type_traits::{__invoke_make_class_declaration_closure, __invoke_methods_closure};
use crate::src::torque::cpp_builder::{FunctionParameter, GetParameterNamesClosure};
use crate::src::torque::declarable::{ExternMacro, Method};
use crate::src::torque::implementation_visitor::{
    FormatAssertSourceClosure, FormatAssertSourceClosure_2, ReportAllUnusedMacrosClosure,
};
use crate::src::torque::instructions::Instruction;
use crate::src::torque::layout_loader::ExpressionKeyClosure;
use crate::src::torque::rust_generator::{NameOverloadsClosure, NameOverloadsClosure_2};
use crate::src::torque::torque_parser::MakeClassDeclarationClosure;
use crate::src::torque::type_inference::GetResultClosure;
use crate::src::torque::types::{Field, MethodsClosure, ObjectSlotKind, Type};
use crate::src::torque::utils::{ContainsUpperCaseClosure, TransformVectorClosure};

impl __equal_to {
    #[inline]
    pub unsafe fn call_type(self, __x: *const Type, __y: *const Type) -> bool { __x == __y }
}

impl LessVoid {
    #[inline]
    pub unsafe fn call_string(self, __lhs: *const string, __rhs: *const string) -> bool {
        lt_strong_ordering(cmp(__lhs, __rhs), CmpUnspecifiedParam { _empty: 0 })
    }

    #[inline]
    pub unsafe fn call_object_slot_kind(self, __lhs: ObjectSlotKind, __rhs: ObjectSlotKind) -> bool {
        (__lhs as u8) < __rhs as u8
    }
}

impl __copy_impl {
    #[inline]
    pub unsafe fn call_string_ptr_string(
        self,
        mut __first: reverse_iterator<__wrap_iter<*mut string>>,
        __last: reverse_iterator<__wrap_iter<*mut string>>,
        mut __result: *mut string,
    ) -> __in_out_result<reverse_iterator<__wrap_iter<*mut string>>, *mut string> {
        while ne_wrap_iter::<*mut string>(__first, __last) {
            string::assign_str_str_2(__result, __first.deref());
            reverse_iterator::<__wrap_iter<*mut string>>::inc_2(&raw mut __first);
            __result = __result.add(1);
        }
        __in_out_result::<reverse_iterator<__wrap_iter<*mut string>>, *mut string> { __in: __first, __out: __result }
    }
}

#[inline]
pub unsafe fn __copy(
    __first: reverse_iterator<__wrap_iter<*mut string>>,
    __last: reverse_iterator<__wrap_iter<*mut string>>,
    __result: *mut string,
) -> __in_out_result<reverse_iterator<__wrap_iter<*mut string>>, *mut string> {
    __copy_move_unwrap_iters_string_wrap_iter(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_if_class_field_expression(
    mut __first: __wrap_iter<*mut ClassFieldExpression>,
    __last: __wrap_iter<*mut ClassFieldExpression>,
    mut __result: back_insert_iterator<vector<ClassFieldExpression, allocator<ClassFieldExpression>>>,
    __pred: *mut MakeClassDeclarationClosure,
    __proj: *mut __identity,
) -> InOutResultClassFieldExpression {
    while !eq_wrap_iter::<ClassFieldExpression>(__first, __last) {
        if rt::ok!(__invoke_make_class_declaration_closure(
            __pred,
            __invoke_identity::<*mut ClassFieldExpression>(*__proj, __first.deref())
        )) {
            back_insert_iterator::<vector<ClassFieldExpression, allocator<ClassFieldExpression>>>::assign_copy_class_field_expression(back_insert_iterator::<vector<ClassFieldExpression, allocator<ClassFieldExpression>>>::deref(&raw mut __result), __first.deref());
        }
        __wrap_iter::<*mut ClassFieldExpression>::inc(&raw mut __first);
    }
    InOutResultClassFieldExpression { __in: __first, __out: __result }
}

#[inline]
pub unsafe fn __copy_if_method(
    mut __first: __wrap_iter<*const *mut Method>,
    __last: __wrap_iter<*const *mut Method>,
    mut __result: back_insert_iterator<vector<*mut Method, allocator<*mut Method>>>,
    __pred: *mut MethodsClosure,
    __proj: *mut __identity,
) -> InOutResultMethod {
    while !eq_wrap_iter_wrap_iter::<*mut Method>(__first, __last) {
        if __invoke_methods_closure(__pred, *__invoke_identity::<*const *mut Method>(*__proj, __first.deref())) {
            back_insert_iterator::<vector<*mut Method, allocator<*mut Method>>>::assign_copy_method(
                back_insert_iterator::<vector<*mut Method, allocator<*mut Method>>>::deref(&raw mut __result),
                *__first.deref(),
            );
        }
        __wrap_iter::<*const *mut Method>::inc(&raw mut __first);
    }
    InOutResultMethod { __in: __first, __out: __result }
}

#[inline]
pub unsafe fn copy_if_class_field_expression(
    __first: __wrap_iter<*mut ClassFieldExpression>,
    __last: __wrap_iter<*mut ClassFieldExpression>,
    __result: back_insert_iterator<vector<ClassFieldExpression, allocator<ClassFieldExpression>>>,
    mut __pred: MakeClassDeclarationClosure,
) -> back_insert_iterator<vector<ClassFieldExpression, allocator<ClassFieldExpression>>> {
    let mut proj = rt::room!(__identity);
    rt::ok!(__copy_if_class_field_expression(__first, __last, __result, &raw mut __pred, &raw mut proj)).__out
}

#[inline]
pub unsafe fn copy_if_method(
    __first: __wrap_iter<*const *mut Method>,
    __last: __wrap_iter<*const *mut Method>,
    __result: back_insert_iterator<vector<*mut Method, allocator<*mut Method>>>,
    __pred: *mut MethodsClosure,
) -> back_insert_iterator<vector<*mut Method, allocator<*mut Method>>> {
    let mut proj = rt::room!(__identity);
    __copy_if_method(__first, __last, __result, __pred, &raw mut proj).__out
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_string_wrap_iter(
    __first: reverse_iterator<__wrap_iter<*mut string>>,
    __last: reverse_iterator<__wrap_iter<*mut string>>,
    __out_first: *mut string,
) -> __in_out_result<reverse_iterator<__wrap_iter<*mut string>>, *mut string> {
    let range: PairStringPtr = __unwrap_range_2::<
        reverse_iterator<__wrap_iter<*mut string>>,
        reverse_iterator<__wrap_iter<*mut string>>,
        UnwrapIterImplFalse<reverse_iterator<__wrap_iter<*mut string>>>,
    >(__first, __last);
    let result: __in_out_result<reverse_iterator<__wrap_iter<*mut string>>, *mut string> = rt::zeroed!(__copy_impl)
        .call_string_ptr_string(range.first, range.second, __unwrap_iter::<*mut string>(__out_first));
    __in_out_result::<reverse_iterator<__wrap_iter<*mut string>>, *mut string> {
        __in: __rewrap_range::<
            reverse_iterator<__wrap_iter<*mut string>>,
            reverse_iterator<__wrap_iter<*mut string>>,
            UnwrapIterImplFalse<reverse_iterator<__wrap_iter<*mut string>>>,
        >(__first, result.__in),
        __out: __rewrap_iter::<*mut string, *mut string, __unwrap_iter_impl<*mut string>>(__out_first, result.__out),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_extern_macro_wrap_iter(
    __first: __wrap_iter<*mut *const ExternMacro>,
    __last: __wrap_iter<*mut *const ExternMacro>,
    __out_first: __wrap_iter<*mut *const ExternMacro>,
) -> __in_out_result<__wrap_iter<*mut *const ExternMacro>, __wrap_iter<*mut *const ExternMacro>> {
    let range: pair<*mut *const ExternMacro, *mut *const ExternMacro> = __unwrap_range_2::<
        __wrap_iter<*mut *const ExternMacro>,
        *mut *const ExternMacro,
        __unwrap_iter_impl<__wrap_iter<*mut *const ExternMacro>>,
    >(__first, __last);
    let result: __in_out_result<*mut *const ExternMacro, *mut *const ExternMacro> = rt::zeroed!(__move_backward_impl)
        .call_0::<*const ExternMacro>(
        range.first,
        range.second,
        __unwrap_iter_2::<
            __wrap_iter<*mut *const ExternMacro>,
            *mut *const ExternMacro,
            __unwrap_iter_impl<__wrap_iter<*mut *const ExternMacro>>,
        >(__out_first),
    );
    __in_out_result::<__wrap_iter<*mut *const ExternMacro>, __wrap_iter<*mut *const ExternMacro>> {
        __in: __rewrap_range::<
            __wrap_iter<*mut *const ExternMacro>,
            *mut *const ExternMacro,
            __unwrap_iter_impl<__wrap_iter<*mut *const ExternMacro>>,
        >(__first, result.__in),
        __out: __rewrap_iter::<
            __wrap_iter<*mut *const ExternMacro>,
            *mut *const ExternMacro,
            __unwrap_iter_impl<__wrap_iter<*mut *const ExternMacro>>,
        >(__out_first, result.__out),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_instruction(
    __first: *mut Instruction,
    __last: *mut Instruction,
    __out_first: *mut Instruction,
) -> __in_out_result<*mut Instruction, *mut Instruction> {
    let range: pair<*mut Instruction, *mut Instruction> = __unwrap_range::<*mut Instruction>(__first, __last);
    let result: __in_out_result<*mut Instruction, *mut Instruction> = rt::zeroed!(__move_backward_impl)
        .call_instruction(range.first, range.second, __unwrap_iter::<*mut Instruction>(__out_first));
    __in_out_result::<*mut Instruction, *mut Instruction> {
        __in: __rewrap_range::<*mut Instruction, *mut Instruction, __unwrap_iter_impl<*mut Instruction>>(
            __first,
            result.__in,
        ),
        __out: __rewrap_iter::<*mut Instruction, *mut Instruction, __unwrap_iter_impl<*mut Instruction>>(
            __out_first,
            result.__out,
        ),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_extern_macro_reverse_iterator(
    __first: reverse_iterator<*mut *const ExternMacro>,
    __last: reverse_iterator<*mut *const ExternMacro>,
    __out_first: reverse_iterator<__wrap_iter<*mut *const ExternMacro>>,
) -> InOutResultExternMacro {
    let range: pair<reverse_iterator<*mut *const ExternMacro>, reverse_iterator<*mut *const ExternMacro>> =
        __unwrap_range_2::<
            reverse_iterator<*mut *const ExternMacro>,
            reverse_iterator<*mut *const ExternMacro>,
            UnwrapIterImplFalse<reverse_iterator<*mut *const ExternMacro>>,
        >(__first, __last);
    let result: InOutResultExternMacro = rt::zeroed!(__move_impl).call_wrap_iter_ptr::<*const ExternMacro>(
        range.first,
        range.second,
        __unwrap_iter_2::<
            reverse_iterator<__wrap_iter<*mut *const ExternMacro>>,
            reverse_iterator<__wrap_iter<*mut *const ExternMacro>>,
            UnwrapIterImplFalse<reverse_iterator<__wrap_iter<*mut *const ExternMacro>>>,
        >(__out_first),
    );
    InOutResultExternMacro {
        __in: __rewrap_range::<
            reverse_iterator<*mut *const ExternMacro>,
            reverse_iterator<*mut *const ExternMacro>,
            UnwrapIterImplFalse<reverse_iterator<*mut *const ExternMacro>>,
        >(__first, result.__in),
        __out: __rewrap_iter::<
            reverse_iterator<__wrap_iter<*mut *const ExternMacro>>,
            reverse_iterator<__wrap_iter<*mut *const ExternMacro>>,
            UnwrapIterImplFalse<reverse_iterator<__wrap_iter<*mut *const ExternMacro>>>,
        >(__out_first, result.__out),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_string(
    __first: *mut string,
    __last: *mut string,
    __out_first: *mut string,
) -> __in_out_result<*mut string, *mut string> {
    let range: pair<*mut string, *mut string> = __unwrap_range::<*mut string>(__first, __last);
    let result: __in_out_result<*mut string, *mut string> =
        rt::zeroed!(__move_impl).call::<string>(range.first, range.second, __unwrap_iter::<*mut string>(__out_first));
    __in_out_result::<*mut string, *mut string> {
        __in: __rewrap_range::<*mut string, *mut string, __unwrap_iter_impl<*mut string>>(__first, result.__in),
        __out: __rewrap_iter::<*mut string, *mut string, __unwrap_iter_impl<*mut string>>(__out_first, result.__out),
    }
}

#[inline]
pub unsafe fn __copy_n_field(
    __first: __wrap_iter<*const Field>,
    __n: isize,
    __result: *mut Field,
) -> __in_out_result<__wrap_iter<*const Field>, *mut Field> {
    if __n <= 0 {
        return __in_out_result::<__wrap_iter<*const Field>, *mut Field> { __in: __first, __out: __result };
    }
    __copy_8::<__wrap_iter<*const Field>, Field>(__first, __first.add(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_declaration(
    __first: __wrap_iter<*mut *mut Declaration>,
    __n: isize,
    __result: *mut *mut Declaration,
) -> __in_out_result<__wrap_iter<*mut *mut Declaration>, *mut *mut Declaration> {
    if __n <= 0 {
        return __in_out_result::<__wrap_iter<*mut *mut Declaration>, *mut *mut Declaration> {
            __in: __first,
            __out: __result,
        };
    }
    __copy_5::<__wrap_iter<*mut *mut Declaration>, *mut Declaration, *mut *mut Declaration>(
        __first,
        __first.add(__n),
        __result,
    )
}

#[inline]
pub unsafe fn __copy_n_string(
    __first: reverse_iterator<__wrap_iter<*mut string>>,
    __n: isize,
    __result: *mut string,
) -> __in_out_result<reverse_iterator<__wrap_iter<*mut string>>, *mut string> {
    if __n <= 0 {
        return __in_out_result::<reverse_iterator<__wrap_iter<*mut string>>, *mut string> {
            __in: __first,
            __out: __result,
        };
    }
    __copy(__first, __first.add(__n), __result)
}

#[inline]
pub unsafe fn __count_if(
    mut __first: __wrap_iter<*mut *const ExternMacro>,
    __last: __wrap_iter<*mut *const ExternMacro>,
    __pred: *mut NameOverloadsClosure_2,
    __proj: __identity,
) -> isize {
    let mut counter: isize = 0;
    while !eq_wrap_iter::<*const ExternMacro>(__first, __last) {
        if __invoke_ref_7::<NameOverloadsClosure_2, *const ExternMacro, bool, 0, 0>(
            __pred,
            *__invoke_identity::<*mut *const ExternMacro>(__proj, __first.deref()),
        ) {
            counter = counter.wrapping_add(1);
        }
        __wrap_iter::<*mut *const ExternMacro>::inc(&raw mut __first);
    }
    counter
}

impl FindGenericClosure<*const *const i8, string> {
    #[inline]
    pub unsafe fn call(this: *const Self, __val: *const i8) -> bool { eq_str((*this).__value, __val) }
}

impl FindGenericClosure<*const *const i8, string_view> {
    #[inline]
    pub unsafe fn call_str(this: *const Self, __val: *const i8) -> bool {
        eq(*(*this).__value, string_view::from_s_i8(__val))
    }
}

#[inline]
pub unsafe fn __find_if_expression_key_closure(
    mut __first: __wrap_iter<*const i8>,
    mut __last: __wrap_iter<*const i8>,
    __pred: *mut ExpressionKeyClosure,
    __proj: __identity,
) -> __wrap_iter<*const i8> {
    __assume_valid_range::<*const i8>(&raw mut __first, &raw mut __last);
    while !eq_wrap_iter_wrap_iter::<i8>(__first, __last) {
        if __invoke_ref_7::<ExpressionKeyClosure, i8, bool, 0, 0>(
            __pred,
            *__invoke_identity::<*const i8>(__proj, __first.deref()),
        ) {
            break;
        }
        __wrap_iter::<*const i8>::inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_contains_upper_case_closure(
    mut __first: __wrap_iter<*const i8>,
    mut __last: __wrap_iter<*const i8>,
    __pred: *mut ContainsUpperCaseClosure,
    __proj: __identity,
) -> __wrap_iter<*const i8> {
    __assume_valid_range::<*const i8>(&raw mut __first, &raw mut __last);
    while !eq_wrap_iter_wrap_iter::<i8>(__first, __last) {
        if __invoke_ref_7::<ContainsUpperCaseClosure, i8, i32, 0, 0>(
            __pred,
            *__invoke_identity::<*const i8>(__proj, __first.deref()),
        ) != 0
        {
            break;
        }
        __wrap_iter::<*const i8>::inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_report_all_unused_macros_closure(
    mut __first: __wrap_iter<*mut string>,
    mut __last: __wrap_iter<*mut string>,
    __pred: *mut ReportAllUnusedMacrosClosure,
    __proj: *mut __identity,
) -> __wrap_iter<*mut string> {
    __assume_valid_range::<*mut string>(&raw mut __first, &raw mut __last);
    while !eq_wrap_iter::<string>(__first, __last) {
        if __invoke_ref_ref_ref::<ReportAllUnusedMacrosClosure, string>(
            __pred,
            __invoke_identity::<*mut string>(*__proj, __first.deref()),
        ) {
            break;
        }
        __wrap_iter::<*mut string>::inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn find_if(
    __first: __wrap_iter<*mut *mut Block>,
    __last: __wrap_iter<*mut *mut Block>,
    __pred: *mut OptimizeCfgClosure,
) -> __wrap_iter<*mut *mut Block> {
    __find_if_ptr_wrap_iter::<*mut Block, OptimizeCfgClosure>(__first, __last, __pred, rt::zeroed!(__identity))
}

pub unsafe fn __half_inplace_merge(
    mut __first1: *mut *const ExternMacro,
    __last1: *mut *const ExternMacro,
    mut __first2: __wrap_iter<*mut *const ExternMacro>,
    __last2: __wrap_iter<*mut *const ExternMacro>,
    mut __result: __wrap_iter<*mut *const ExternMacro>,
    __comp: *mut NameOverloadsClosure,
) {
    while __first1 != __last1 {
        if eq_wrap_iter::<*const ExternMacro>(__first2, __last2) {
            __move_extern_macro::<*mut *const ExternMacro>(__first1, __last1, __result);
            return;
        }
        if NameOverloadsClosure::call(__comp, *__first2.deref(), *__first1) {
            *__result.deref() = *IterOpsClassicAlgPolicy::__iter_move_2::<*const ExternMacro>(__first2);
            __wrap_iter::<*mut *const ExternMacro>::inc(&raw mut __first2);
        } else {
            *__result.deref() = *IterOpsClassicAlgPolicy::__iter_move::<*const ExternMacro>(__first1);
            __first1 = __first1.add(1);
        }
        __wrap_iter::<*mut *const ExternMacro>::inc(&raw mut __result);
    }
    // __first2 through __last2 are already in the right spot.
}

pub unsafe fn __half_inplace_merge_invert(
    mut __first1: reverse_iterator<*mut *const ExternMacro>,
    __last1: reverse_iterator<*mut *const ExternMacro>,
    mut __first2: reverse_iterator<__wrap_iter<*mut *const ExternMacro>>,
    __last2: reverse_iterator<__wrap_iter<*mut *const ExternMacro>>,
    mut __result: reverse_iterator<__wrap_iter<*mut *const ExternMacro>>,
    __comp: *mut __invert<*mut NameOverloadsClosure>,
) {
    while ne::<*const ExternMacro>(__first1, __last1) {
        if eq_reverse_iterator::<*const ExternMacro>(__first2, __last2) {
            algorithm::__move::<
                reverse_iterator<*mut *const ExternMacro>,
                reverse_iterator<__wrap_iter<*mut *const ExternMacro>>,
            >(__first1, __last1, __result);
            return;
        }
        if __invert::<*mut NameOverloadsClosure>::call::<*const ExternMacro>(
            __comp,
            *__first2.deref(),
            *__first1.deref(),
        ) {
            *__result.deref() = *IterOpsClassicAlgPolicy::__iter_move_wrap_iter::<*const ExternMacro>(__first2);
            reverse_iterator::<__wrap_iter<*mut *const ExternMacro>>::inc_2(&raw mut __first2);
        } else {
            *__result.deref() = *IterOpsClassicAlgPolicy::__iter_move_reverse_iterator::<*const ExternMacro>(__first1);
            reverse_iterator::<*mut *const ExternMacro>::inc(&raw mut __first1);
        }
        reverse_iterator::<__wrap_iter<*mut *const ExternMacro>>::inc_2(&raw mut __result);
    }
    // __first2 through __last2 are already in the right spot.
}

pub unsafe fn __buffered_inplace_merge(
    __first: __wrap_iter<*mut *const ExternMacro>,
    __middle: __wrap_iter<*mut *const ExternMacro>,
    __last: __wrap_iter<*mut *const ExternMacro>,
    __comp: *mut NameOverloadsClosure,
    __len1: isize,
    __len2: isize,
    __buff: *mut *const ExternMacro,
) {
    let mut d: __destruct_n = __destruct_n::new(0);
    let _h2 = rt::scoped(<unique_ptr_2<*const ExternMacro, *mut __destruct_n>>::with_p(__buff, &raw mut d));
    if __len1 <= __len2 {
        let mut p = __buff;
        let mut i = __first;
        while !eq_wrap_iter::<*const ExternMacro>(i, __middle) {
            __construct_at_ptr_3::<*const ExternMacro>(
                p,
                *IterOpsClassicAlgPolicy::__iter_move_2::<*const ExternMacro>(i),
            );
            __wrap_iter::<*mut *const ExternMacro>::inc(&raw mut i);
            p = p.add(1);
        }
        __half_inplace_merge(__buff, p, __middle, __last, __first, __comp);
    } else {
        let mut p = __buff;
        let mut i = __middle;
        while !eq_wrap_iter::<*const ExternMacro>(i, __last) {
            __construct_at_ptr_3::<*const ExternMacro>(
                p,
                *IterOpsClassicAlgPolicy::__iter_move_2::<*const ExternMacro>(i),
            );
            __wrap_iter::<*mut *const ExternMacro>::inc(&raw mut i);
            p = p.add(1);
        }
        __half_inplace_merge_invert(
            reverse_iterator::<*mut *const ExternMacro>::new(p),
            reverse_iterator::<*mut *const ExternMacro>::new(__buff),
            reverse_iterator::<__wrap_iter<*mut *const ExternMacro>>::new(__middle),
            reverse_iterator::<__wrap_iter<*mut *const ExternMacro>>::new(__first),
            reverse_iterator::<__wrap_iter<*mut *const ExternMacro>>::new(__last),
            &mut __invert::<*mut NameOverloadsClosure>::new(__comp),
        );
    }
}

#[inline]
pub unsafe fn __lower_bound_bisecting(
    mut __first: __wrap_iter<*mut *const ExternMacro>,
    __value: *const *const ExternMacro,
    mut __len: isize,
    __comp: *mut NameOverloadsClosure,
    __proj: *mut __identity,
) -> __wrap_iter<*mut *const ExternMacro> {
    while __len != 0 {
        let l2: isize = __half_positive(__len);
        let mut m = __first;
        IterOpsClassicAlgPolicy::advance::<__wrap_iter<*mut *const ExternMacro>>(&raw mut m, l2);
        if __invoke_ref_4::<NameOverloadsClosure, *const ExternMacro, *const ExternMacro, bool>(
            __comp,
            *__invoke_identity::<*mut *const ExternMacro>(*__proj, m.deref()),
            *__value,
        ) {
            __first = *__wrap_iter::<*mut *const ExternMacro>::inc(&raw mut m);
            __len = __len.wrapping_sub(l2.wrapping_add(1));
        } else {
            __len = l2;
        }
    }
    __first
}

#[inline]
pub unsafe fn __lower_bound(
    __first: __wrap_iter<*mut *const ExternMacro>,
    __last: __wrap_iter<*mut *const ExternMacro>,
    __value: *const *const ExternMacro,
    __comp: *mut NameOverloadsClosure,
    __proj: *mut __identity,
) -> __wrap_iter<*mut *const ExternMacro> {
    let dist: isize = IterOpsClassicAlgPolicy::distance::<__wrap_iter<*mut *const ExternMacro>>(__first, __last);
    __lower_bound_bisecting(__first, __value, dist, __comp, __proj)
}

#[inline]
pub unsafe fn lower_bound(
    __first: __wrap_iter<*mut *const ExternMacro>,
    __last: __wrap_iter<*mut *const ExternMacro>,
    __value: *const *const ExternMacro,
    mut __comp: NameOverloadsClosure,
) -> __wrap_iter<*mut *const ExternMacro> {
    let mut proj: __identity = rt::zeroed!(__identity);
    __lower_bound(__first, __last, __value, &raw mut __comp, &raw mut proj)
}

#[inline]
pub unsafe fn __move(
    __first: *mut string,
    __last: *mut string,
    __result: *mut string,
) -> __in_out_result<*mut string, *mut string> {
    __copy_move_unwrap_iters_string(__first, __last, __result)
}

#[inline]
pub unsafe fn move_(__first: *mut string, __last: *mut string, __result: *mut string) -> *mut string {
    __move(__first, __last, __result).__out
}

impl __move_backward_impl {
    #[inline]
    pub unsafe fn call_instruction(
        self,
        __first: *mut Instruction,
        __last: *mut Instruction,
        mut __result: *mut Instruction,
    ) -> __in_out_result<*mut Instruction, *mut Instruction> {
        let mut last_iter: *mut Instruction = IterOpsClassicAlgPolicy::next::<*mut Instruction>(__first, __last);
        let original_last_iter = last_iter;
        while __first != last_iter {
            let a = IterOpsClassicAlgPolicy::__iter_move::<Instruction>({
                last_iter = last_iter.sub(1);
                last_iter
            }) as *const Instruction;
            Instruction::assign(
                {
                    __result = __result.sub(1);
                    __result
                },
                a,
            );
        }
        __in_out_result::<*mut Instruction, *mut Instruction> { __in: original_last_iter, __out: __result }
    }
}

#[inline]
pub unsafe fn __move_backward_extern_macro(
    __first: __wrap_iter<*mut *const ExternMacro>,
    __last: __wrap_iter<*mut *const ExternMacro>,
    __result: __wrap_iter<*mut *const ExternMacro>,
) -> __in_out_result<__wrap_iter<*mut *const ExternMacro>, __wrap_iter<*mut *const ExternMacro>> {
    __copy_move_unwrap_iters_extern_macro_wrap_iter(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_backward_instruction(
    __first: *mut Instruction,
    __last: *mut Instruction,
    __result: *mut Instruction,
) -> __in_out_result<*mut Instruction, *mut Instruction> {
    __copy_move_unwrap_iters_instruction(__first, __last, __result)
}

#[inline]
pub unsafe fn move_backward(
    __first: *mut Instruction,
    __last: *mut Instruction,
    __result: *mut Instruction,
) -> *mut Instruction {
    __move_backward_instruction(__first, __last, __result).__out
}

#[inline]
pub unsafe fn __partial_sort_impl_string(
    __first: *mut string,
    __middle: *mut string,
    __last: *mut string,
    __comp: *mut LessVoid,
) -> *mut string {
    if __first == __middle {
        return IterOpsClassicAlgPolicy::next::<*mut string>(__middle, __last);
    }
    __make_heap::<string, LessVoid>(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if (*__comp).call_string(i, __first) {
            IterOpsClassicAlgPolicy::iter_swap_string_ref(i, __first);
            __sift_down_string(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __sort_heap_string(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __partial_sort_impl_object_slot_kind(
    __first: *mut ObjectSlotKind,
    __middle: *mut ObjectSlotKind,
    __last: *mut ObjectSlotKind,
    __comp: *mut LessVoid,
) -> *mut ObjectSlotKind {
    if __first == __middle {
        return IterOpsClassicAlgPolicy::next::<*mut ObjectSlotKind>(__middle, __last);
    }
    __make_heap::<ObjectSlotKind, LessVoid>(__first, __middle, __comp);
    let len: isize = rt::ptr_diff(__middle, __first);
    let mut i = __middle;
    while i != __last {
        if (*__comp).call_object_slot_kind(*i, *__first) {
            IterOpsClassicAlgPolicy::iter_swap::<*mut ObjectSlotKind>(i, __first);
            __sift_down_object_slot_kind(__first, __comp, len, 0);
        }
        i = i.add(1);
    }
    __sort_heap_object_slot_kind(__first, __middle, __comp);
    i
}

#[inline]
pub unsafe fn __pop_heap_string(__first: *mut string, mut __last: *mut string, __comp: *mut LessVoid, __len: isize) {
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref = __comp;
    if __len > 1 {
        rt::scoped!(string, top = string::new_move(IterOpsClassicAlgPolicy::__iter_move::<string>(__first))); // create a hole at __first
        let mut hole: *mut string = __floyd_sift_down_string(__first, comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            string::assign_move(hole, &raw mut top);
        } else {
            string::assign_move(hole, IterOpsClassicAlgPolicy::__iter_move::<string>(__last));
            hole = hole.add(1);
            string::assign_move(__last, &raw mut top);
            __sift_up_string(__first, hole, comp_ref, rt::ptr_diff(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __pop_heap_object_slot_kind(
    __first: *mut ObjectSlotKind,
    mut __last: *mut ObjectSlotKind,
    __comp: *mut LessVoid,
    __len: isize,
) {
    // Calling `pop_heap` on an empty range is undefined behavior, but in practice it will be a no-op.
    rt::check!(__len > 0, __libcpp_verbose_abort(c"%s".as_ptr(), c"pop_heap.h:40: libc++ Hardening assertion __len > 0 failed: The heap given to pop_heap must be non-empty\n".as_ptr()));
    let comp_ref = __comp;
    if __len > 1 {
        let top = *IterOpsClassicAlgPolicy::__iter_move::<ObjectSlotKind>(__first); // create a hole at __first
        let mut hole: *mut ObjectSlotKind = __floyd_sift_down_object_slot_kind(__first, comp_ref, __len);
        __last = __last.sub(1);
        if hole == __last {
            *hole = top;
        } else {
            *hole = *IterOpsClassicAlgPolicy::__iter_move::<ObjectSlotKind>(__last);
            hole = hole.add(1);
            *__last = top;
            __sift_up_object_slot_kind(__first, hole, comp_ref, rt::ptr_diff(hole, __first));
        }
    }
}

#[inline]
pub unsafe fn __sift_up_string(__first: *mut string, mut __last: *mut string, __comp: *mut LessVoid, mut __len: isize) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = __first.offset(__len);
        let a = ptr as *const string;
        __last = __last.sub(1);
        let a_2 = __last as *const string;
        if (*__comp).call_string(a, a_2) {
            rt::scoped!(string, t = string::new_move(IterOpsClassicAlgPolicy::__iter_move::<string>(__last)));
            loop {
                string::assign_move(__last, IterOpsClassicAlgPolicy::__iter_move::<string>(ptr));
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.offset(__len);
                if !(*__comp).call_string(ptr, &raw const t) {
                    break;
                }
            }
            string::assign_move(__last, &raw mut t);
        }
    }
}

#[inline]
pub unsafe fn __sift_up_object_slot_kind(
    __first: *mut ObjectSlotKind,
    mut __last: *mut ObjectSlotKind,
    __comp: *mut LessVoid,
    mut __len: isize,
) {
    if __len > 1 {
        __len = __len.wrapping_sub(2) / 2;
        let mut ptr = __first.offset(__len);
        let p = ptr as *const ObjectSlotKind;
        __last = __last.sub(1);
        let p_2 = __last as *const ObjectSlotKind;
        if (*__comp).call_object_slot_kind(*p, *p_2) {
            let t = *IterOpsClassicAlgPolicy::__iter_move::<ObjectSlotKind>(__last);
            loop {
                *__last = *IterOpsClassicAlgPolicy::__iter_move::<ObjectSlotKind>(ptr);
                __last = ptr;
                if __len == 0 {
                    break;
                }
                __len = __len.wrapping_sub(1) / 2;
                ptr = __first.offset(__len);
                if !(*__comp).call_object_slot_kind(*ptr, t) {
                    break;
                }
            }
            *__last = t;
        }
    }
}

#[inline]
pub unsafe fn remove_if(
    mut __first: __wrap_iter<*mut *mut Block>,
    __last: __wrap_iter<*mut *mut Block>,
    mut __pred: OptimizeCfgClosure,
) -> __wrap_iter<*mut *mut Block> {
    __first = find_if(__first, __last, &raw mut __pred);
    if !eq_wrap_iter::<*mut Block>(__first, __last) {
        let mut i = __first;
        while !{
            let p = __wrap_iter::<*mut *mut Block>::inc(&raw mut i) as *const __wrap_iter<*mut *mut Block>;
            eq_wrap_iter::<*mut Block>(*p, __last)
        } {
            if !OptimizeCfgClosure::call(&raw const __pred, *i.deref()) {
                *__first.deref() = *i.deref();
                __wrap_iter::<*mut *mut Block>::inc(&raw mut __first);
            }
        }
    }
    __first
}

#[inline]
pub unsafe fn replace_if(
    mut __first: __wrap_iter<*mut i8>,
    __last: __wrap_iter<*mut i8>,
    __pred: FormatAssertSourceClosure_2,
    __new_value: *const i8,
) {
    while !eq_wrap_iter::<i8>(__first, __last) {
        if FormatAssertSourceClosure_2::call(&raw const __pred, *__first.deref() as u8) != 0 {
            *__first.deref() = *__new_value;
        }
        __wrap_iter::<*mut i8>::inc(&raw mut __first);
    }
}

#[inline]
pub unsafe fn __reverse_impl(
    mut __first: __wrap_iter<*mut string>,
    mut __last: __wrap_iter<*mut string>,
    p3: random_access_iterator_tag,
) {
    if !eq_wrap_iter::<string>(__first, __last) {
        while lt_strong_ordering(
            {
                let p = __wrap_iter::<*mut string>::dec(&raw mut __last) as *const __wrap_iter<*mut string>;
                cmp_ptr::<string>(__first, *p)
            },
            CmpUnspecifiedParam { _empty: 0 },
        ) {
            IterOpsClassicAlgPolicy::iter_swap_string_wrap_iter(__first, __last);
            __wrap_iter::<*mut string>::inc(&raw mut __first);
        }
    }
}

#[inline]
pub unsafe fn __reverse(__first: __wrap_iter<*mut string>, __last: __wrap_iter<*mut string>) {
    __reverse_impl(__first, __last, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn reverse(__first: __wrap_iter<*mut string>, __last: __wrap_iter<*mut string>) {
    __reverse(__first, __last);
}

#[inline]
pub unsafe fn __rotate_left(
    __first: __wrap_iter<*mut *const ExternMacro>,
    __last: __wrap_iter<*mut *const ExternMacro>,
) -> __wrap_iter<*mut *const ExternMacro> {
    let tmp = *IterOpsClassicAlgPolicy::__iter_move_2::<*const ExternMacro>(__first);
    let lm1 = __move_extern_macro::<__wrap_iter<*mut *const ExternMacro>>(
        IterOpsClassicAlgPolicy::next_mut::<__wrap_iter<*mut *const ExternMacro>>(__first, 1),
        __last,
        __first,
    )
    .__out;
    *lm1.deref() = tmp;
    lm1
}

#[inline]
pub unsafe fn __rotate_right(
    __first: __wrap_iter<*mut *const ExternMacro>,
    __last: __wrap_iter<*mut *const ExternMacro>,
) -> __wrap_iter<*mut *const ExternMacro> {
    let lm1: __wrap_iter<*mut *const ExternMacro> =
        IterOpsClassicAlgPolicy::prev::<__wrap_iter<*mut *const ExternMacro>>(__last, 1);
    let tmp = *IterOpsClassicAlgPolicy::__iter_move_2::<*const ExternMacro>(lm1);
    let fp1 = __move_backward_extern_macro(__first, lm1, __last).__out;
    *__first.deref() = tmp;
    fp1
}

#[inline]
pub unsafe fn __rotate_random_access(
    mut __first: __wrap_iter<*mut *const ExternMacro>,
    __middle: __wrap_iter<*mut *const ExternMacro>,
    __sent: __wrap_iter<*mut *const ExternMacro>,
) -> __wrap_iter<*mut *const ExternMacro> {
    let mut left: isize = IterOpsClassicAlgPolicy::distance::<__wrap_iter<*mut *const ExternMacro>>(__first, __middle);
    let mut right: isize = IterOpsClassicAlgPolicy::distance::<__wrap_iter<*mut *const ExternMacro>>(__middle, __sent);
    let last: __wrap_iter<*mut *const ExternMacro> = __first.add(right);
    let mut min_len = left.min(right);
    while min_len > 0 {
        if left <= right {
            loop {
                __swap_ranges::<*const ExternMacro>(__first, __first.add(left), __first.add(left));
                __wrap_iter::<*mut *const ExternMacro>::add_assign(&raw mut __first, left);
                right = right.wrapping_sub(left);
                if left > right {
                    break;
                }
            }
            min_len = right;
        } else {
            loop {
                __swap_ranges::<*const ExternMacro>(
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
    __first: __wrap_iter<*mut *const ExternMacro>,
    __middle: __wrap_iter<*mut *const ExternMacro>,
    __last: __wrap_iter<*mut *const ExternMacro>,
    p4: random_access_iterator_tag,
) -> __wrap_iter<*mut *const ExternMacro> {
    if eq_wrap_iter::<*const ExternMacro>(
        IterOpsClassicAlgPolicy::next_mut::<__wrap_iter<*mut *const ExternMacro>>(__first, 1),
        __middle,
    ) {
        return __rotate_left(__first, __last);
    }
    if eq_wrap_iter::<*const ExternMacro>(
        IterOpsClassicAlgPolicy::next_mut::<__wrap_iter<*mut *const ExternMacro>>(__middle, 1),
        __last,
    ) {
        return __rotate_right(__first, __last);
    }
    __rotate_random_access(__first, __middle, __last)
}

#[inline]
pub unsafe fn __rotate(
    __first: __wrap_iter<*mut *const ExternMacro>,
    __middle: __wrap_iter<*mut *const ExternMacro>,
    __last: __wrap_iter<*mut *const ExternMacro>,
) -> pair<__wrap_iter<*mut *const ExternMacro>, __wrap_iter<*mut *const ExternMacro>> {
    let last_iter: __wrap_iter<*mut *const ExternMacro> =
        IterOpsClassicAlgPolicy::next::<__wrap_iter<*mut *const ExternMacro>>(__middle, __last);
    if eq_wrap_iter::<*const ExternMacro>(__first, __middle) {
        return pair::with_u1(last_iter, last_iter);
    }
    if eq_wrap_iter::<*const ExternMacro>(__middle, __last) {
        return pair::with_u1(__first, last_iter);
    }
    let result: __wrap_iter<*mut *const ExternMacro> =
        __rotate_impl(__first, __middle, last_iter, rt::zeroed!(random_access_iterator_tag));
    pair::with_u1(result, last_iter)
}

#[inline]
pub unsafe fn __sift_down_string(__first: *mut string, __comp: *mut LessVoid, __len: isize, mut __start: isize) {
    // left-child of __start is at 2 * __start + 1
    // right-child of __start is at 2 * __start + 2
    let mut child = __start;
    if __len < 2 || (__len - 2) / 2 < child {
        return;
    }
    child = 2isize.wrapping_mul(child).wrapping_add(1);
    if child.wrapping_add(1) < __len
        && (*__comp).call_string(__first.offset(child), __first.offset(child.wrapping_add(1)))
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if (*__comp).call_string(__first.offset(child), __first.offset(__start)) {
        // we are, __start is larger than its largest child
        return;
    }
    rt::scoped!(
        string,
        top = string::new_move(IterOpsClassicAlgPolicy::__iter_move::<string>(__first.offset(__start)))
    );
    loop {
        // we are not in heap-order, swap the parent with its largest child
        string::assign_move(
            __first.offset(__start),
            IterOpsClassicAlgPolicy::__iter_move::<string>(__first.offset(child)),
        );
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && (*__comp).call_string(__first.offset(child), __first.offset(child.wrapping_add(1)))
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        // check if we are in heap-order
        if (*__comp).call_string(__first.offset(child), &raw const top) {
            break;
        }
    }
    string::assign_move(__first.offset(__start), &raw mut top);
}

#[inline]
pub unsafe fn __sift_down_object_slot_kind(
    __first: *mut ObjectSlotKind,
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
        && (*__comp).call_object_slot_kind(*__first.offset(child), *__first.offset(child.wrapping_add(1)))
    {
        // right-child exists and is greater than left-child
        child = child.wrapping_add(1);
    }
    // check if we are in heap-order
    if (*__comp).call_object_slot_kind(*__first.offset(child), *__first.offset(__start)) {
        // we are, __start is larger than its largest child
        return;
    }
    let top = *IterOpsClassicAlgPolicy::__iter_move::<ObjectSlotKind>(__first.offset(__start));
    loop {
        // we are not in heap-order, swap the parent with its largest child
        *__first.offset(__start) = *IterOpsClassicAlgPolicy::__iter_move::<ObjectSlotKind>(__first.offset(child));
        __start = child;
        if (__len - 2) / 2 < child {
            break;
        }
        // recompute the child based off of the updated parent
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len
            && (*__comp).call_object_slot_kind(*__first.offset(child), *__first.offset(child.wrapping_add(1)))
        {
            // right-child exists and is greater than left-child
            child = child.wrapping_add(1);
        }
        // check if we are in heap-order
        if (*__comp).call_object_slot_kind(*__first.offset(child), top) {
            break;
        }
    }
    *__first.offset(__start) = top;
}

#[inline]
pub unsafe fn __floyd_sift_down_string(__first: *mut string, __comp: *mut LessVoid, __len: isize) -> *mut string {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: isize = 0;
    loop {
        child_i = child_i.offset(child.wrapping_add(1));
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len && (*__comp).call_string(child_i, child_i.add(1)) {
            // right-child exists and is greater than left-child
            child_i = child_i.add(1);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        string::assign_move(hole, IterOpsClassicAlgPolicy::__iter_move::<string>(child_i));
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

#[inline]
pub unsafe fn __floyd_sift_down_object_slot_kind(
    __first: *mut ObjectSlotKind,
    __comp: *mut LessVoid,
    __len: isize,
) -> *mut ObjectSlotKind {
    let mut hole = __first;
    let mut child_i = __first;
    let mut child: isize = 0;
    loop {
        child_i = child_i.offset(child.wrapping_add(1));
        child = 2isize.wrapping_mul(child).wrapping_add(1);
        if child.wrapping_add(1) < __len && (*__comp).call_object_slot_kind(*child_i, *child_i.add(1)) {
            // right-child exists and is greater than left-child
            child_i = child_i.add(1);
            child = child.wrapping_add(1);
        }
        // swap __hole with its largest child
        *hole = *IterOpsClassicAlgPolicy::__iter_move::<ObjectSlotKind>(child_i);
        hole = child_i;
        // if __hole is now a leaf, we're done
        if child > __len.wrapping_sub(2) / 2 {
            return hole;
        }
    }
}

/// x <= y && y <= z
#[inline]
pub unsafe fn __sort3_string(__x: *mut string, __y: *mut string, __z: *mut string, __c: *mut LessVoid) -> bool {
    // if x <= y
    if !(*__c).call_string(__y, __x) {
        // if y <= z
        if !(*__c).call_string(__z, __y) {
            // x <= y && y <= z
            // x <= y && y > z
            return false;
        }
        IterOpsClassicAlgPolicy::iter_swap_string_ref(__y, __z); // x <= z && y < z
        // if x > y
        if (*__c).call_string(__y, __x) {
            IterOpsClassicAlgPolicy::iter_swap_string_ref(__x, __y); // x < y && y <= z
        }
        // x <= y && y < z
        return true;
    }
    // x > y, if y > z
    if (*__c).call_string(__z, __y) {
        IterOpsClassicAlgPolicy::iter_swap_string_ref(__x, __z); // x < y && y < z
        return true;
    }
    IterOpsClassicAlgPolicy::iter_swap_string_ref(__x, __y); // x > y && y <= z
    // x < y && x <= z
    // if y > z
    if (*__c).call_string(__z, __y) {
        IterOpsClassicAlgPolicy::iter_swap_string_ref(__y, __z); // x <= y && y < z
    }
    true
}

#[inline]
pub unsafe fn __sort3_object_slot_kind(
    __x: *mut ObjectSlotKind,
    __y: *mut ObjectSlotKind,
    __z: *mut ObjectSlotKind,
    __c: *mut LessVoid,
) -> bool {
    // if x <= y
    if !(*__c).call_object_slot_kind(*__y, *__x) {
        // if y <= z
        if !(*__c).call_object_slot_kind(*__z, *__y) {
            // x <= y && y <= z
            // x <= y && y > z
            return false;
        }
        IterOpsClassicAlgPolicy::iter_swap::<*mut ObjectSlotKind>(__y, __z); // x <= z && y < z
        // if x > y
        if (*__c).call_object_slot_kind(*__y, *__x) {
            IterOpsClassicAlgPolicy::iter_swap::<*mut ObjectSlotKind>(__x, __y); // x < y && y <= z
        }
        // x <= y && y < z
        return true;
    }
    // x > y, if y > z
    if (*__c).call_object_slot_kind(*__z, *__y) {
        IterOpsClassicAlgPolicy::iter_swap::<*mut ObjectSlotKind>(__x, __z); // x < y && y < z
        return true;
    }
    IterOpsClassicAlgPolicy::iter_swap::<*mut ObjectSlotKind>(__x, __y); // x > y && y <= z
    // x < y && x <= z
    // if y > z
    if (*__c).call_object_slot_kind(*__z, *__y) {
        IterOpsClassicAlgPolicy::iter_swap::<*mut ObjectSlotKind>(__y, __z); // x <= y && y < z
    }
    true
}

#[inline]
pub unsafe fn __sort4_string(
    __x1: *mut string,
    __x2: *mut string,
    __x3: *mut string,
    __x4: *mut string,
    __c: *mut LessVoid,
) {
    __sort3_string(__x1, __x2, __x3, __c);
    if (*__c).call_string(__x4, __x3) {
        IterOpsClassicAlgPolicy::iter_swap_string_ref(__x3, __x4);
        if (*__c).call_string(__x3, __x2) {
            IterOpsClassicAlgPolicy::iter_swap_string_ref(__x2, __x3);
            if (*__c).call_string(__x2, __x1) {
                IterOpsClassicAlgPolicy::iter_swap_string_ref(__x1, __x2);
            }
        }
    }
}

#[inline]
pub unsafe fn __sort4_object_slot_kind(
    __x1: *mut ObjectSlotKind,
    __x2: *mut ObjectSlotKind,
    __x3: *mut ObjectSlotKind,
    __x4: *mut ObjectSlotKind,
    __c: *mut LessVoid,
) {
    __sort3_object_slot_kind(__x1, __x2, __x3, __c);
    if (*__c).call_object_slot_kind(*__x4, *__x3) {
        IterOpsClassicAlgPolicy::iter_swap::<*mut ObjectSlotKind>(__x3, __x4);
        if (*__c).call_object_slot_kind(*__x3, *__x2) {
            IterOpsClassicAlgPolicy::iter_swap::<*mut ObjectSlotKind>(__x2, __x3);
            if (*__c).call_object_slot_kind(*__x2, *__x1) {
                IterOpsClassicAlgPolicy::iter_swap::<*mut ObjectSlotKind>(__x1, __x2);
            }
        }
    }
}

#[inline]
pub unsafe fn __sort5_string(
    __x1: *mut string,
    __x2: *mut string,
    __x3: *mut string,
    __x4: *mut string,
    __x5: *mut string,
    __comp: *mut LessVoid,
) {
    __sort4_string(__x1, __x2, __x3, __x4, __comp);
    if (*__comp).call_string(__x5, __x4) {
        IterOpsClassicAlgPolicy::iter_swap_string_ref(__x4, __x5);
        if (*__comp).call_string(__x4, __x3) {
            IterOpsClassicAlgPolicy::iter_swap_string_ref(__x3, __x4);
            if (*__comp).call_string(__x3, __x2) {
                IterOpsClassicAlgPolicy::iter_swap_string_ref(__x2, __x3);
                if (*__comp).call_string(__x2, __x1) {
                    IterOpsClassicAlgPolicy::iter_swap_string_ref(__x1, __x2);
                }
            }
        }
    }
}

#[inline]
pub unsafe fn __sort5_object_slot_kind(
    __x1: *mut ObjectSlotKind,
    __x2: *mut ObjectSlotKind,
    __x3: *mut ObjectSlotKind,
    __x4: *mut ObjectSlotKind,
    __x5: *mut ObjectSlotKind,
    __comp: *mut LessVoid,
) {
    __sort4_object_slot_kind(__x1, __x2, __x3, __x4, __comp);
    if (*__comp).call_object_slot_kind(*__x5, *__x4) {
        IterOpsClassicAlgPolicy::iter_swap::<*mut ObjectSlotKind>(__x4, __x5);
        if (*__comp).call_object_slot_kind(*__x4, *__x3) {
            IterOpsClassicAlgPolicy::iter_swap::<*mut ObjectSlotKind>(__x3, __x4);
            if (*__comp).call_object_slot_kind(*__x3, *__x2) {
                IterOpsClassicAlgPolicy::iter_swap::<*mut ObjectSlotKind>(__x2, __x3);
                if (*__comp).call_object_slot_kind(*__x2, *__x1) {
                    IterOpsClassicAlgPolicy::iter_swap::<*mut ObjectSlotKind>(__x1, __x2);
                }
            }
        }
    }
}

/// Sort the iterator range [__first, __last) using the comparator __comp using
/// the insertion sort algorithm.
pub unsafe fn __insertion_sort_string(__first: *mut string, __last: *mut string, __comp: *mut LessVoid) {
    if __first == __last {
        return;
    }
    let mut i = __first;
    i = i.add(1);
    while i != __last {
        let mut j = i;
        j = j.sub(1);
        if (*__comp).call_string(i, j) {
            rt::scoped!(string, t = string::new_move(IterOpsClassicAlgPolicy::__iter_move::<string>(i)));
            let mut k = j;
            j = i;
            loop {
                string::assign_move(j, IterOpsClassicAlgPolicy::__iter_move::<string>(k));
                j = k;
                if !(j != __first && {
                    k = k.sub(1);
                    let a = k as *const string;
                    (*__comp).call_string(&raw const t, a)
                }) {
                    break;
                }
            }
            string::assign_move(j, &raw mut t);
        }
        i = i.add(1);
    }
}

pub unsafe fn __insertion_sort_object_slot_kind(
    __first: *mut ObjectSlotKind,
    __last: *mut ObjectSlotKind,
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
        if (*__comp).call_object_slot_kind(*i, *j) {
            let t = *IterOpsClassicAlgPolicy::__iter_move::<ObjectSlotKind>(i);
            let mut k = j;
            j = i;
            loop {
                *j = *IterOpsClassicAlgPolicy::__iter_move::<ObjectSlotKind>(k);
                j = k;
                if !(j != __first && {
                    k = k.sub(1);
                    let p = k as *const ObjectSlotKind;
                    (*__comp).call_object_slot_kind(t, *p)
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
pub unsafe fn __insertion_sort_unguarded_string(__first: *mut string, __last: *mut string, __comp: *mut LessVoid) {
    if __first == __last {
        return;
    }
    let leftmost = __first.sub(1);
    let mut i = __first.add(1);
    while i != __last {
        let mut j = i.sub(1);
        if (*__comp).call_string(i, j) {
            rt::scoped!(string, t = string::new_move(IterOpsClassicAlgPolicy::__iter_move::<string>(i)));
            let mut k = j;
            j = i;
            loop {
                string::assign_move(j, IterOpsClassicAlgPolicy::__iter_move::<string>(k));
                j = k;
                rt::check!(k != leftmost, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:293: libc++ Hardening assertion __k != __leftmost failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
                k = k.sub(1);
                let a = k as *const string;
                if !(*__comp).call_string(&raw const t, a) {
                    break;
                }
            } // No need for bounds check due to the assumption stated above.
            string::assign_move(j, &raw mut t);
        }
        i = i.add(1);
    }
}

pub unsafe fn __insertion_sort_unguarded_object_slot_kind(
    __first: *mut ObjectSlotKind,
    __last: *mut ObjectSlotKind,
    __comp: *mut LessVoid,
) {
    if __first == __last {
        return;
    }
    let leftmost = __first.sub(1);
    let mut i = __first.add(1);
    while i != __last {
        let mut j = i.sub(1);
        if (*__comp).call_object_slot_kind(*i, *j) {
            let t = *IterOpsClassicAlgPolicy::__iter_move::<ObjectSlotKind>(i);
            let mut k = j;
            j = i;
            loop {
                *j = *IterOpsClassicAlgPolicy::__iter_move::<ObjectSlotKind>(k);
                j = k;
                rt::check!(k != leftmost, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:293: libc++ Hardening assertion __k != __leftmost failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
                k = k.sub(1);
                let p = k as *const ObjectSlotKind;
                if !(*__comp).call_object_slot_kind(t, *p) {
                    break;
                }
            } // No need for bounds check due to the assumption stated above.
            *j = t;
        }
        i = i.add(1);
    }
}

pub unsafe fn __insertion_sort_incomplete_string(
    __first: *mut string,
    mut __last: *mut string,
    __comp: *mut LessVoid,
) -> bool {
    match rt::ptr_diff(__last, __first) {
        0 | 1 => return true,
        2 => {
            __last = __last.sub(1);
            let a = __last as *const string;
            if (*__comp).call_string(a, __first) {
                IterOpsClassicAlgPolicy::iter_swap_string_ref(__first, __last);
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
        if (*__comp).call_string(i, j) {
            rt::scoped!(string, t = string::new_move(IterOpsClassicAlgPolicy::__iter_move::<string>(i)));
            let mut k = j;
            j = i;
            loop {
                string::assign_move(j, IterOpsClassicAlgPolicy::__iter_move::<string>(k));
                j = k;
                if !(j != __first && {
                    k = k.sub(1);
                    let a = k as *const string;
                    (*__comp).call_string(&raw const t, a)
                }) {
                    break;
                }
            }
            string::assign_move(j, &raw mut t);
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

pub unsafe fn __insertion_sort_incomplete_object_slot_kind(
    __first: *mut ObjectSlotKind,
    mut __last: *mut ObjectSlotKind,
    __comp: *mut LessVoid,
) -> bool {
    match rt::ptr_diff(__last, __first) {
        0 | 1 => return true,
        2 => {
            __last = __last.sub(1);
            let p = __last as *const ObjectSlotKind;
            let p_2 = __first as *const ObjectSlotKind;
            if (*__comp).call_object_slot_kind(*p, *p_2) {
                IterOpsClassicAlgPolicy::iter_swap::<*mut ObjectSlotKind>(__first, __last);
            }
            return true;
        }
        3 => {
            __sort3_object_slot_kind(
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
            __sort4_object_slot_kind(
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
            __sort5_object_slot_kind(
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
    __sort3_object_slot_kind(__first, __first.add(1), j, __comp);
    let limit: u32 = 8;
    let mut count: u32 = 0;
    let mut i = j.add(1);
    while i != __last {
        if (*__comp).call_object_slot_kind(*i, *j) {
            let t = *IterOpsClassicAlgPolicy::__iter_move::<ObjectSlotKind>(i);
            let mut k = j;
            j = i;
            loop {
                *j = *IterOpsClassicAlgPolicy::__iter_move::<ObjectSlotKind>(k);
                j = k;
                if !(j != __first && {
                    k = k.sub(1);
                    let p = k as *const ObjectSlotKind;
                    (*__comp).call_object_slot_kind(t, *p)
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
pub unsafe fn __partition_with_equals_on_right_string(
    mut __first: *mut string,
    mut __last: *mut string,
    __comp: *mut LessVoid,
) -> pair<*mut string, bool> {
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    rt::scoped!(string, pivot = string::new_move(IterOpsClassicAlgPolicy::__iter_move::<string>(__first)));
    // Find the first element greater or equal to the pivot.  It will be always
    // guarded because __introsort will do the median-of-three before calling
    // this.
    loop {
        __first = __first.add(1);
        rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:603: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
        if !(*__comp).call_string(__first, &raw const pivot) {
            break;
        }
    }
    // Find the last element less than the pivot.
    if begin == __first.sub(1) {
        while __first < __last
            && !{
                __last = __last.sub(1);
                let a = __last as *const string;
                (*__comp).call_string(a, &raw const pivot)
            }
        {}
    } else {
        // Guarded.
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:615: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            __last = __last.sub(1);
            if (*__comp).call_string(__last, &raw const pivot) {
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
        IterOpsClassicAlgPolicy::iter_swap_string_ref(__first, __last);
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:633: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            if !(*__comp).call_string(__first, &raw const pivot) {
                break;
            }
        }
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:638: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            __last = __last.sub(1);
            if (*__comp).call_string(__last, &raw const pivot) {
                break;
            }
        }
    }
    // Move the pivot to its correct position.
    let pivot_pos = __first.sub(1);
    if begin != pivot_pos {
        string::assign_move(begin, IterOpsClassicAlgPolicy::__iter_move::<string>(pivot_pos));
    }
    string::assign_move(pivot_pos, &raw mut pivot);
    make_pair::<*mut string, bool>(pivot_pos, already_partitioned)
}

pub unsafe fn __partition_with_equals_on_right_object_slot_kind(
    mut __first: *mut ObjectSlotKind,
    mut __last: *mut ObjectSlotKind,
    __comp: *mut LessVoid,
) -> pair<*mut ObjectSlotKind, bool> {
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    let pivot = *IterOpsClassicAlgPolicy::__iter_move::<ObjectSlotKind>(__first);
    // Find the first element greater or equal to the pivot.  It will be always
    // guarded because __introsort will do the median-of-three before calling
    // this.
    loop {
        __first = __first.add(1);
        rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:603: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
        if !(*__comp).call_object_slot_kind(*__first, pivot) {
            break;
        }
    }
    // Find the last element less than the pivot.
    if begin == __first.sub(1) {
        while __first < __last
            && !{
                __last = __last.sub(1);
                let p = __last as *const ObjectSlotKind;
                (*__comp).call_object_slot_kind(*p, pivot)
            }
        {}
    } else {
        // Guarded.
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:615: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            __last = __last.sub(1);
            if (*__comp).call_object_slot_kind(*__last, pivot) {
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
        IterOpsClassicAlgPolicy::iter_swap::<*mut ObjectSlotKind>(__first, __last);
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:633: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            if !(*__comp).call_object_slot_kind(*__first, pivot) {
                break;
            }
        }
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:638: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            __last = __last.sub(1);
            if (*__comp).call_object_slot_kind(*__last, pivot) {
                break;
            }
        }
    }
    // Move the pivot to its correct position.
    let pivot_pos = __first.sub(1);
    if begin != pivot_pos {
        *begin = *IterOpsClassicAlgPolicy::__iter_move::<ObjectSlotKind>(pivot_pos);
    }
    *pivot_pos = pivot;
    make_pair::<*mut ObjectSlotKind, bool>(pivot_pos, already_partitioned)
}

/// Similar to the above function.  Elements equivalent to the pivot are put to
/// the left of the pivot.  Returns the iterator to the pivot element.
pub unsafe fn __partition_with_equals_on_left_string(
    mut __first: *mut string,
    mut __last: *mut string,
    __comp: *mut LessVoid,
) -> *mut string {
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    rt::scoped!(string, pivot = string::new_move(IterOpsClassicAlgPolicy::__iter_move::<string>(__first)));
    if (*__comp).call_string(&raw const pivot, __last.sub(1)) {
        // Guarded.
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:669: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            if (*__comp).call_string(&raw const pivot, __first) {
                break;
            }
        }
    } else {
        while {
            __first = __first.add(1);
            __first
        } < __last
            && !(*__comp).call_string(&raw const pivot, __first)
        {}
    }
    if __first < __last {
        // It will be always guarded because __introsort will do the
        // median-of-three before calling this.
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:682: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            __last = __last.sub(1);
            if !(*__comp).call_string(&raw const pivot, __last) {
                break;
            }
        }
    }
    while __first < __last {
        IterOpsClassicAlgPolicy::iter_swap_string_ref(__first, __last);
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:692: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            if (*__comp).call_string(&raw const pivot, __first) {
                break;
            }
        }
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:697: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            __last = __last.sub(1);
            if !(*__comp).call_string(&raw const pivot, __last) {
                break;
            }
        }
    }
    let pivot_pos = __first.sub(1);
    if begin != pivot_pos {
        string::assign_move(begin, IterOpsClassicAlgPolicy::__iter_move::<string>(pivot_pos));
    }
    string::assign_move(pivot_pos, &raw mut pivot);
    __first
}

pub unsafe fn __partition_with_equals_on_left_object_slot_kind(
    mut __first: *mut ObjectSlotKind,
    mut __last: *mut ObjectSlotKind,
    __comp: *mut LessVoid,
) -> *mut ObjectSlotKind {
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    let pivot = *IterOpsClassicAlgPolicy::__iter_move::<ObjectSlotKind>(__first);
    if (*__comp).call_object_slot_kind(pivot, *__last.sub(1)) {
        // Guarded.
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:669: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            if (*__comp).call_object_slot_kind(pivot, *__first) {
                break;
            }
        }
    } else {
        while {
            __first = __first.add(1);
            __first
        } < __last
            && !(*__comp).call_object_slot_kind(pivot, *__first)
        {}
    }
    if __first < __last {
        // It will be always guarded because __introsort will do the
        // median-of-three before calling this.
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:682: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            __last = __last.sub(1);
            if !(*__comp).call_object_slot_kind(pivot, *__last) {
                break;
            }
        }
    }
    while __first < __last {
        IterOpsClassicAlgPolicy::iter_swap::<*mut ObjectSlotKind>(__first, __last);
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:692: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            if (*__comp).call_object_slot_kind(pivot, *__first) {
                break;
            }
        }
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort(c"%s".as_ptr(), c"sort.h:697: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            __last = __last.sub(1);
            if !(*__comp).call_object_slot_kind(pivot, *__last) {
                break;
            }
        }
    }
    let pivot_pos = __first.sub(1);
    if begin != pivot_pos {
        *begin = *IterOpsClassicAlgPolicy::__iter_move::<ObjectSlotKind>(pivot_pos);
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
pub unsafe fn __introsort_string(
    mut __first: *mut string,
    mut __last: *mut string,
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
                let a = __last as *const string;
                if (*__comp).call_string(a, __first) {
                    IterOpsClassicAlgPolicy::iter_swap_string_ref(__first, __last);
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
            __partial_sort_void::<string>(__first, __last, __last, __comp);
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
            IterOpsClassicAlgPolicy::iter_swap_string_ref(__first, __first.offset(half_len));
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
        if !__leftmost && !(*__comp).call_string(__first.sub(1), __first) {
            __first = __partition_with_equals_on_left_string(__first, __last, __comp);
            continue;
        }
        // Use bitset partition only if asked for.
        let ret_: pair<*mut string, bool> = __partition_with_equals_on_right_string(__first, __last, __comp);
        let mut i = ret_.first;
        // [__first, __i) < *__i and *__i <= [__i+1, __last)
        // If we were given a perfect partition, see if insertion sort is quick...
        if ret_.second {
            let fs: bool = __insertion_sort_incomplete_string(__first, i, __comp);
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

pub unsafe fn __introsort_object_slot_kind(
    mut __first: *mut ObjectSlotKind,
    mut __last: *mut ObjectSlotKind,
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
                let p = __last as *const ObjectSlotKind;
                let p_2 = __first as *const ObjectSlotKind;
                if (*__comp).call_object_slot_kind(*p, *p_2) {
                    IterOpsClassicAlgPolicy::iter_swap::<*mut ObjectSlotKind>(__first, __last);
                }
                return;
            }
            3 => {
                __sort3_object_slot_kind(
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
                __sort4_object_slot_kind(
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
                __sort5_object_slot_kind(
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
                __insertion_sort_object_slot_kind(__first, __last, __comp);
            } else {
                __insertion_sort_unguarded_object_slot_kind(__first, __last, __comp);
            }
            return;
        }
        if __depth == 0 {
            // Fallback to heap sort as Introsort suggests.
            __partial_sort_void::<ObjectSlotKind>(__first, __last, __last, __comp);
            return;
        }
        __depth = __depth.wrapping_sub(1);
        let half_len = len / 2;
        // Use Tuckey's ninther technique or median of 3 for pivot selection
        // depending on the length of the range being sorted.
        if len > ninther_threshold {
            __sort3_object_slot_kind(__first, __first.offset(half_len), __last.sub(1), __comp);
            __sort3_object_slot_kind(__first.add(1), __first.offset(half_len - 1), __last.sub(2), __comp);
            __sort3_object_slot_kind(__first.add(2), __first.offset(half_len + 1), __last.sub(3), __comp);
            __sort3_object_slot_kind(
                __first.offset(half_len - 1),
                __first.offset(half_len),
                __first.offset(half_len + 1),
                __comp,
            );
            IterOpsClassicAlgPolicy::iter_swap::<*mut ObjectSlotKind>(__first, __first.offset(half_len));
        } else {
            __sort3_object_slot_kind(__first.offset(half_len), __first, __last.sub(1), __comp);
        }
        // The elements to the left of the current iterator range are already
        // sorted.  If the current iterator range to be sorted is not the
        // leftmost part of the entire iterator range and the pivot is same as
        // the highest element in the range to the left, then we know that all
        // the elements in the range [first, pivot] would be equal to the pivot,
        // assuming the equal elements are put on the left side when
        // partitioned.  This also means that we do not need to sort the left
        // side of the partition.
        if !__leftmost && !(*__comp).call_object_slot_kind(*__first.sub(1), *__first) {
            __first = __partition_with_equals_on_left_object_slot_kind(__first, __last, __comp);
            continue;
        }
        // Use bitset partition only if asked for.
        let ret_: pair<*mut ObjectSlotKind, bool> =
            __partition_with_equals_on_right_object_slot_kind(__first, __last, __comp);
        let mut i = ret_.first;
        // [__first, __i) < *__i and *__i <= [__i+1, __last)
        // If we were given a perfect partition, see if insertion sort is quick...
        if ret_.second {
            let fs: bool = __insertion_sort_incomplete_object_slot_kind(__first, i, __comp);
            if __insertion_sort_incomplete_object_slot_kind(i.add(1), __last, __comp) {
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
pub unsafe fn __sort_heap_string(__first: *mut string, mut __last: *mut string, __comp: *mut LessVoid) {
    let comp_ref = __comp;
    let mut n: isize = rt::ptr_diff(__last, __first);
    while n > 1 {
        __pop_heap_string(__first, __last, comp_ref, n);
        __last = __last.sub(1);
        n -= 1;
    }
}

#[inline]
pub unsafe fn __sort_heap_object_slot_kind(
    __first: *mut ObjectSlotKind,
    mut __last: *mut ObjectSlotKind,
    __comp: *mut LessVoid,
) {
    let comp_ref = __comp;
    let mut n: isize = rt::ptr_diff(__last, __first);
    while n > 1 {
        __pop_heap_object_slot_kind(__first, __last, comp_ref, n);
        __last = __last.sub(1);
        n -= 1;
    }
}

pub unsafe fn __insertion_sort_move(
    mut __first1: __wrap_iter<*mut *const ExternMacro>,
    __last1: __wrap_iter<*mut *const ExternMacro>,
    __first2: *mut *const ExternMacro,
    __comp: *mut NameOverloadsClosure,
) {
    if !eq_wrap_iter::<*const ExternMacro>(__first1, __last1) {
        let mut d: __destruct_n = __destruct_n::new(0);
        rt::scoped!(
            unique_ptr_2<*const ExternMacro, *mut __destruct_n>,
            h = <unique_ptr_2<*const ExternMacro, *mut __destruct_n>>::with_p(__first2, &raw mut d)
        );
        let mut last2 = __first2;
        __construct_at_ptr_3::<*const ExternMacro>(
            last2,
            *IterOpsClassicAlgPolicy::__iter_move_2::<*const ExternMacro>(__first1),
        );
        last2 = last2.add(1);
        while !{
            let p = __wrap_iter::<*mut *const ExternMacro>::inc(&raw mut __first1)
                as *const __wrap_iter<*mut *const ExternMacro>;
            eq_wrap_iter::<*const ExternMacro>(*p, __last1)
        } {
            let mut j2 = last2;
            let mut i2 = j2;
            i2 = i2.sub(1);
            if NameOverloadsClosure::call(__comp, *__first1.deref(), *i2) {
                __construct_at_ptr_3::<*const ExternMacro>(j2, *i2);
                j2 = j2.sub(1);
                while i2 != __first2
                    && NameOverloadsClosure::call(__comp, *__first1.deref(), *{
                        i2 = i2.sub(1);
                        i2
                    })
                {
                    *j2 = *i2;
                    j2 = j2.sub(1);
                }
                *j2 = *IterOpsClassicAlgPolicy::__iter_move_2::<*const ExternMacro>(__first1);
            } else {
                __construct_at_ptr_3::<*const ExternMacro>(
                    j2,
                    *IterOpsClassicAlgPolicy::__iter_move_2::<*const ExternMacro>(__first1),
                );
            }
            last2 = last2.add(1);
        }
        <unique_ptr_2<*const ExternMacro, *mut __destruct_n>>::release(&raw mut h);
    }
}

pub unsafe fn __merge_move_construct(
    mut __first1: __wrap_iter<*mut *const ExternMacro>,
    __last1: __wrap_iter<*mut *const ExternMacro>,
    mut __first2: __wrap_iter<*mut *const ExternMacro>,
    __last2: __wrap_iter<*mut *const ExternMacro>,
    mut __result: *mut *const ExternMacro,
    __comp: *mut NameOverloadsClosure,
) {
    let mut d: __destruct_n = __destruct_n::new(0);
    rt::scoped!(
        unique_ptr_2<*const ExternMacro, *mut __destruct_n>,
        h = <unique_ptr_2<*const ExternMacro, *mut __destruct_n>>::with_p(__result, &raw mut d)
    );
    loop {
        if eq_wrap_iter::<*const ExternMacro>(__first1, __last1) {
            while !eq_wrap_iter::<*const ExternMacro>(__first2, __last2) {
                __construct_at_ptr_3::<*const ExternMacro>(
                    __result,
                    *IterOpsClassicAlgPolicy::__iter_move_2::<*const ExternMacro>(__first2),
                );
                __wrap_iter::<*mut *const ExternMacro>::inc(&raw mut __first2);
                __result = __result.add(1);
            }
            <unique_ptr_2<*const ExternMacro, *mut __destruct_n>>::release(&raw mut h);
            return;
        }
        if eq_wrap_iter::<*const ExternMacro>(__first2, __last2) {
            while !eq_wrap_iter::<*const ExternMacro>(__first1, __last1) {
                __construct_at_ptr_3::<*const ExternMacro>(
                    __result,
                    *IterOpsClassicAlgPolicy::__iter_move_2::<*const ExternMacro>(__first1),
                );
                __wrap_iter::<*mut *const ExternMacro>::inc(&raw mut __first1);
                __result = __result.add(1);
            }
            <unique_ptr_2<*const ExternMacro, *mut __destruct_n>>::release(&raw mut h);
            return;
        }
        if NameOverloadsClosure::call(__comp, *__first2.deref(), *__first1.deref()) {
            __construct_at_ptr_3::<*const ExternMacro>(
                __result,
                *IterOpsClassicAlgPolicy::__iter_move_2::<*const ExternMacro>(__first2),
            );
            __wrap_iter::<*mut *const ExternMacro>::inc(&raw mut __first2);
        } else {
            __construct_at_ptr_3::<*const ExternMacro>(
                __result,
                *IterOpsClassicAlgPolicy::__iter_move_2::<*const ExternMacro>(__first1),
            );
            __wrap_iter::<*mut *const ExternMacro>::inc(&raw mut __first1);
        }
        __result = __result.add(1);
    }
}

pub unsafe fn __stable_sort_move(
    __first1: __wrap_iter<*mut *const ExternMacro>,
    mut __last1: __wrap_iter<*mut *const ExternMacro>,
    __comp: *mut NameOverloadsClosure,
    __len: isize,
    mut __first2: *mut *const ExternMacro,
) {
    match __len {
        0 => return,
        1 => {
            __construct_at_ptr_3::<*const ExternMacro>(
                __first2,
                *IterOpsClassicAlgPolicy::__iter_move_2::<*const ExternMacro>(__first1),
            );
            return;
        }
        2 => {
            let mut d: __destruct_n = __destruct_n::new(0);
            rt::scoped!(
                unique_ptr_2<*const ExternMacro, *mut __destruct_n>,
                h2 = <unique_ptr_2<*const ExternMacro, *mut __destruct_n>>::with_p(__first2, &raw mut d)
            );
            if NameOverloadsClosure::call(
                __comp,
                *(*__wrap_iter::<*mut *const ExternMacro>::dec(&raw mut __last1)).deref(),
                *__first1.deref(),
            ) {
                __construct_at_ptr_3::<*const ExternMacro>(
                    __first2,
                    *IterOpsClassicAlgPolicy::__iter_move_2::<*const ExternMacro>(__last1),
                );
                __first2 = __first2.add(1);
                __construct_at_ptr_3::<*const ExternMacro>(
                    __first2,
                    *IterOpsClassicAlgPolicy::__iter_move_2::<*const ExternMacro>(__first1),
                );
            } else {
                __construct_at_ptr_3::<*const ExternMacro>(
                    __first2,
                    *IterOpsClassicAlgPolicy::__iter_move_2::<*const ExternMacro>(__first1),
                );
                __first2 = __first2.add(1);
                __construct_at_ptr_3::<*const ExternMacro>(
                    __first2,
                    *IterOpsClassicAlgPolicy::__iter_move_2::<*const ExternMacro>(__last1),
                );
            }
            <unique_ptr_2<*const ExternMacro, *mut __destruct_n>>::release(&raw mut h2);
            return;
        }
        _ => {}
    }
    if __len <= 8 {
        __insertion_sort_move(__first1, __last1, __first2, __comp);
        return;
    }
    let l2 = __len / 2;
    let m: __wrap_iter<*mut *const ExternMacro> = __first1.add(l2);
    __stable_sort(__first1, m, __comp, l2, __first2, l2);
    __stable_sort(m, __last1, __comp, __len - l2, __first2.offset(l2), __len - l2);
    __merge_move_construct(__first1, m, m, __last1, __first2, __comp);
}

pub unsafe fn __stable_sort(
    __first: __wrap_iter<*mut *const ExternMacro>,
    mut __last: __wrap_iter<*mut *const ExternMacro>,
    __comp: *mut NameOverloadsClosure,
    __len: isize,
    __buff: *mut *const ExternMacro,
    __buff_size: isize,
) {
    match __len {
        0 | 1 => return,
        2 => {
            if NameOverloadsClosure::call(
                __comp,
                *(*__wrap_iter::<*mut *const ExternMacro>::dec(&raw mut __last)).deref(),
                *__first.deref(),
            ) {
                IterOpsClassicAlgPolicy::iter_swap::<__wrap_iter<*mut *const ExternMacro>>(__first, __last);
            }
            return;
        }
        _ => {}
    }
    if __len <= 128 {
        __insertion_sort_wrap_iter::<*const ExternMacro, NameOverloadsClosure>(__first, __last, __comp);
        return;
    }
    let l2 = __len / 2;
    let m: __wrap_iter<*mut *const ExternMacro> = __first.add(l2);
    if __len <= __buff_size {
        let mut d: __destruct_n = __destruct_n::new(0);
        let _h2 = rt::scoped(<unique_ptr_2<*const ExternMacro, *mut __destruct_n>>::with_p(__buff, &raw mut d));
        __stable_sort_move(__first, m, __comp, l2, __buff);
        __stable_sort_move(m, __last, __comp, __len - l2, __buff.offset(l2));
        __merge_move_assign::<*const ExternMacro, NameOverloadsClosure>(
            __buff,
            __buff.offset(l2),
            __buff.offset(l2),
            __buff.offset(__len),
            __first,
            __comp,
        );
        //         std::__merge<_Compare>(move_iterator<value_type*>(__buff),
        //                                  move_iterator<value_type*>(__buff + __l2),
        //                                  move_iterator<_RandomAccessIterator>(__buff + __l2),
        //                                  move_iterator<_RandomAccessIterator>(__buff + __len),
        //                                  __first, __comp);
        return;
    }
    __stable_sort(__first, m, __comp, l2, __buff, __buff_size);
    __stable_sort(m, __last, __comp, __len - l2, __buff, __buff_size);
    __inplace_merge_first::<*const ExternMacro, NameOverloadsClosure>(
        __first,
        m,
        __last,
        __comp,
        l2,
        __len - l2,
        __buff,
        __buff_size,
    );
}

pub unsafe fn __stable_sort_impl(
    __first: __wrap_iter<*mut *const ExternMacro>,
    __last: __wrap_iter<*mut *const ExternMacro>,
    __comp: *mut NameOverloadsClosure,
) {
    let len: isize = sub_wrap_iter_ptr_ptr::<*const ExternMacro>(__last, __first);
    rt::scoped!(
        unique_ptr_2<*const ExternMacro, __temporary_buffer_deleter<*const ExternMacro>>,
        unique_buf = <unique_ptr_2<*const ExternMacro, __temporary_buffer_deleter<*const ExternMacro>>>::new()
    );
    let mut buf: pair<*mut *const ExternMacro, isize> =
        pair::<*mut *const ExternMacro, isize>::with_t1(std::ptr::null_mut::<*const ExternMacro>(), 0);
    if len > 128 {
        <unique_ptr_2<*const ExternMacro, __temporary_buffer_deleter<*const ExternMacro>>>::assign_move_extern_macro(
            &raw mut unique_buf,
            &mut rt::scoped(__allocate_unique_temporary_buffer(len)).0,
        );
        buf.first = unique_buf.get_2();
        buf.second = (*<unique_ptr_2<*const ExternMacro, __temporary_buffer_deleter<*const ExternMacro>>>::get_deleter(
            &raw mut unique_buf,
        ))
        .__count;
    }
    __stable_sort(__first, __last, __comp, len, buf.first, buf.second);
}

pub unsafe fn stable_sort(
    __first: __wrap_iter<*mut *const ExternMacro>,
    __last: __wrap_iter<*mut *const ExternMacro>,
    mut __comp: NameOverloadsClosure,
) {
    __stable_sort_impl(__first, __last, &raw mut __comp);
}

#[inline]
pub unsafe fn transform_type_optional(
    mut __first: __wrap_iter<*const optional<*const Type>>,
    __last: __wrap_iter<*const optional<*const Type>>,
    mut __result: __wrap_iter<*mut *const Type>,
    __op: GetResultClosure,
) -> __wrap_iter<*mut *const Type> {
    while !eq_wrap_iter_wrap_iter::<optional<*const Type>>(__first, __last) {
        *__result.deref() = GetResultClosure::call(&raw const __op, *__first.deref());
        __wrap_iter::<*const optional<*const Type>>::inc(&raw mut __first);
        __wrap_iter::<*mut *const Type>::inc(&raw mut __result);
    }
    __result
}

#[inline]
pub unsafe fn transform_type_ptr(
    mut __first: __wrap_iter<*const *const Type>,
    __last: __wrap_iter<*const *const Type>,
    mut __result: back_insert_iterator<VectorTypePtr>,
    __op: TransformVectorClosure,
) -> back_insert_iterator<VectorTypePtr> {
    while !eq_wrap_iter_wrap_iter::<*const Type>(__first, __last) {
        back_insert_iterator::<VectorTypePtr>::assign_type(
            back_insert_iterator::<VectorTypePtr>::deref(&raw mut __result),
            TransformVectorClosure::call(&raw const __op, *__first.deref()),
        );
        __wrap_iter::<*const *const Type>::inc(&raw mut __first);
    }
    __result
}

#[inline]
pub unsafe fn transform_function_parameter(
    mut __first: __wrap_iter<*const FunctionParameter>,
    __last: __wrap_iter<*const FunctionParameter>,
    mut __result: back_insert_iterator<vector<string, allocator<string>>>,
    __op: GetParameterNamesClosure,
) -> back_insert_iterator<vector<string, allocator<string>>> {
    while !eq_wrap_iter_wrap_iter::<FunctionParameter>(__first, __last) {
        {
            rt::temp!(t, string);
            GetParameterNamesClosure::call(t.p(), &raw const __op, __first.deref());
            let a = t.live();
            back_insert_iterator::<vector<string, allocator<string>>>::assign_string(
                back_insert_iterator::<vector<string, allocator<string>>>::deref(&raw mut __result),
                a,
            );
        }
        __wrap_iter::<*const FunctionParameter>::inc(&raw mut __first);
    }
    __result
}

#[inline]
pub unsafe fn __unique_copy(
    mut __first: __wrap_iter<*mut i8>,
    __last: __wrap_iter<*mut i8>,
    mut __result: back_insert_iterator<string>,
    __pred: *mut FormatAssertSourceClosure,
    p5: __reread_from_input_tag,
) -> __in_out_result<__wrap_iter<*mut i8>, back_insert_iterator<string>> {
    if !eq_wrap_iter::<i8>(__first, __last) {
        let mut i = __first;
        back_insert_iterator::<string>::assign_copy::<i8>(
            back_insert_iterator::<string>::deref(&raw mut __result),
            *i.deref(),
        );
        while !{
            let p = __wrap_iter::<*mut i8>::inc(&raw mut __first) as *const __wrap_iter<*mut i8>;
            eq_wrap_iter::<i8>(*p, __last)
        } {
            if !FormatAssertSourceClosure::call(__pred, *i.deref(), *__first.deref()) {
                back_insert_iterator::<string>::assign_copy::<i8>(
                    back_insert_iterator::<string>::deref(&raw mut __result),
                    *__first.deref(),
                );
                i = __first;
            }
        }
    }
    __in_out_result::<__wrap_iter<*mut i8>, back_insert_iterator<string>> { __in: __first, __out: __result }
}

#[inline]
pub unsafe fn unique_copy(
    __first: __wrap_iter<*mut i8>,
    __last: __wrap_iter<*mut i8>,
    __result: back_insert_iterator<string>,
    mut __pred: FormatAssertSourceClosure,
) -> back_insert_iterator<string> {
    __unique_copy(__first, __last, __result, &raw mut __pred, rt::zeroed!(__reread_from_input_tag)).__out
}

#[inline]
pub unsafe fn __upper_bound(
    mut __first: __wrap_iter<*mut *const ExternMacro>,
    __last: __wrap_iter<*mut *const ExternMacro>,
    __value: *const *const ExternMacro,
    __comp: *mut NameOverloadsClosure,
    __proj: *mut __identity,
) -> __wrap_iter<*mut *const ExternMacro> {
    let mut len: isize = IterOpsClassicAlgPolicy::distance::<__wrap_iter<*mut *const ExternMacro>>(__first, __last);
    while len != 0 {
        let half_len: isize = __half_positive(len);
        let mut mid: __wrap_iter<*mut *const ExternMacro> =
            IterOpsClassicAlgPolicy::next_mut::<__wrap_iter<*mut *const ExternMacro>>(__first, half_len);
        if __invoke_ref_4::<NameOverloadsClosure, *const ExternMacro, *const ExternMacro, bool>(
            __comp,
            *__value,
            *__invoke_identity::<*mut *const ExternMacro>(*__proj, mid.deref()),
        ) {
            len = half_len;
        } else {
            __first = *__wrap_iter::<*mut *const ExternMacro>::inc(&raw mut mid);
            len = len.wrapping_sub(half_len.wrapping_add(1));
        }
    }
    __first
}
