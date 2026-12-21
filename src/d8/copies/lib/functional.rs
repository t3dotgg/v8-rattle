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

use std::marker::PhantomData;
use crate::include::libplatform::libplatform::MessageLoopBehavior;
use crate::include::v8_function_callback::FunctionCallbackInfo;
use crate::include::v8_persistent_handle::Global;
use crate::include::v8_script::Module;
use crate::include::v8_value::Value;
use crate::lib::functional::{__is_null, __policy, __policy_func, __policy_storage, equal_to, function_3};
use crate::lib::type_traits::false_type;
use crate::src::base::once::CallOnceClosure;
use crate::src::d8::copies::lib::type_traits::__invoke;
use crate::src::d8::d8::WorkerTerminateAndWaitClosure;
use crate::src::heap::local_heap::ExecuteMainThreadWhileParkedClosure;
use rt::{Place as _, Ptr, Text as _};

impl __policy_func<unsafe fn(*const __policy_storage)> {
    pub unsafe fn __call_func_plain_call_once_closure_3(p0: *const __policy_storage) {
        Self::__call_func_2::<CallOnceClosure<FunctionCallbackInfo<Value>>>(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn construct_from_call_once_closure_4(&self, __f: Ptr<CallOnceClosure<FunctionCallbackInfo<Value>>>) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_call_once_closure_3);
        self.m().__policy = __policy::__create::<CallOnceClosure<FunctionCallbackInfo<Value>>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<CallOnceClosure<FunctionCallbackInfo<Value>>>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<CallOnceClosure<FunctionCallbackInfo<Value>>>())
                    .cast::<CallOnceClosure<FunctionCallbackInfo<Value>>>(),
                *__f,
            )
            .cast();
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage) -> u8> {
    #[inline]
    pub unsafe fn destroy_217(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }

    #[inline]
    pub unsafe fn call_fn_3(&self) -> MessageLoopBehavior {
        MessageLoopBehavior::from_raw(rt::known(self.__func)(self.__buf.p().raw()))
    }
}

impl function_3<u8> {
    /// function invocation:
    #[inline]
    pub unsafe fn call_fn(&self) -> MessageLoopBehavior { self.__f.call_fn_3() }
}

#[inline]
pub unsafe fn invoke(__f: Ptr<ExecuteMainThreadWhileParkedClosure<WorkerTerminateAndWaitClosure>>) { __invoke(__f); }

impl equal_to<Global<Module>> {
    #[inline]
    pub unsafe fn call_module(self, __x: Ptr<Global<Module>>, __y: Ptr<Global<Module>>) -> bool {
        (*__x).eq(__y.cast())
    }
}
