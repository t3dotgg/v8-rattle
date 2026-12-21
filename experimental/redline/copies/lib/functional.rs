// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__functional/function.h, third_party/libc++/src/include/__functional/operations.h

use std::marker::PhantomData;
use crate::experimental::redline::commands::minimize_command::{RunClosure, RunClosure_2, RunClosure_3, RunClosure_4};
use crate::experimental::redline::commands::selftest_command::RunSelftestClosure;
use crate::experimental::redline::commands::selftest_selection::FakeComponent;
use crate::experimental::redline::commands::shell_command::{
    ShellReduceClosure, ShellReduceClosure_2, ShellReduceClosure_3, ShellReduceClosure_4,
};
use crate::experimental::redline::core_::program::Program;
use crate::experimental::redline::core_::selection::PickRelatedClosure;
use crate::experimental::redline::corpus::corpus::RarityStateEntry;
use crate::experimental::redline::engine::fuzzer::{FuzzOneClosure, ProcessCrashClosure, StartClosure};
use crate::experimental::redline::fast::ast::{Expression, Node, Statement};
use crate::experimental::redline::fast::scope::Scope;
use crate::experimental::redline::generators::codegen::CodeGen;
use crate::experimental::redline::generators::generator::{GenContext, Generator};
use crate::experimental::redline::mutators::mutator::Mutator;
use crate::experimental::redline::mutators::mutators::PickGeneratorClosure;
use crate::lib::functional;
use crate::lib::functional::{
    __is_null, __policy, __policy_func, __policy_func_16, __policy_func_19, __policy_func_99, __policy_storage,
    equal_to, function_2, function_3, less,
};
use crate::lib::memory::allocator;
use crate::lib::string::string;
use crate::lib::string_view::{eq, string_view};
use crate::lib::type_traits::false_type;
use crate::lib::vector::vector;
use rt::{Place as _, Ptr, Text as _};

pub static CREATE_POLICY_RUN_CLOSURE_2: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_run_closure_2),
    __destroy: Some(__policy::__large_destroy_c_run_closure_2),
    __is_null: false,
    __type_info: Ptr::null(),
});

pub static CREATE_POLICY_PICK_RELATED_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_pick_related_closure),
    __destroy: Some(__policy::__large_destroy_c_pick_related_closure_3),
    __is_null: false,
    __type_info: Ptr::null(),
});

pub static CREATE_POLICY_RUN_CLOSURE_3: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_run_closure),
    __destroy: Some(__policy::__large_destroy_c_run_closure),
    __is_null: false,
    __type_info: Ptr::null(),
});

pub static CREATE_POLICY_REDUCE_CLOSURE_3: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_reduce_closure_2),
    __destroy: Some(__policy::__large_destroy_c_reduce_closure_2),
    __is_null: false,
    __type_info: Ptr::null(),
});

pub static CREATE_POLICY_PICK_RELATED_CLOSURE_3: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_pick_related_closure_2),
    __destroy: Some(__policy::__large_destroy_c_pick_related_closure_4),
    __is_null: false,
    __type_info: Ptr::null(),
});

pub static CREATE_POLICY_REDUCE_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_reduce_closure_3),
    __destroy: Some(__policy::__large_destroy_c_reduce_closure_3),
    __is_null: false,
    __type_info: Ptr::null(),
});

pub static CREATE_POLICY_PICK_RELATED_CLOSURE_2: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_pick_related_closure_3),
    __destroy: Some(__policy::__large_destroy_c_pick_related_closure_2),
    __is_null: false,
    __type_info: Ptr::null(),
});

pub static CREATE_POLICY_PICK_RELATED_CLOSURE_4: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_pick_related_closure_4),
    __destroy: Some(__policy::__large_destroy_c_pick_related_closure),
    __is_null: false,
    __type_info: Ptr::null(),
});

pub static CREATE_POLICY_FUZZ_ONE_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_fuzz_one_closure),
    __destroy: Some(__policy::__large_destroy_c_fuzz_one_closure),
    __is_null: false,
    __type_info: Ptr::null(),
});

pub static CREATE_POLICY_REDUCE_CLOSURE_2: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_reduce_closure),
    __destroy: Some(__policy::__large_destroy_c_reduce_closure),
    __is_null: false,
    __type_info: Ptr::null(),
});

