// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__functional/function.h, third_party/libc++/src/include/__functional/invoke.h, third_party/libc++/src/include/__functional/operations.h

use crate::include::libplatform::libplatform::MessageLoopBehavior;
use crate::include::v8_function_callback::FunctionCallbackInfo;
use crate::include::v8_persistent_handle::{Global, PersistentBase};
use crate::include::v8_script::Module;
use crate::include::v8_value::Value;
use crate::lib::functional::{__is_null, __policy, __policy_func, __policy_storage, equal_to, function_2};
use crate::lib::type_traits::{__invoke_r_ref_void_2, false_type};
use crate::src::base::once::CallOnceClosure;
use crate::src::d8::copies::lib::type_traits::__invoke;
use crate::src::d8::d8::{
    EmptyMessageQueuesClosure, ShellCompleteMessageLoopClosure, ShellCompleteMessageLoopClosure_2,
    WorkerTerminateAndWaitClosure,
};
use crate::src::heap::local_heap::ExecuteMainThreadWhileParkedClosure;

impl __policy_func<unsafe fn(*const __policy_storage) -> u8> {
    pub unsafe fn __call_func_plain_complete_message_loop_closure(p0: *const __policy_storage) -> u8 {
        Self::__call_func_2::<ShellCompleteMessageLoopClosure>(p0) as u8
    }

    pub unsafe fn __call_func_plain_complete_message_loop_closure_2(p0: *const __policy_storage) -> u8 {
        Self::__call_func_2::<ShellCompleteMessageLoopClosure_2>(p0) as u8
    }

    pub unsafe fn __call_func_plain_empty_message_queues_closure(p0: *const __policy_storage) -> u8 {
        Self::__call_func_2::<EmptyMessageQueuesClosure>(p0) as u8
    }

    #[inline]
    pub unsafe fn construct_from_complete_message_loop_closure(
        this: *mut Self,
        __f: *mut ShellCompleteMessageLoopClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const ShellCompleteMessageLoopClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_complete_message_loop_closure);
        (*this).__policy = __policy::__create::<ShellCompleteMessageLoopClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut ShellCompleteMessageLoopClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<ShellCompleteMessageLoopClosure>()) as *mut ShellCompleteMessageLoopClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_complete_message_loop_closure_2(
        this: *mut Self,
        __f: *mut ShellCompleteMessageLoopClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const ShellCompleteMessageLoopClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_complete_message_loop_closure_2);
        (*this).__policy = __policy::__create::<ShellCompleteMessageLoopClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut ShellCompleteMessageLoopClosure_2;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<ShellCompleteMessageLoopClosure_2>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_empty_message_queues_closure(this: *mut Self, __f: *mut EmptyMessageQueuesClosure) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const EmptyMessageQueuesClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_empty_message_queues_closure);
        (*this).__policy = __policy::__create::<EmptyMessageQueuesClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut EmptyMessageQueuesClosure;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<EmptyMessageQueuesClosure>());
        }
    }

    #[inline]
    pub unsafe fn destroy_216(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn call_fn_2(this: *const Self) -> MessageLoopBehavior {
        MessageLoopBehavior::from_raw(rt::known((*this).__func)(&raw const (*this).__buf))
    }
}

impl __policy_func<unsafe fn(*const __policy_storage)> {
    #[inline]
    pub unsafe fn __call_func_call_once_closure_4(__buf: *const __policy_storage) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut CallOnceClosure<*mut FunctionCallbackInfo<Value>>;
        __invoke_r_ref_void_2::<
            *mut CallOnceClosure<*mut FunctionCallbackInfo<Value>>,
            CallOnceClosure<*mut FunctionCallbackInfo<Value>>,
        >(func);
    }

    #[inline]
    pub unsafe fn construct_from_call_once_closure_4(
        this: *mut Self,
        __f: *mut CallOnceClosure<*mut FunctionCallbackInfo<Value>>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const CallOnceClosure<*mut FunctionCallbackInfo<Value>>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_call_once_closure_4);
        (*this).__policy = __policy::__create::<CallOnceClosure<*mut FunctionCallbackInfo<Value>>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut CallOnceClosure<*mut FunctionCallbackInfo<Value>>, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CallOnceClosure<*mut FunctionCallbackInfo<Value>>>())
                    as *mut CallOnceClosure<*mut FunctionCallbackInfo<Value>>,
                *__f,
            ) as *mut rt::c_void;
        }
    }
}

impl function_2<u8> {
    /// function invocation:
    #[inline]
    pub unsafe fn call_fn(this: *const Self) -> MessageLoopBehavior {
        __policy_func::<unsafe fn(*const __policy_storage) -> u8>::call_fn_2(&raw const (*this).__f)
    }
}

#[inline]
pub unsafe fn invoke(__f: *mut ExecuteMainThreadWhileParkedClosure<WorkerTerminateAndWaitClosure>) { __invoke(__f); }

impl equal_to<Global<Module>> {
    #[inline]
    pub unsafe fn call(self, __x: *const Global<Module>, __y: *const Global<Module>) -> bool {
        PersistentBase::<Module>::eq(__x as *const PersistentBase<Module>, __y as *const PersistentBase<Module>)
    }
}
