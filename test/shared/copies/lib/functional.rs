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

use crate::include::v8_local_handle::MaybeLocal;
use crate::include::v8_value::Value;
use crate::lib::functional::{__is_null, __policy, __policy_func, __policy_storage, function, function_4};
use crate::lib::type_traits::{__invoke_r_2, false_type};
use crate::lib::variant::monostate;
use crate::src::builtins::builtins::Builtin;
use crate::src::compiler::code_assembler::CodeAssemblerState;
use crate::src::compiler::linkage::CallDescriptor;
use crate::src::compiler::node::Node;
use crate::src::compiler::node_observer::{NodeObserverObservation, ObservableNodeState};
use crate::src::handles::handles::Handle;
use crate::src::objects::code::Code;
use crate::src::zone::zone::Zone;
use crate::test_::common::code_assembler_tester::{
    CodeAssemblerTesterClosure_2, CodeAssemblerTesterClosure_3, CodeAssemblerTesterClosure_4,
    CodeAssemblerTesterClosure_5, CodeAssemblerTesterClosure_7, CodeAssemblerTesterClosure_8,
};
use crate::test_::shared::copies::lib::format::{HandleReplacementFieldClosure, SubstituteArgIdClosure};
use crate::test_::shared::copies::lib::type_traits::{
    __invoke_i32, __invoke_i64, __invoke_monostate, __invoke_rtf80_handle_replacement_field_closure, __invoke_u32,
    __invoke_u64,
};

impl __policy_func<unsafe fn(*const __policy_storage, *mut Zone) -> *mut CallDescriptor> {
    #[inline]
    pub unsafe fn __call_func_code_assembler_tester_closure_zone(
        __buf: *const __policy_storage,
        __args: *mut Zone,
    ) -> *mut CallDescriptor {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut CodeAssemblerTesterClosure_2;
        __invoke_r_2::<
            *mut CodeAssemblerTesterClosure_2,
            *mut Zone,
            *mut CallDescriptor,
            CodeAssemblerTesterClosure_2,
            *mut Zone,
            0,
        >(func, __args)
    }

    #[inline]
    pub unsafe fn __call_func_code_assembler_tester_closure_zone_2(
        __buf: *const __policy_storage,
        __args: *mut Zone,
    ) -> *mut CallDescriptor {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut CodeAssemblerTesterClosure_3;
        __invoke_r_2::<
            *mut CodeAssemblerTesterClosure_3,
            *mut Zone,
            *mut CallDescriptor,
            CodeAssemblerTesterClosure_3,
            *mut Zone,
            0,
        >(func, __args)
    }