pub static CREATE_POLICY_RUN_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_run_closure_3),
    __destroy: Some(__policy::__large_destroy_c_run_closure_3),
    __is_null: false,
    __type_info: Ptr::null(),
});

impl __policy {
    pub unsafe extern "C" fn __large_clone_c_run_closure(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<RunClosure_2>(Ptr::new(p0)).raw()
    }

    pub unsafe extern "C" fn __large_clone_c_run_closure_2(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone_3::<RunClosure>(Ptr::new(p0)).raw()
    }

    pub unsafe extern "C" fn __large_clone_c_run_closure_3(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<RunClosure_3>(Ptr::new(p0)).raw()
    }

    pub unsafe extern "C" fn __large_clone_c_reduce_closure(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone_3::<ShellReduceClosure>(Ptr::new(p0)).raw()
    }

    pub unsafe extern "C" fn __large_clone_c_reduce_closure_2(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone_3::<ShellReduceClosure_2>(Ptr::new(p0)).raw()
    }

    pub unsafe extern "C" fn __large_clone_c_reduce_closure_3(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<ShellReduceClosure_3>(Ptr::new(p0)).raw()
    }

    pub unsafe extern "C" fn __large_clone_c_pick_related_closure_2(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<PickRelatedClosure<Generator>>(Ptr::new(p0)).raw()
    }

    pub unsafe extern "C" fn __large_clone_c_pick_related_closure_4(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<PickRelatedClosure<FakeComponent>>(Ptr::new(p0)).raw()
    }

    pub unsafe extern "C" fn __large_clone_c_pick_related_closure_3(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<PickRelatedClosure<Mutator>>(Ptr::new(p0)).raw()
    }

    pub unsafe extern "C" fn __large_clone_c_pick_related_closure(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<PickRelatedClosure<Program>>(Ptr::new(p0)).raw()
    }

    pub unsafe extern "C" fn __large_clone_c_fuzz_one_closure(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<FuzzOneClosure>(Ptr::new(p0)).raw()
    }

