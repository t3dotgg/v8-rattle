// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/for_each.h

use crate::lib::__functional::identity::__identity;
use crate::lib::__iterator::reverse_iterator::{__Cr_op_ne_T_T_222_178e3, reverse_iterator};
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_1f82b, __Cr_op_eq_T_T_bc68b, __wrap_iter, __wrap_iter_Local_ptr};
use crate::lib::__type_traits::invoke::__invoke___identity_ref;
use crate::src::compiler::backend::instruction::Instruction;
use crate::src::compiler::backend::instruction_scheduler::{
    InstructionScheduler_Schedule_Lambda_332, InstructionScheduler_Schedule_Lambda_338,
    InstructionScheduler_Schedule_Lambda_350,
};
use crate::src::copies::lib::__type_traits::invoke::{
    __Cr___invoke_Lambda_ref_Instruction_ptr_ref_Lambda_ref_Instruction_ptr_ref_88_041bb,
    __Cr___invoke_Lambda_ref_Instruction_ptr_ref_Lambda_ref_Instruction_ptr_ref_88_60d81,
    __Cr___invoke_Lambda_ref_Instruction_ptr_ref_Lambda_ref_Instruction_ptr_ref_88_92dcf,
    __invoke_Lambda_ref_Local_ref, __invoke_Lambda_ref_f2f5, __invoke_Lambda_ref_f499, __invoke_Lambda_ref_i8_ptr_ref,
};
use crate::src::heap::base::worklist::Worklist_Local;
use crate::src::heap::marking_worklist::{
    ContextWorklistPair, MarkingWorklists_Local_ShareWork_Lambda, MarkingWorklists_Local_ctor_Lambda,
    MarkingWorklists_Print_Lambda,
};
use crate::src::objects::js_plural_rules_internal::ICU4CPluralRulesBackend_PopulateResolvedOptions_Lambda;
use crate::src::objects::tagged::Tagged_HeapObject;

