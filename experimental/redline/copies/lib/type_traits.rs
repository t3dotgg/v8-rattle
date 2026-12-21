// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__type_traits/invoke.h

use crate::experimental::redline::commands::minimize_command::{RunClosure, RunClosure_2, RunClosure_3, RunClosure_4};
use crate::experimental::redline::commands::roundtrip_command::HarnessRunClosure;
use crate::experimental::redline::commands::selftest_command::RunSelftestClosure;
use crate::experimental::redline::commands::selftest_selection::UngeneratedKind;
use crate::experimental::redline::commands::shell_command::{
    ShellReduceClosure, ShellReduceClosure_2, ShellReduceClosure_3, ShellReduceClosure_4,
};
use crate::experimental::redline::core_::program::ScopesClosure;
use crate::experimental::redline::engine::fuzzer::{FuzzOneClosure, LaunchClosure, ProcessCrashClosure, StartClosure};
use crate::experimental::redline::exec::reprl::InitializeProcessOnceClosure;
use crate::experimental::redline::generators::generator::Generator;
use crate::experimental::redline::mutators::mutators::PickGeneratorClosure;
use crate::lib::memory::allocator;
use crate::lib::string::string;
use crate::lib::vector::vector;
use rt::{Place as _, Ptr, Text as _};

#[inline]
pub unsafe fn __invoke_run_closure_ref(__args: Ptr<RunClosure_2>, __args_2: Ptr<string>) -> bool {
    __args.call(__args_2)
}

#[inline]
pub unsafe fn __invoke_run_closure_ref_2(__args: Ptr<RunClosure_4>, __args_2: Ptr<string>) -> bool {
    __args.call(__args_2)
}

#[inline]
pub unsafe fn __invoke_run_closure_ref_3(__args: Ptr<RunClosure>, __args_2: Ptr<string>) -> bool {
    __args.call(__args_2)
}

#[inline]
pub unsafe fn __invoke_run_closure_ref_4(__args: Ptr<RunClosure_3>, __args_2: Ptr<string>) -> bool {
    __args.call(__args_2)
}

#[inline]
pub unsafe fn __invoke_run_closure(__args: Ptr<HarnessRunClosure>) { __args.call(); }

#[inline]
pub unsafe fn __invoke_run_selftest_closure(
    ret: Ptr<vector<string, allocator<string>>>,
    __args: Ptr<RunSelftestClosure>,
) {
    __args.call(ret);
}

#[inline]
pub unsafe fn __invoke_ungenerated_kind(
    __args: impl Fn(UngeneratedKind) -> bool + Copy,
    __args_2: UngeneratedKind,
) -> bool {
    __args(__args_2)
}

#[inline]
pub unsafe fn __invoke_reduce_closure(__args: Ptr<ShellReduceClosure>, __args_2: Ptr<string>) -> bool {
    __args.call(__args_2)
}

#[inline]
pub unsafe fn __invoke_reduce_closure_2(__args: Ptr<ShellReduceClosure_2>, __args_2: Ptr<string>) -> bool {
    __args.call(__args_2)
}

#[inline]
pub unsafe fn __invoke_reduce_closure_3(__args: Ptr<ShellReduceClosure_4>, __args_2: Ptr<string>) -> bool {
    __args.call(__args_2)
}

#[inline]
pub unsafe fn __invoke_reduce_closure_4(__args: Ptr<ShellReduceClosure_3>, __args_2: Ptr<string>) -> bool {
    __args.call(__args_2)
}

#[inline]
pub unsafe fn __invoke_scopes_closure(__args: Ptr<ScopesClosure>) { __args.call(); }

#[inline]
pub unsafe fn __invoke_start_closure(ret: Ptr<vector<string, allocator<string>>>, __args: Ptr<StartClosure>) {
    __args.call(ret);
}

#[inline]
pub unsafe fn __invoke_launch_closure(__args: Ptr<LaunchClosure>) { __args.call(); }

#[inline]
pub unsafe fn __invoke_process_crash_closure(__args: Ptr<ProcessCrashClosure>) -> bool { __args.call() }

#[inline]
pub unsafe fn __invoke_fuzz_one_closure(__args: Ptr<FuzzOneClosure>) { __args.call(); }

#[inline]
pub unsafe fn __invoke_initialize_process_once_closure(__args: Ptr<InitializeProcessOnceClosure>) { __args.call(); }

#[inline]
pub unsafe fn __invoke_pick_generator_closure(__args: Ptr<PickGeneratorClosure>, __args_2: Ptr<Generator>) -> bool {
    __args.call(__args_2)
}
