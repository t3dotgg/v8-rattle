// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__functional/function.h, third_party/libc++/src/include/__functional/invoke.h

use std::marker::PhantomData;
use crate::include::v8_local_handle::MaybeLocal;
use crate::include::v8_value::Value;
use crate::lib::functional::{__is_null, __policy, __policy_func, __policy_storage, function, function_4};
use crate::lib::type_traits::false_type;
use crate::lib::variant::monostate;
use crate::src::builtins::builtins::Builtin;
use crate::src::compiler::code_assembler::CodeAssemblerState;
use crate::src::compiler::linkage::CallDescriptor;
use crate::src::compiler::node::Node;
use crate::src::compiler::node_observer::{NodeObserverObservation, ObservableNodeState};
use crate::src::handles::handles::Handle_2;
use crate::src::objects::code::Code;
use crate::src::zone::zone::Zone;
use crate::test_::common::code_assembler_tester::{
    CodeAssemblerTesterClosure, CodeAssemblerTesterClosure_2, CodeAssemblerTesterClosure_4,
    CodeAssemblerTesterClosure_5, CodeAssemblerTesterClosure_7, CodeAssemblerTesterClosure_8,
};
use crate::test_::shared::copies::lib::format::{HandleReplacementFieldClosure, SubstituteArgIdClosure};
use crate::test_::shared::copies::lib::type_traits::{
    __invoke_i32, __invoke_i64, __invoke_monostate, __invoke_rtf80_handle_replacement_field_closure,
    __invoke_rtf80_substitute_arg_id_closure, __invoke_u32, __invoke_u64,
};
use rt::{Place as _, Ptr, Text as _};

impl __policy_func<unsafe fn(*const __policy_storage, *mut Zone) -> *mut CallDescriptor> {
    pub unsafe fn __call_func_plain_code_assembler_tester_closure_zone(
        p0: *const __policy_storage,
        p1: *mut Zone,
    ) -> *mut CallDescriptor {
        Self::__call_func_with_arg_3::<CodeAssemblerTesterClosure, Ptr<Zone>, _, _, _>(Ptr::new(p0), Ptr::new(p1)).raw()
    }

    pub unsafe fn __call_func_plain_code_assembler_tester_closure_zone_2(
        p0: *const __policy_storage,
        p1: *mut Zone,
    ) -> *mut CallDescriptor {
        Self::__call_func_with_arg_3::<CodeAssemblerTesterClosure_2, Ptr<Zone>, _, _, _>(Ptr::new(p0), Ptr::new(p1))
            .raw()
    }

