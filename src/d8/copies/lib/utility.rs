//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/pair.h, third_party/libc++/src/include/__utility/try_key_extraction.h

use crate::include::v8_context::Context;
use crate::include::v8_function::Function;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_persistent_handle::Global;
use crate::include::v8_script::{CachedData, Module, ScriptType};
use crate::lib::memory::{allocator, default_delete, shared_ptr, unique_ptr};
use crate::lib::string::string;
use crate::lib::tree::TreeIteratorWorker;
use crate::lib::tuple::{get_mut_tuple_ref_2, get_mut_tuple_ref_3, tuple_0, tuple_1, tuple_1_2};
use crate::lib::utility::{
    PairIsolateConstFunction, PairIsolateTreeIteratorFunction, PairStringPairConstCachedData,
    PairStringPairConstModule, PairStringPairConstObject, PairStringPairValueTypeCachedData,
    PairStringPairValueTypeModule, PairStringPairValueTypeObject, PairStringValueTypeTimeTicks, PairU32ValueTypeU32,
    PairWorkerConst, PairWorkerValueType, __integer_sequence, __integer_sequence_0, __priority_tag_1, pair,
    piecewise_construct_t,
};
use crate::src::base::platform::time::TimeTicks;
use crate::src::d8::d8::{Counter, ModuleType, Worker};

impl PairStringPairConstCachedData {
    #[inline]
    pub unsafe fn destroy_cached_data(this: *mut Self) {
        unique_ptr::<CachedData, default_delete<CachedData>>::destroy_2::<()>(&raw mut (*this).second);
        pair::destroy_2(&raw mut (*this).first);
    }
}

impl PairWorkerConst {
    #[inline]
    pub unsafe fn destroy_context(this: *mut Self) {
        pair::destroy_3(&raw mut (*this).second);
        shared_ptr::destroy(&raw mut (*this).first);
    }

    #[inline]
    pub unsafe fn construct_with_u1_worker(
        this: *mut Self,
        __u1: shared_ptr<Worker>,
        __u2: *mut pair<Global<Context>, Global<Function>>,
    ) {
        (*this).first = shared_ptr::new_copy(__u1);
        pair::construct_move_global_pair_move(&raw mut (*this).second, __u2);
    }
}

impl PairIsolateConstFunction {
    #[inline]
    pub unsafe fn destroy_function(this: *mut Self) { pair::destroy_3(&raw mut (*this).second); }

    #[inline]
    pub unsafe fn with_pc_function(
        __pc: piecewise_construct_t,
        mut __first_args: tuple_1<*const *mut Isolate>,
        __second_args: tuple_0,
    ) -> Self {
        Self::with_piecewise_construct_t_function(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_0),
            rt::zeroed!(__integer_sequence),
        )
    }

    #[inline]
    pub unsafe fn with_piecewise_construct_t_function(
        p1: piecewise_construct_t,
        __first_args: *mut tuple_1<*const *mut Isolate>,
        __second_args: tuple_0,
        p4: __integer_sequence_0,
        p5: __integer_sequence,
    ) -> Self {
        Self { first: *get_mut_tuple_ref_2(__first_args), second: pair::new() }
    }
}

impl pair<string, ScriptType> {
    #[inline]
    pub unsafe fn with_u1_i8_ptr(__u1: *mut i8, __u2: *mut ScriptType) -> Self {
        Self { first: string::with_value(__u1, rt::zeroed!(allocator<i8>)), second: *__u2 }
    }
}

impl pair<string, *mut Counter> {
    #[inline]
    pub unsafe fn from_pair_copy(__p: *const pair<string, *mut Counter>) -> Self {
        Self { first: string::new_copy(&raw const (*__p).first), second: (*__p).second }
    }
}

impl pair<Global<Module>, string> {
    #[inline]
    pub unsafe fn construct_from_pair(this: *mut Self, __p: *mut pair<Global<Module>, string>) {
        Global::construct_move(&raw mut (*this).first, &raw mut (*__p).first);
        (*this).second = string::new_move(&raw mut (*__p).second);
    }
}

impl pair<string, f64> {
    #[inline]
    pub unsafe fn with_pc_f64(
        __pc: piecewise_construct_t,
        mut __first_args: tuple_1_2<*mut string>,
        __second_args: tuple_0,
    ) -> Self {
        Self::with_piecewise_construct_t_f64(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_0),
            rt::zeroed!(__integer_sequence),
        )
    }

    #[inline]
    pub unsafe fn with_piecewise_construct_t_f64(
        p1: piecewise_construct_t,
        __first_args: *mut tuple_1_2<*mut string>,
        __second_args: tuple_0,
        p4: __integer_sequence_0,
        p5: __integer_sequence,
    ) -> Self {
        Self { first: string::new_move(get_mut_tuple_ref_3(__first_args)), second: 0.0 }
    }
}

impl pair<Global<Function>, Global<Context>> {
    #[inline]
    pub unsafe fn assign_move_function(this: *mut Self, __p: *mut Self) -> *mut Self {
        Global::assign(&raw mut (*this).first, &raw mut (*__p).first);
        Global::assign(&raw mut (*this).second, &raw mut (*__p).second);
        this
    }
}

impl rt::Destroy for PairStringPairConstModule {
    #[inline(always)]
    unsafe fn destroy(this: *mut PairStringPairConstModule) { PairStringPairConstModule::destroy_4(this) }
}

impl rt::Destroy for PairStringPairConstObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut PairStringPairConstObject) { PairStringPairConstObject::destroy_4(this) }
}

impl rt::Destroy for pair<string, *mut Counter> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<string, *mut Counter>) { pair::destroy_2(this) }
}

