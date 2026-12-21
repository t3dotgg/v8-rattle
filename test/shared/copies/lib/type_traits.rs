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
// From third_party/libc++/src/include/__type_traits/invoke.h, third_party/libc++/src/include/__type_traits/make_unsigned.h

use crate::lib::variant::monostate;
use crate::src::builtins::builtins::Builtin;
use crate::src::compiler::linkage::CallDescriptor;
use crate::src::handles::handles::Handle_2;
use crate::src::objects::code::Code;
use crate::src::zone::zone::Zone;
use crate::test_::common::code_assembler_tester::{
    CodeAssemblerTesterClosure, CodeAssemblerTesterClosure_2, CodeAssemblerTesterClosure_4,
    CodeAssemblerTesterClosure_5,
};
use crate::test_::shared::copies::lib::format::{HandleReplacementFieldClosure, SubstituteArgIdClosure};
use rt::{Place as _, Ptr, Text as _};

#[inline]
pub unsafe fn __invoke_builtin(__args: Ptr<CodeAssemblerTesterClosure_4>, __args_2: Builtin, __args_3: Handle_2<Code>) {
    __args.call(__args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_zone(__args: Ptr<CodeAssemblerTesterClosure>, __args_2: Ptr<Zone>) -> Ptr<CallDescriptor> {
    __args.call(__args_2)
}

#[inline]
pub unsafe fn __invoke_builtin_2(
    __args: Ptr<CodeAssemblerTesterClosure_5>,
    __args_2: Builtin,
    __args_3: Handle_2<Code>,
) {
    __args.call(__args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_zone_2(__args: Ptr<CodeAssemblerTesterClosure_2>, __args_2: Ptr<Zone>) -> Ptr<CallDescriptor> {
    __args.call(__args_2)
}

#[inline]
pub unsafe fn __invoke_rtf80_handle_replacement_field_closure(
    __args: Ptr<HandleReplacementFieldClosure>,
    __args_2: Ptr<rt::f80>,
) {
    __args.call_rtf80(*__args_2);
}

#[inline]
pub unsafe fn __invoke_i32(__args: Ptr<SubstituteArgIdClosure>, __args_2: i32) -> u32 { __args.call_i32(__args_2) }

#[inline]
pub unsafe fn __invoke_rtf80_substitute_arg_id_closure(
    __args: Ptr<SubstituteArgIdClosure>,
    __args_2: Ptr<rt::f80>,
) -> u32 {
    __args.call(*__args_2)
}

#[inline]
pub unsafe fn __invoke_i64(__args: Ptr<SubstituteArgIdClosure>, __args_2: i64) -> u32 { __args.call_i64(__args_2) }

#[inline]
pub unsafe fn __invoke_monostate(__args: Ptr<SubstituteArgIdClosure>, __args_2: monostate) -> u32 {
    __args.call_monostate(__args_2)
}

#[inline]
pub unsafe fn __invoke_u32(__args: Ptr<SubstituteArgIdClosure>, __args_2: u32) -> u32 { __args.call_u32(__args_2) }

#[inline]
pub unsafe fn __invoke_u64(__args: Ptr<SubstituteArgIdClosure>, __args_2: u64) -> u32 { __args.call_u64(__args_2) }

#[inline]
pub unsafe fn __to_unsigned_like(__x: i128) -> u128 { __x as u128 }