    pub unsafe extern "C" fn __large_destroy_c_run_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<RunClosure_2>(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn __large_destroy_run_closure(__s: Ptr<rt::c_void>) {
        if !__s.cast::<RunClosure>().is_null() {
            __s.cast::<RunClosure>().destroy();
            rt::operator_delete(__s);
        }
    }

    pub unsafe extern "C" fn __large_destroy_c_run_closure_2(p0: *mut rt::c_void) {
        Self::__large_destroy_run_closure(Ptr::new(p0))
    }

    pub unsafe extern "C" fn __large_destroy_c_run_closure_3(p0: *mut rt::c_void) {
        Self::__large_destroy::<RunClosure_3>(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn __large_destroy_reduce_closure(__s: Ptr<rt::c_void>) {
        if !__s.cast::<ShellReduceClosure>().is_null() {
            __s.cast::<ShellReduceClosure>().destroy();
            rt::operator_delete(__s);
        }
    }

    pub unsafe extern "C" fn __large_destroy_c_reduce_closure(p0: *mut rt::c_void) {
        Self::__large_destroy_reduce_closure(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn __large_destroy_reduce_closure_2(__s: Ptr<rt::c_void>) {
        if !__s.cast::<ShellReduceClosure_2>().is_null() {
            __s.cast::<ShellReduceClosure_2>().destroy();
            rt::operator_delete(__s);
        }
    }

    pub unsafe extern "C" fn __large_destroy_c_reduce_closure_2(p0: *mut rt::c_void) {
        Self::__large_destroy_reduce_closure_2(Ptr::new(p0))
    }

    pub unsafe extern "C" fn __large_destroy_c_reduce_closure_3(p0: *mut rt::c_void) {
        Self::__large_destroy::<ShellReduceClosure_3>(Ptr::new(p0))
    }

    pub unsafe extern "C" fn __large_destroy_c_pick_related_closure_2(p0: *mut rt::c_void) {
        Self::__large_destroy::<PickRelatedClosure<Mutator>>(Ptr::new(p0))
    }

    pub unsafe extern "C" fn __large_destroy_c_pick_related_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<PickRelatedClosure<FakeComponent>>(Ptr::new(p0))
    }

    pub unsafe extern "C" fn __large_destroy_c_pick_related_closure_4(p0: *mut rt::c_void) {
        Self::__large_destroy::<PickRelatedClosure<Generator>>(Ptr::new(p0))
    }

    pub unsafe extern "C" fn __large_destroy_c_pick_related_closure_3(p0: *mut rt::c_void) {
        Self::__large_destroy::<PickRelatedClosure<Program>>(Ptr::new(p0))
    }

    pub unsafe extern "C" fn __large_destroy_c_fuzz_one_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<FuzzOneClosure>(Ptr::new(p0))
    }
}

impl __policy_func<unsafe fn(*const __policy_storage) -> bool> {
    pub unsafe fn __empty_func_plain(p0: *const __policy_storage) -> bool { Self::__empty_func_2(Ptr::new(p0)) }

    pub unsafe fn __call_func_plain_process_crash_closure(p0: *const __policy_storage) -> bool {
        Self::__call_func_3::<ProcessCrashClosure>(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn construct_from_process_crash_closure(&self, __f: Ptr<ProcessCrashClosure>) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_process_crash_closure);
        self.m().__policy = __policy::__create::<ProcessCrashClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<ProcessCrashClosure>(), *__f);
        } else {
            *self.__buf.__large().m() =
                rt::new_at(rt::operator_new(size_of::<ProcessCrashClosure>()).cast::<ProcessCrashClosure>(), *__f)
                    .cast();
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *const string) -> bool> {
    pub unsafe fn __empty_func_plain_string(p0: *const __policy_storage, p1: *const string) -> bool {
        Self::__empty_func_3::<Ptr<string>>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __call_func_plain_run_closure_string(p0: *const __policy_storage, p1: *const string) -> bool {
        Self::__call_func_with_arg_4::<RunClosure_2, Ptr<string>>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __call_func_plain_run_closure_string_2(p0: *const __policy_storage, p1: *const string) -> bool {
        Self::__call_func_with_arg_3::<RunClosure_4, Ptr<string>, bool, Ptr<string>, 0>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __call_func_plain_run_closure_string_3(p0: *const __policy_storage, p1: *const string) -> bool {
        Self::__call_func_with_arg_4::<RunClosure, Ptr<string>>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __call_func_plain_run_closure_string_4(p0: *const __policy_storage, p1: *const string) -> bool {
        Self::__call_func_with_arg_4::<RunClosure_3, Ptr<string>>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __call_func_plain_reduce_closure(p0: *const __policy_storage, p1: *const string) -> bool {
        Self::__call_func_with_arg_4::<ShellReduceClosure, Ptr<string>>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __call_func_plain_reduce_closure_2(p0: *const __policy_storage, p1: *const string) -> bool {
        Self::__call_func_with_arg_4::<ShellReduceClosure_2, Ptr<string>>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __call_func_plain_reduce_closure_3(p0: *const __policy_storage, p1: *const string) -> bool {
        Self::__call_func_with_arg_3::<ShellReduceClosure_4, Ptr<string>, bool, Ptr<string>, 0>(
            Ptr::new(p0),
            Ptr::new(p1),
        )
    }

    pub unsafe fn __call_func_plain_reduce_closure_4(p0: *const __policy_storage, p1: *const string) -> bool {
        Self::__call_func_with_arg_4::<ShellReduceClosure_3, Ptr<string>>(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn new_3() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_string),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn construct_from_run_closure(&self, __f: Ptr<RunClosure_2>) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_run_closure_string);
        self.m().__policy = __policy::__create::<RunClosure_2>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(self.__buf.__small.p().cast::<RunClosure_2>(), *__f);
        } else {
            *self.__buf.__large().m() =
                rt::new_at(rt::operator_new(size_of::<RunClosure_2>()).cast::<RunClosure_2>(), *__f).cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_run_closure_2(&self, __f: Ptr<RunClosure_4>) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_run_closure_string_2);
        self.m().__policy = __policy::__create::<RunClosure_4>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<RunClosure_4>(), *__f);
        } else {
            *self.__buf.__large().m() =
                rt::new_at(rt::operator_new(size_of::<RunClosure_4>()).cast::<RunClosure_4>(), *__f).cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_run_closure_3(&self, __f: Ptr<RunClosure>) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_run_closure_string_3);
        self.m().__policy = __policy::__create::<RunClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(self.__buf.__small.p().cast::<RunClosure>(), RunClosure::new_move(__f));
        } else {
            *self.__buf.__large().m() =
                rt::new_at(rt::operator_new(size_of::<RunClosure>()).cast::<RunClosure>(), RunClosure::new_move(__f))
                    .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_run_closure_4(&self, __f: Ptr<RunClosure_3>) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_run_closure_string_4);
        self.m().__policy = __policy::__create::<RunClosure_3>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(self.__buf.__small.p().cast::<RunClosure_3>(), *__f);
        } else {
            *self.__buf.__large().m() =
                rt::new_at(rt::operator_new(size_of::<RunClosure_3>()).cast::<RunClosure_3>(), *__f).cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_reduce_closure(&self, __f: Ptr<ShellReduceClosure>) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_reduce_closure);
        self.m().__policy = __policy::__create::<ShellReduceClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(self.__buf.__small.p().cast::<ShellReduceClosure>(), ShellReduceClosure::new_move(__f));
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<ShellReduceClosure>()).cast::<ShellReduceClosure>(),
                ShellReduceClosure::new_move(__f),
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_reduce_closure_2(&self, __f: Ptr<ShellReduceClosure_2>) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_reduce_closure_2);
        self.m().__policy = __policy::__create::<ShellReduceClosure_2>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(self.__buf.__small.p().cast::<ShellReduceClosure_2>(), ShellReduceClosure_2::new_move(__f));
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<ShellReduceClosure_2>()).cast::<ShellReduceClosure_2>(),
                ShellReduceClosure_2::new_move(__f),
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_reduce_closure_3(&self, __f: Ptr<ShellReduceClosure_4>) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_reduce_closure_3);
        self.m().__policy = __policy::__create::<ShellReduceClosure_4>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<ShellReduceClosure_4>(), *__f);
        } else {
            *self.__buf.__large().m() =
                rt::new_at(rt::operator_new(size_of::<ShellReduceClosure_4>()).cast::<ShellReduceClosure_4>(), *__f)
                    .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_reduce_closure_4(&self, __f: Ptr<ShellReduceClosure_3>) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_reduce_closure_4);
        self.m().__policy = __policy::__create::<ShellReduceClosure_3>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(self.__buf.__small.p().cast::<ShellReduceClosure_3>(), *__f);
        } else {
            *self.__buf.__large().m() =
                rt::new_at(rt::operator_new(size_of::<ShellReduceClosure_3>()).cast::<ShellReduceClosure_3>(), *__f)
                    .cast();
        }
    }

    #[inline]
    pub unsafe fn destroy_7(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *const FakeComponent) -> bool> {
    pub unsafe fn __call_func_plain_pick_related_closure_fake_component(
        p0: *const __policy_storage,
        p1: *const FakeComponent,
    ) -> bool {
        Self::__call_func_with_arg_4::<PickRelatedClosure<FakeComponent>, Ptr<FakeComponent>>(
            Ptr::new(p0),
            Ptr::new(p1),
        )
    }

    #[inline]
    pub unsafe fn construct_from_pick_related_closure(&self, __f: Ptr<PickRelatedClosure<FakeComponent>>) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_pick_related_closure_fake_component);
        self.m().__policy = __policy::__create::<PickRelatedClosure<FakeComponent>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(self.__buf.__small.p().cast::<PickRelatedClosure<FakeComponent>>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<PickRelatedClosure<FakeComponent>>())
                    .cast::<PickRelatedClosure<FakeComponent>>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn destroy_3(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *const Generator) -> bool> {
    pub unsafe fn __call_func_plain_pick_related_closure_generator(
        p0: *const __policy_storage,
        p1: *const Generator,
    ) -> bool {
        Self::__call_func_with_arg_4::<PickRelatedClosure<Generator>, Ptr<Generator>>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __call_func_plain_pick_generator_closure(p0: *const __policy_storage, p1: *const Generator) -> bool {
        Self::__call_func_with_arg_3::<PickGeneratorClosure, Ptr<Generator>, _, _, _>(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn construct_from_pick_related_closure_2(&self, __f: Ptr<PickRelatedClosure<Generator>>) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_pick_related_closure_generator);
        self.m().__policy = __policy::__create::<PickRelatedClosure<Generator>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(self.__buf.__small.p().cast::<PickRelatedClosure<Generator>>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<PickRelatedClosure<Generator>>()).cast::<PickRelatedClosure<Generator>>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_pick_generator_closure(&self, __f: Ptr<PickGeneratorClosure>) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_pick_generator_closure);
        self.m().__policy = __policy::__create::<PickGeneratorClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<PickGeneratorClosure>(), *__f);
        } else {
            *self.__buf.__large().m() =
                rt::new_at(rt::operator_new(size_of::<PickGeneratorClosure>()).cast::<PickGeneratorClosure>(), *__f)
                    .cast();
        }
    }

    #[inline]
    pub unsafe fn destroy_4(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *const Mutator) -> bool> {
    pub unsafe fn __call_func_plain_pick_related_closure_mutator(
        p0: *const __policy_storage,
        p1: *const Mutator,
    ) -> bool {
        Self::__call_func_with_arg_4::<PickRelatedClosure<Mutator>, Ptr<Mutator>>(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn construct_from_pick_related_closure_3(&self, __f: Ptr<PickRelatedClosure<Mutator>>) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_pick_related_closure_mutator);
        self.m().__policy = __policy::__create::<PickRelatedClosure<Mutator>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(self.__buf.__small.p().cast::<PickRelatedClosure<Mutator>>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<PickRelatedClosure<Mutator>>()).cast::<PickRelatedClosure<Mutator>>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn destroy_5(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *const Program) -> bool> {
    pub unsafe fn __call_func_plain_pick_related_closure_program(
        p0: *const __policy_storage,
        p1: *const Program,
    ) -> bool {
        Self::__call_func_with_arg_4::<PickRelatedClosure<Program>, Ptr<Program>>(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn construct_from_pick_related_closure_4(&self, __f: Ptr<PickRelatedClosure<Program>>) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_pick_related_closure_program);
        self.m().__policy = __policy::__create::<PickRelatedClosure<Program>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(self.__buf.__small.p().cast::<PickRelatedClosure<Program>>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<PickRelatedClosure<Program>>()).cast::<PickRelatedClosure<Program>>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn destroy_6(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func_19 {
    pub unsafe fn __call_func_plain_run_selftest_closure(
        p0: *mut vector<string, allocator<string>>,
        p1: *const __policy_storage,
    ) {
        Self::__call_func_12::<RunSelftestClosure>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __call_func_plain_start_closure(
        p0: *mut vector<string, allocator<string>>,
        p1: *const __policy_storage,
    ) {
        Self::__call_func_12::<StartClosure>(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn construct_from_run_selftest_closure(&self, __f: Ptr<RunSelftestClosure>) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_run_selftest_closure);
        self.m().__policy = __policy::__create::<RunSelftestClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<RunSelftestClosure>(), *__f);
        } else {
            *self.__buf.__large().m() =
                rt::new_at(rt::operator_new(size_of::<RunSelftestClosure>()).cast::<RunSelftestClosure>(), *__f).cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_start_closure(&self, __f: Ptr<StartClosure>) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_start_closure);
        self.m().__policy = __policy::__create::<StartClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<StartClosure>(), *__f);
        } else {
            *self.__buf.__large().m() =
                rt::new_at(rt::operator_new(size_of::<StartClosure>()).cast::<StartClosure>(), *__f).cast();
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage)> {
    pub unsafe fn __call_func_plain_fuzz_one_closure(p0: *const __policy_storage) {
        Self::__call_func_5::<FuzzOneClosure>(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn construct_from_fuzz_one_closure(&self, __f: Ptr<FuzzOneClosure>) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_fuzz_one_closure);
        self.m().__policy = __policy::__create::<FuzzOneClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(self.__buf.__small.p().cast::<FuzzOneClosure>(), *__f);
        } else {
            *self.__buf.__large().m() =
                rt::new_at(rt::operator_new(size_of::<FuzzOneClosure>()).cast::<FuzzOneClosure>(), *__f).cast();
        }
    }
}

impl __policy_func_16 {
    #[inline]
    pub unsafe fn new_move_10(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__destroy.is_some() {
            __f.m().__policy = __policy::__create_empty_2();
            __f.m().__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_53(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut Node) -> bool> {
    #[inline]
    pub unsafe fn destroy_13(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func_99 {
    #[inline]
    pub unsafe fn destroy_220(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }

    #[inline]
    pub unsafe fn call_str_str(
        &self,
        __args: Ptr<i8>,
        __args_2: Ptr<i8>,
        __args_3: f64,
        __args_4: u32,
        __args_5: Option<
            unsafe fn(*mut GenContext, *mut CodeGen, *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>) -> bool,
        >,
    ) {
        rt::known(self.__func)(self.__buf.p().raw(), __args.raw(), __args_2.raw(), __args_3, __args_4, __args_5);
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *const Scope, i32)> {
    #[inline]
    pub unsafe fn destroy_222(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage) -> usize> {
    #[inline]
    pub unsafe fn assign_move_fn_2(&self, __f: Ptr<Self>) -> Ptr<Self> {
        self.assign_89(Ptr::null());
        self.m().__buf = __f.__buf;
        self.m().__func = __f.__func;
        self.m().__policy = __f.__policy;
        __f.m().__policy = __policy::__create_empty_2();
        __f.m().__func = None;
        self.p()
    }

    #[inline]
    pub unsafe fn assign_89(&self, p1: Ptr<rt::c_void>) -> Ptr<Self> {
        let p = self.__policy;
        self.m().__policy = __policy::__create_empty_2();
        self.m().__func = None;
        if p.__destroy.is_some() {
            rt::known(p.__destroy)((*self.__buf.__large()).raw());
        }
        self.p()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct function {
    pub __f: __policy_func_99,
}

rt::keeps!(function = unsafe fn(*const __policy_storage, *const i8, *const i8, f64, u32, Option<unsafe fn(*mut GenContext, *mut CodeGen, *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>) -> bool>), __f.__buf, __func, __policy);

impl function_2<*const string> {
    #[inline]
    pub unsafe fn construct_from_run_closure(&self, __f: Ptr<RunClosure>) {
        self.__f.construct_from_run_closure_3(__f);
    }

    #[inline]
    pub unsafe fn construct_from_reduce_closure(&self, __f: Ptr<ShellReduceClosure>) {
        self.__f.construct_from_reduce_closure(__f);
    }

    #[inline]
    pub unsafe fn construct_from_reduce_closure_2(&self, __f: Ptr<ShellReduceClosure_2>) {
        self.__f.construct_from_reduce_closure_2(__f);
    }
}

impl functional::function<*mut vector<string, allocator<string>>> {
    #[inline]
    pub unsafe fn assign_move(&self, __f: Ptr<Self>) -> Ptr<Self> {
        self.__f.assign_move(__f.__f.p());
        self.p()
    }
}

impl function_3<usize> {
    #[inline]
    pub unsafe fn assign_move(&self, __f: Ptr<Self>) -> Ptr<Self> {
        self.__f.assign_move_fn_2(__f.__f.p());
        self.p()
    }
}

impl function {
    #[inline]
    pub unsafe fn destroy(&self) { self.__f.destroy_220(); }

    /// function invocation:
    #[inline]
    pub unsafe fn call(
        &self,
        __args: Ptr<i8>,
        __args_2: Ptr<i8>,
        __args_3: f64,
        __args_4: u32,
        __args_5: Option<
            unsafe fn(*mut GenContext, *mut CodeGen, *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>) -> bool,
        >,
    ) {
        self.__f.call_str_str(__args, __args_2, __args_3, __args_4, __args_5);
    }
}

impl rt::Destroy for functional::function<*mut vector<Ptr<Expression>, allocator<Ptr<Expression>>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut functional::function<*mut vector<Ptr<Expression>, allocator<Ptr<Expression>>>>) {
        <functional::function<*mut vector<Ptr<Expression>, allocator<Ptr<Expression>>>>>::destroy(&*this)
    }
}

impl rt::Destroy for functional::function<*mut vector<string, allocator<string>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut functional::function<*mut vector<string, allocator<string>>>) {
        <functional::function<*mut vector<string, allocator<string>>>>::destroy(&*this)
    }
}

impl rt::Destroy for function {
    #[inline(always)]
    unsafe fn destroy(this: *mut function) { function::destroy(&*this) }
}

impl equal_to<string_view> {
    #[inline]
    pub unsafe fn call_string_view(self, __x: string_view, __y: string_view) -> bool { eq(__x, __y) }
}

impl less<RarityStateEntry> {
    #[inline]
    pub unsafe fn call(self, __x: RarityStateEntry, __y: RarityStateEntry) -> bool { __x.lt(__y) }
}