#[inline]
pub unsafe fn __for_each_f7ed(
    mut __first: __wrap_iter<*const *const i8>,
    __last: __wrap_iter<*const *const i8>,
    __func: *mut ICU4CPluralRulesBackend_PopulateResolvedOptions_Lambda,
    __proj: *mut __identity,
) -> __wrap_iter<*const *const i8> {
    while !__Cr_op_eq_T_T_1f82b::<*const i8>(__first, __last) {
        __invoke_Lambda_ref_i8_ptr_ref(
            __func,
            *__invoke___identity_ref::<*const *const i8>(*__proj, __first.op_deref()),
        );
        __wrap_iter::<*const *const i8>::__Cr_op_inc_9f5ff(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __for_each_e7e7(
    mut __first: __wrap_iter<*const ContextWorklistPair>,
    __last: __wrap_iter<*const ContextWorklistPair>,
    __func: *mut MarkingWorklists_Local_ctor_Lambda,
    __proj: *mut __identity,
) -> __wrap_iter<*const ContextWorklistPair> {
    while !__Cr_op_eq_T_T_1f82b::<ContextWorklistPair>(__first, __last) {
        __invoke_Lambda_ref_f499(
            __func,
            *__invoke___identity_ref::<*const ContextWorklistPair>(*__proj, __first.op_deref()),
        );
        __wrap_iter::<*const ContextWorklistPair>::__Cr_op_inc_9f5ff(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __for_each_7d26(
    mut __first: __wrap_iter_Local_ptr,
    __last: __wrap_iter_Local_ptr,
    __func: *mut MarkingWorklists_Local_ShareWork_Lambda,
    __proj: *mut __identity,
) -> __wrap_iter_Local_ptr {
    while !__Cr_op_eq_T_T_bc68b::<Worklist_Local<Tagged_HeapObject, 64>>(__first, __last) {
        __invoke_Lambda_ref_Local_ref(
            __func,
            __invoke___identity_ref::<*mut Worklist_Local<Tagged_HeapObject, 64>>(*__proj, __first.op_deref()),
        );
        __wrap_iter_Local_ptr::__Cr_op_inc_0be8d(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __for_each_51e3(
    mut __first: __wrap_iter<*mut ContextWorklistPair>,
    __last: __wrap_iter<*mut ContextWorklistPair>,
    __func: *mut MarkingWorklists_Print_Lambda,
    __proj: *mut __identity,
) -> __wrap_iter<*mut ContextWorklistPair> {
    while !__Cr_op_eq_T_T_bc68b::<ContextWorklistPair>(__first, __last) {
        __invoke_Lambda_ref_f2f5(
            __func,
            __invoke___identity_ref::<*mut ContextWorklistPair>(*__proj, __first.op_deref()),
        );
        __wrap_iter::<*mut ContextWorklistPair>::__Cr_op_inc_0be8d(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __for_each_251c(
    mut __first: reverse_iterator<*mut *mut Instruction>,
    __last: reverse_iterator<*mut *mut Instruction>,
    __func: *mut InstructionScheduler_Schedule_Lambda_338,
    __proj: *mut __identity,
) -> reverse_iterator<*mut *mut Instruction> {
    while __Cr_op_ne_T_T_222_178e3::<*mut Instruction>(__first, __last) {
        __Cr___invoke_Lambda_ref_Instruction_ptr_ref_Lambda_ref_Instruction_ptr_ref_88_60d81(
            __func,
            *__invoke___identity_ref::<*mut *mut Instruction>(*__proj, __first.__Cr_op_deref_const_71233()),
        );
        reverse_iterator::<*mut *mut Instruction>::__Cr_op_inc_a5871(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __for_each_bed4(
    mut __first: *mut *mut Instruction,
    __last: *mut *mut Instruction,
    __func: *mut InstructionScheduler_Schedule_Lambda_332,
    __proj: *mut __identity,
) -> *mut *mut Instruction {
    while __first != __last {
        __Cr___invoke_Lambda_ref_Instruction_ptr_ref_Lambda_ref_Instruction_ptr_ref_88_92dcf(
            __func,
            *__invoke___identity_ref::<*mut *mut Instruction>(*__proj, __first),
        );
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __for_each_ba36(
    mut __first: *mut *mut Instruction,
    __last: *mut *mut Instruction,
    __func: *mut InstructionScheduler_Schedule_Lambda_350,
    __proj: *mut __identity,
) -> *mut *mut Instruction {
    while __first != __last {
        __Cr___invoke_Lambda_ref_Instruction_ptr_ref_Lambda_ref_Instruction_ptr_ref_88_041bb(
            __func,
            *__invoke___identity_ref::<*mut *mut Instruction>(*__proj, __first),
        );
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn for_each_8bbe(
    __first: __wrap_iter<*const *const i8>,
    __last: __wrap_iter<*const *const i8>,
    mut __f: ICU4CPluralRulesBackend_PopulateResolvedOptions_Lambda,
) -> ICU4CPluralRulesBackend_PopulateResolvedOptions_Lambda {
    let mut proj = rt::room!(__identity);
    __for_each_f7ed(__first, __last, &raw mut __f, &raw mut proj);
    __f
}

#[inline]
pub unsafe fn for_each_143e(
    __first: __wrap_iter<*const ContextWorklistPair>,
    __last: __wrap_iter<*const ContextWorklistPair>,
    mut __f: MarkingWorklists_Local_ctor_Lambda,
) -> MarkingWorklists_Local_ctor_Lambda {
    let mut proj = rt::room!(__identity);
    __for_each_e7e7(__first, __last, &raw mut __f, &raw mut proj);
    __f
}

#[inline]
pub unsafe fn for_each___wrap_iter_Local_ptr_Lambda(
    __first: __wrap_iter_Local_ptr,
    __last: __wrap_iter_Local_ptr,
    mut __f: MarkingWorklists_Local_ShareWork_Lambda,
) -> MarkingWorklists_Local_ShareWork_Lambda {
    let mut proj = rt::room!(__identity);
    __for_each_7d26(__first, __last, &raw mut __f, &raw mut proj);
    __f
}

#[inline]
pub unsafe fn for_each_dc94(
    __first: __wrap_iter<*mut ContextWorklistPair>,
    __last: __wrap_iter<*mut ContextWorklistPair>,
    mut __f: MarkingWorklists_Print_Lambda,
) -> MarkingWorklists_Print_Lambda {
    let mut proj = rt::room!(__identity);
    __for_each_51e3(__first, __last, &raw mut __f, &raw mut proj);
    __f
}

#[inline]
pub unsafe fn for_each_12a2(
    __first: reverse_iterator<*mut *mut Instruction>,
    __last: reverse_iterator<*mut *mut Instruction>,
    mut __f: InstructionScheduler_Schedule_Lambda_338,
) -> InstructionScheduler_Schedule_Lambda_338 {
    let mut proj = rt::room!(__identity);
    __for_each_251c(__first, __last, &raw mut __f, &raw mut proj);
    __f
}

#[inline]
pub unsafe fn __Cr_for_each_Instruction_ptr_ptr_Lambda_Instruction_ptr_ptr_Instruction_ptr_ptr_Lambda__4618f(
    __first: *mut *mut Instruction,
    __last: *mut *mut Instruction,
    mut __f: InstructionScheduler_Schedule_Lambda_332,
) -> InstructionScheduler_Schedule_Lambda_332 {
    let mut proj = rt::room!(__identity);
    __for_each_bed4(__first, __last, &raw mut __f, &raw mut proj);
    __f
}

#[inline]
pub unsafe fn __Cr_for_each_Instruction_ptr_ptr_Lambda_Instruction_ptr_ptr_Instruction_ptr_ptr_Lambda__49e44(
    __first: *mut *mut Instruction,
    __last: *mut *mut Instruction,
    mut __f: InstructionScheduler_Schedule_Lambda_350,
) -> InstructionScheduler_Schedule_Lambda_350 {
    let mut proj = rt::room!(__identity);
    __for_each_ba36(__first, __last, &raw mut __f, &raw mut proj);
    __f
}