impl rt::Destroy for pair<string, ModuleType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<string, ModuleType>) { pair::destroy_2(this) }
}

impl rt::Destroy for pair<string, ScriptType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<string, ScriptType>) { pair::destroy_2(this) }
}

impl rt::Destroy for pair<Global<Context>, Global<Function>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<Global<Context>, Global<Function>>) { pair::destroy_3(this) }
}

impl rt::Destroy for pair<Global<Function>, Global<Context>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<Global<Function>, Global<Context>>) { pair::destroy_3(this) }
}

impl rt::Destroy for pair<Global<Module>, string> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<Global<Module>, string>) { pair::destroy_3(this) }
}

pub unsafe fn __try_key_extraction_impl(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const shared_ptr<Worker>, *mut shared_ptr<Worker>) -> pair<TreeIteratorWorker, bool> + Copy,
    p3: impl Fn(*mut shared_ptr<Worker>) -> pair<TreeIteratorWorker, bool> + Copy,
    __arg: *mut shared_ptr<Worker>,
) -> pair<TreeIteratorWorker, bool> {
    __with_key(__arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_string(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const pair<string, ModuleType>, *mut PairStringPairConstModule) -> PairStringPairValueTypeModule
    + Copy,
    p3: impl Fn(*mut PairStringPairConstModule) -> PairStringPairValueTypeModule + Copy,
    __arg: *mut PairStringPairConstModule,
) -> PairStringPairValueTypeModule {
    __with_key(&raw const (*__arg).first, __arg)
}

pub unsafe fn __try_key_extraction_impl_string_2(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const pair<string, ModuleType>, *mut PairStringPairConstObject) -> PairStringPairValueTypeObject
    + Copy,
    p3: impl Fn(*mut PairStringPairConstObject) -> PairStringPairValueTypeObject + Copy,
    __arg: *mut PairStringPairConstObject,
) -> PairStringPairValueTypeObject {
    __with_key(&raw const (*__arg).first, __arg)
}

pub unsafe fn __try_key_extraction_impl_copy(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const shared_ptr<Worker>,
        *const shared_ptr<Worker>,
        *mut pair<Global<Context>, Global<Function>>,
    ) -> PairWorkerValueType
    + Copy,
    p3: impl Fn(*const shared_ptr<Worker>, *mut pair<Global<Context>, Global<Function>>) -> PairWorkerValueType + Copy,
    __arg1: *const shared_ptr<Worker>,
    __arg2: *mut pair<Global<Context>, Global<Function>>,
) -> PairWorkerValueType {
    __with_key(__arg1, __arg1, __arg2)
}

pub unsafe fn __try_key_extraction_impl_piecewise_construct_t_string_pair(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const pair<string, ScriptType>,
        *const piecewise_construct_t,
        *mut tuple_1<*const pair<string, ScriptType>>,
        *mut tuple_0,
    ) -> PairStringPairValueTypeCachedData
    + Copy,
    p3: impl Fn(
        *const piecewise_construct_t,
        *mut tuple_1<*const pair<string, ScriptType>>,
        *mut tuple_0,
    ) -> PairStringPairValueTypeCachedData
    + Copy,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_1<*const pair<string, ScriptType>>,
    __tuple2: *mut tuple_0,
) -> PairStringPairValueTypeCachedData {
    __with_key(get_mut_tuple_ref_2(__tuple1), __pc, __tuple1, __tuple2)
}

pub unsafe fn __try_key_extraction_impl_piecewise_construct_t_string_basic_string(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const string,
        *const piecewise_construct_t,
        *mut tuple_1<*const string>,
        *mut tuple_1_2<*mut TimeTicks>,
    ) -> PairStringValueTypeTimeTicks
    + Copy,
    p3: impl Fn(
        *const piecewise_construct_t,
        *mut tuple_1<*const string>,
        *mut tuple_1_2<*mut TimeTicks>,
    ) -> PairStringValueTypeTimeTicks
    + Copy,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_1<*const string>,
    __tuple2: *mut tuple_1_2<*mut TimeTicks>,
) -> PairStringValueTypeTimeTicks {
    __with_key(get_mut_tuple_ref_2(__tuple1), __pc, __tuple1, __tuple2)
}

pub unsafe fn __try_key_extraction_impl_piecewise_construct_t_u32(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const u32, piecewise_construct_t, *mut tuple_1_2<*mut u32>, tuple_0) -> PairU32ValueTypeU32 + Copy,
    p3: impl Fn(piecewise_construct_t, tuple_1_2<*mut u32>, tuple_0) -> PairU32ValueTypeU32 + Copy,
    __pc: piecewise_construct_t,
    __tuple1: *mut tuple_1_2<*mut u32>,
    __tuple2: tuple_0,
) -> PairU32ValueTypeU32 {
    __with_key(get_mut_tuple_ref_3(__tuple1), __pc, __tuple1, __tuple2)
}

pub unsafe fn __try_key_extraction_impl_piecewise_construct_t_isolate(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const *mut Isolate,
        *const piecewise_construct_t,
        *mut tuple_1<*const *mut Isolate>,
        *mut tuple_0,
    ) -> PairIsolateTreeIteratorFunction
    + Copy,
    p3: impl Fn(
        *const piecewise_construct_t,
        *mut tuple_1<*const *mut Isolate>,
        *mut tuple_0,
    ) -> PairIsolateTreeIteratorFunction
    + Copy,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_1<*const *mut Isolate>,
    __tuple2: *mut tuple_0,
) -> PairIsolateTreeIteratorFunction {
    __with_key(get_mut_tuple_ref_2(__tuple1), __pc, __tuple1, __tuple2)
}
