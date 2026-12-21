//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/pair.h

use crate::include::v8_context::Context;
use crate::include::v8_function::Function;
use crate::include::v8_persistent_handle::Global;
use crate::include::v8_script::{Module, ScriptType};
use crate::lib::memory::{shared_ptr, unique_ptr};
use crate::lib::string::string;
use crate::lib::tuple::{get_mut_tuple_ref_2, tuple_0, tuple_1};
use crate::lib::utility::{
    PairIsolateConstFunction, PairStringPairConstCachedData, PairStringPairConstModule, PairStringPairConstObject,
    PairWorkerConst, __integer_sequence, __integer_sequence_0, pair, piecewise_construct_t,
};
use crate::src::base::platform::time::TimeTicks;
use crate::src::d8::d8::{Counter, ModuleType, Worker};
use rt::{Place as _, Ptr, Text as _};

impl PairStringPairConstCachedData {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.second.destroy::<(), (), (), ()>();
        self.first.destroy();
    }

    #[inline]
    pub unsafe fn with_pc_cached_data(
        __pc: piecewise_construct_t,
        mut __first_args: tuple_1<Ptr<pair<string, ScriptType>>>,
        __second_args: tuple_0,
    ) -> Self {
        Self::with_piecewise_construct_t_cached_data(
            __pc,
            __first_args.p(),
            __second_args,
            rt::zeroed!(__integer_sequence_0),
            rt::zeroed!(__integer_sequence),
        )
    }

    #[inline]
    pub unsafe fn with_piecewise_construct_t_cached_data(
        p1: piecewise_construct_t,
        __first_args: Ptr<tuple_1<Ptr<pair<string, ScriptType>>>>,
        __second_args: tuple_0,
        p4: __integer_sequence_0,
        p5: __integer_sequence,
    ) -> Self {
        Self {
            first: pair::<string, ScriptType>::new_copy(get_mut_tuple_ref_2(__first_args)),
            second: unique_ptr::new(),
        }
    }
}

impl PairWorkerConst {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.second.destroy();
        self.first.destroy();
    }

    #[inline]
    pub unsafe fn construct_with_u1(
        &self,
        __u1: shared_ptr<Worker>,
        __u2: Ptr<pair<Global<Context>, Global<Function>>>,
    ) {
        self.m().first = shared_ptr::new_copy(__u1);
        self.second.construct_move(__u2);
    }
}

impl PairIsolateConstFunction {
    #[inline]
    pub unsafe fn destroy(&self) { self.second.destroy(); }
}

impl pair<Global<Module>, string> {
    #[inline]
    pub unsafe fn construct_with_u1(&self, __u1: Ptr<Global<Module>>, __u2: Ptr<string>) {
        self.first.construct_move(__u1);
        self.m().second = string::new_copy(__u2);
    }

    #[inline]
    pub unsafe fn construct_from_pair(&self, __p: Ptr<pair<Global<Module>, string>>) {
        self.first.construct_move(__p.first.p());
        self.m().second = string::new_move(__p.second.p());
    }
}

impl pair<string, Ptr<Counter>> {
    #[inline]
    pub unsafe fn from_pair_copy(__p: Ptr<pair<string, Ptr<Counter>>>) -> Self {
        Self { first: string::new_copy(__p.first.p()), second: __p.second }
    }
}

impl pair<string, f64> {
    #[inline]
    pub unsafe fn with_pc_f64(
        __pc: piecewise_construct_t,
        mut __first_args: tuple_1<Ptr<string>>,
        __second_args: tuple_0,
    ) -> Self {
        Self::with_piecewise_construct_t_f64(
            __pc,
            __first_args.p(),
            __second_args,
            rt::zeroed!(__integer_sequence_0),
            rt::zeroed!(__integer_sequence),
        )
    }

    #[inline]
    pub unsafe fn with_piecewise_construct_t_f64(
        p1: piecewise_construct_t,
        __first_args: Ptr<tuple_1<Ptr<string>>>,
        __second_args: tuple_0,
        p4: __integer_sequence_0,
        p5: __integer_sequence,
    ) -> Self {
        Self { first: string::new_move(get_mut_tuple_ref_2(__first_args)), second: 0.0 }
    }
}

impl pair<Global<Function>, Global<Context>> {
    #[inline]
    pub unsafe fn assign_move_function(&self, __p: Ptr<Self>) -> Ptr<Self> {
        self.first.assign(__p.first.p());
        self.second.assign(__p.second.p());
        self.p()
    }
}

impl pair<string, TimeTicks> {
    #[inline]
    pub unsafe fn with_piecewise_construct_t_0_string(
        p1: piecewise_construct_t,
        __first_args: Ptr<tuple_1<Ptr<string>>>,
        __second_args: Ptr<tuple_1<Ptr<TimeTicks>>>,
        p4: __integer_sequence_0,
        p5: __integer_sequence_0,
    ) -> Self {
        Self { first: string::new_copy(get_mut_tuple_ref_2(__first_args)), second: *get_mut_tuple_ref_2(__second_args) }
    }
}

impl rt::Destroy for PairStringPairConstModule {
    #[inline(always)]
    unsafe fn destroy(this: *mut PairStringPairConstModule) { PairStringPairConstModule::destroy(&*this) }
}

impl rt::Destroy for PairStringPairConstObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut PairStringPairConstObject) { PairStringPairConstObject::destroy(&*this) }
}

impl rt::Destroy for pair<string, Ptr<Counter>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<string, Ptr<Counter>>) { pair::<string, Ptr<Counter>>::destroy(&*this) }
}

impl rt::Destroy for pair<string, ModuleType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<string, ModuleType>) { pair::<string, ModuleType>::destroy(&*this) }
}

impl rt::Destroy for pair<string, ScriptType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<string, ScriptType>) { pair::<string, ScriptType>::destroy(&*this) }
}

impl rt::Destroy for pair<Global<Context>, Global<Function>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<Global<Context>, Global<Function>>) {
        pair::<Global<Context>, Global<Function>>::destroy(&*this)
    }
}

impl rt::Destroy for pair<Global<Function>, Global<Context>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<Global<Function>, Global<Context>>) {
        pair::<Global<Function>, Global<Context>>::destroy(&*this)
    }
}

impl rt::Destroy for pair<Global<Module>, string> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<Global<Module>, string>) { pair::<Global<Module>, string>::destroy(&*this) }
}