    #[inline]
    pub unsafe fn construct_from_code_assembler_tester_closure(&self, __f: Ptr<CodeAssemblerTesterClosure>) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_code_assembler_tester_closure_zone);
        self.m().__policy = __policy::__create::<CodeAssemblerTesterClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<CodeAssemblerTesterClosure>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<CodeAssemblerTesterClosure>()).cast::<CodeAssemblerTesterClosure>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_code_assembler_tester_closure_2(&self, __f: Ptr<CodeAssemblerTesterClosure_2>) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_code_assembler_tester_closure_zone_2);
        self.m().__policy = __policy::__create::<CodeAssemblerTesterClosure_2>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<CodeAssemblerTesterClosure_2>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<CodeAssemblerTesterClosure_2>()).cast::<CodeAssemblerTesterClosure_2>(),
                *__f,
            )
            .cast();
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, Builtin, *mut Handle_2<Code>)> {
    pub unsafe fn __call_func_plain_code_assembler_tester_closure_builtin(
        p0: *const __policy_storage,
        p1: Builtin,
        p2: *mut Handle_2<Code>,
    ) {
        Self::__call_func_with_2_args_2::<CodeAssemblerTesterClosure_4, _, _>(Ptr::new(p0), p1, *p2)
    }

    pub unsafe fn __call_func_plain_code_assembler_tester_closure_builtin_2(
        p0: *const __policy_storage,
        p1: Builtin,
        p2: *mut Handle_2<Code>,
    ) {
        Self::__call_func_with_2_args_2::<CodeAssemblerTesterClosure_5, _, _>(Ptr::new(p0), p1, *p2)
    }

    #[inline]
    pub unsafe fn construct_from_code_assembler_tester_closure_4(&self, __f: Ptr<CodeAssemblerTesterClosure_4>) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_code_assembler_tester_closure_builtin);
        self.m().__policy = __policy::__create::<CodeAssemblerTesterClosure_4>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<CodeAssemblerTesterClosure_4>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<CodeAssemblerTesterClosure_4>()).cast::<CodeAssemblerTesterClosure_4>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_code_assembler_tester_closure_5(&self, __f: Ptr<CodeAssemblerTesterClosure_5>) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_code_assembler_tester_closure_builtin_2);
        self.m().__policy = __policy::__create::<CodeAssemblerTesterClosure_5>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<CodeAssemblerTesterClosure_5>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<CodeAssemblerTesterClosure_5>()).cast::<CodeAssemblerTesterClosure_5>(),
                *__f,
            )
            .cast();
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut CodeAssemblerState)> {
    pub unsafe fn __call_func_plain_code_assembler_tester_closure_code_assembler_state(
        p0: *const __policy_storage,
        p1: *mut CodeAssemblerState,
    ) {
        Self::__call_func_with_arg_closure::<CodeAssemblerState>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __call_func_plain_code_assembler_tester_closure_code_assembler_state_2(
        p0: *const __policy_storage,
        p1: *mut CodeAssemblerState,
    ) {
        Self::__call_func_with_arg_closure::<CodeAssemblerState>(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn construct_from_code_assembler_tester_closure_7(&self, __f: Ptr<CodeAssemblerTesterClosure_7>) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_code_assembler_tester_closure_code_assembler_state);
        self.m().__policy = __policy::__create::<CodeAssemblerTesterClosure_7>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            self.__buf.__small.p().cast::<CodeAssemblerTesterClosure_7>();
        } else {
            *self.__buf.__large().m() = rt::operator_new(size_of::<CodeAssemblerTesterClosure_7>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_code_assembler_tester_closure_8(&self, __f: Ptr<CodeAssemblerTesterClosure_8>) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_code_assembler_tester_closure_code_assembler_state_2);
        self.m().__policy = __policy::__create::<CodeAssemblerTesterClosure_8>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            self.__buf.__small.p().cast::<CodeAssemblerTesterClosure_8>();
        } else {
            *self.__buf.__large().m() = rt::operator_new(size_of::<CodeAssemblerTesterClosure_8>());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage) -> usize> {
    #[inline]
    pub unsafe fn new_copy_110(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *const Node, *const ObservableNodeState) -> i32> {
    #[inline]
    pub unsafe fn new_copy_131(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_209(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }

    #[inline]
    pub unsafe fn call_node_observable_node_state(
        &self,
        __args: Ptr<Node>,
        __args_2: Ptr<ObservableNodeState>,
    ) -> NodeObserverObservation {
        NodeObserverObservation::from_raw(rt::known(self.__func)(self.__buf.p().raw(), __args.raw(), __args_2.raw()))
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *const Node)> {
    #[inline]
    pub unsafe fn new_copy_139(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_228(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage) -> MaybeLocal<Value>> {
    #[inline]
    pub unsafe fn destroy_159(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl function_4<*const Node, *const ObservableNodeState, i32> {
    /// function invocation:
    #[inline]
    pub unsafe fn call(&self, __args: Ptr<Node>, __args_2: Ptr<ObservableNodeState>) -> NodeObserverObservation {
        self.__f.call_node_observable_node_state(__args, __args_2)
    }
}

impl rt::Destroy for function<*const __policy_storage, *const Node> {
    #[inline(always)]
    unsafe fn destroy(this: *mut function<*const __policy_storage, *const Node>) {
        function::<*const __policy_storage, *const Node>::destroy(&*this)
    }
}

#[inline]
pub unsafe fn invoke_rtf80_handle_replacement_field_closure(
    __f: Ptr<HandleReplacementFieldClosure>,
    __args: Ptr<rt::f80>,
) {
    __invoke_rtf80_handle_replacement_field_closure(__f, __args);
}

#[inline]
pub unsafe fn invoke_i32(__f: Ptr<SubstituteArgIdClosure>, __args: i32) -> u32 { __invoke_i32(__f, __args) }

#[inline]
pub unsafe fn invoke_rtf80_substitute_arg_id_closure(__f: Ptr<SubstituteArgIdClosure>, __args: Ptr<rt::f80>) -> u32 {
    __invoke_rtf80_substitute_arg_id_closure(__f, __args)
}

#[inline]
pub unsafe fn invoke_i64(__f: Ptr<SubstituteArgIdClosure>, __args: i64) -> u32 { __invoke_i64(__f, __args) }

#[inline]
pub unsafe fn invoke_monostate(__f: Ptr<SubstituteArgIdClosure>, __args: monostate) -> u32 {
    __invoke_monostate(__f, __args)
}

#[inline]
pub unsafe fn invoke_u32(__f: Ptr<SubstituteArgIdClosure>, __args: u32) -> u32 { __invoke_u32(__f, __args) }

#[inline]
pub unsafe fn invoke_u64(__f: Ptr<SubstituteArgIdClosure>, __args: u64) -> u32 { __invoke_u64(__f, __args) }