    #[inline]
    pub unsafe fn construct_from_code_assembler_tester_closure(
        this: *mut Self,
        __f: *mut CodeAssemblerTesterClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const CodeAssemblerTesterClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_code_assembler_tester_closure_zone);
        (*this).__policy = __policy::__create::<CodeAssemblerTesterClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut CodeAssemblerTesterClosure_2, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CodeAssemblerTesterClosure_2>()) as *mut CodeAssemblerTesterClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_code_assembler_tester_closure_2(
        this: *mut Self,
        __f: *mut CodeAssemblerTesterClosure_3,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const CodeAssemblerTesterClosure_3>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_code_assembler_tester_closure_zone_2);
        (*this).__policy = __policy::__create::<CodeAssemblerTesterClosure_3>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut CodeAssemblerTesterClosure_3, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CodeAssemblerTesterClosure_3>()) as *mut CodeAssemblerTesterClosure_3,
                *__f,
            ) as *mut rt::c_void;
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, Builtin, *mut Handle<Code>)> {
    pub unsafe fn __call_func_plain_code_assembler_tester_closure(
        p0: *const __policy_storage,
        p1: Builtin,
        p2: *mut Handle<Code>,
    ) {
        Self::__call_func_5::<Builtin, Handle<Code>, CodeAssemblerTesterClosure_4>(p0, p1, *p2)
    }

    pub unsafe fn __call_func_plain_code_assembler_tester_closure_2(
        p0: *const __policy_storage,
        p1: Builtin,
        p2: *mut Handle<Code>,
    ) {
        Self::__call_func_5::<Builtin, Handle<Code>, CodeAssemblerTesterClosure_5>(p0, p1, *p2)
    }

    #[inline]
    pub unsafe fn construct_from_code_assembler_tester_closure_4(
        this: *mut Self,
        __f: *mut CodeAssemblerTesterClosure_4,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const CodeAssemblerTesterClosure_4>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_code_assembler_tester_closure);
        (*this).__policy = __policy::__create::<CodeAssemblerTesterClosure_4>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut CodeAssemblerTesterClosure_4, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CodeAssemblerTesterClosure_4>()) as *mut CodeAssemblerTesterClosure_4,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_code_assembler_tester_closure_5(
        this: *mut Self,
        __f: *mut CodeAssemblerTesterClosure_5,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const CodeAssemblerTesterClosure_5>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_code_assembler_tester_closure_2);
        (*this).__policy = __policy::__create::<CodeAssemblerTesterClosure_5>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut CodeAssemblerTesterClosure_5, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CodeAssemblerTesterClosure_5>()) as *mut CodeAssemblerTesterClosure_5,
                *__f,
            ) as *mut rt::c_void;
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut CodeAssemblerState)> {
    #[inline]
    pub unsafe fn __call_func_code_assembler_tester_closure_code_assembler_state(
        __buf: *const __policy_storage,
        __args: *mut CodeAssemblerState,
    ) {
    }

    #[inline]
    pub unsafe fn __call_func_code_assembler_tester_closure_code_assembler_state_2(
        __buf: *const __policy_storage,
        __args: *mut CodeAssemblerState,
    ) {
    }

    #[inline]
    pub unsafe fn construct_from_code_assembler_tester_closure_7(
        this: *mut Self,
        __f: *mut CodeAssemblerTesterClosure_7,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const CodeAssemblerTesterClosure_7>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_code_assembler_tester_closure_code_assembler_state);
        (*this).__policy = __policy::__create::<CodeAssemblerTesterClosure_7>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut CodeAssemblerTesterClosure_7;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<CodeAssemblerTesterClosure_7>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_code_assembler_tester_closure_8(
        this: *mut Self,
        __f: *mut CodeAssemblerTesterClosure_8,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const CodeAssemblerTesterClosure_8>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_code_assembler_tester_closure_code_assembler_state_2);
        (*this).__policy = __policy::__create::<CodeAssemblerTesterClosure_8>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut CodeAssemblerTesterClosure_8;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<CodeAssemblerTesterClosure_8>());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage) -> usize> {
    #[inline]
    pub unsafe fn new_copy_110(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *const Node, *const ObservableNodeState) -> i32> {
    #[inline]
    pub unsafe fn new_copy_131(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_208(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn call_node(
        this: *const Self,
        __args: *const Node,
        __args_2: *const ObservableNodeState,
    ) -> NodeObserverObservation {
        NodeObserverObservation::from_raw(rt::known((*this).__func)(&raw const (*this).__buf, __args, __args_2))
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *const Node)> {
    #[inline]
    pub unsafe fn new_copy_139(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_225(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage) -> MaybeLocal<Value>> {
    #[inline]
    pub unsafe fn destroy_159(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl function_4<*const Node, *const ObservableNodeState, i32> {
    /// function invocation:
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __args: *const Node,
        __args_2: *const ObservableNodeState,
    ) -> NodeObserverObservation {
        __policy_func::<unsafe fn(*const __policy_storage, *const Node, *const ObservableNodeState) -> i32>::call_node(
            &raw const (*this).__f,
            __args,
            __args_2,
        )
    }
}

impl rt::Destroy for function<*const __policy_storage, *const Node> {
    #[inline(always)]
    unsafe fn destroy(this: *mut function<*const __policy_storage, *const Node>) {
        function::<*const __policy_storage, *const Node>::destroy(this)
    }
}

#[inline]
pub unsafe fn invoke_rtf80(__f: *mut HandleReplacementFieldClosure, __args: *mut rt::f80) {
    __invoke_rtf80_handle_replacement_field_closure(__f, __args);
}

#[inline]
pub unsafe fn invoke_i32(__f: *mut SubstituteArgIdClosure, __args: i32) -> u32 { __invoke_i32(__f, __args) }

#[inline]
pub unsafe fn invoke_i64(__f: *mut SubstituteArgIdClosure, __args: i64) -> u32 { __invoke_i64(__f, __args) }

#[inline]
pub unsafe fn invoke_monostate(__f: *mut SubstituteArgIdClosure, __args: monostate) -> u32 {
    __invoke_monostate(__f, __args)
}

#[inline]
pub unsafe fn invoke_u32(__f: *mut SubstituteArgIdClosure, __args: u32) -> u32 { __invoke_u32(__f, __args) }

#[inline]
pub unsafe fn invoke_u64(__f: *mut SubstituteArgIdClosure, __args: u64) -> u32 { __invoke_u64(__f, __args) }
