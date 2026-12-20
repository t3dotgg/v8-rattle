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
use crate::include::v8_script::ScriptType;
use crate::lib::memory::{UniquePtrCachedData, allocator, shared_ptr};
use crate::lib::string::basic_string;
use crate::lib::tree::{TreeEmplaceUniqueClosureContext, TreeEmplaceUniqueClosureContext_2, TreeIteratorContextGlobalPair};
use crate::lib::tuple::{get_0, tuple, tuple_5};
use crate::lib::utility::{
    IntegerSequence0_3, PairContextGlobalFunction, PairFunction, PairModuleGlobalConst,
    PairStringBasicStringConstCounterPtr, PairStringBasicStringConstF64, PairStringBasicStringModuleType,
    PairStringBasicStringScriptType, PairStringPairConstModule, PairStringPairConstObject, PairWorkerSharedPtrConst,
    PriorityTag1, __integer_sequence, pair, piecewise_construct_t,
};
use crate::src::d8::d8::Worker;

impl pair<PairStringBasicStringScriptType, UniquePtrCachedData> {
    #[inline]
    pub unsafe fn destroy_cached_data(this: *mut Self) {
        UniquePtrCachedData::destroy_2::<()>(&raw mut (*this).second);
        PairStringBasicStringScriptType::destroy_4(&raw mut (*this).first);
    }
}

impl PairWorkerSharedPtrConst {
    #[inline]
    pub unsafe fn destroy_context(this: *mut Self) {
        PairContextGlobalFunction::destroy_6(&raw mut (*this).second);
        <shared_ptr<Worker>>::destroy(&raw mut (*this).first);
    }

    #[inline]
    pub unsafe fn construct_with_u1_context(
        this: *mut Self,
        __u1: shared_ptr<Worker>,
        __u2: *mut PairContextGlobalFunction,
    ) {
        (*this).first = <shared_ptr<Worker>>::new_copy(__u1);
        PairContextGlobalFunction::construct_move_pair_move_2(&raw mut (*this).second, __u2);
    }
}

impl pair<*mut Isolate, PairFunction> {
    #[inline]
    pub unsafe fn destroy_function(this: *mut Self) { PairFunction::destroy_6(&raw mut (*this).second); }

    #[inline]
    pub unsafe fn with_pc_isolate(
        __pc: piecewise_construct_t,
        mut __first_args: tuple<*const *mut Isolate>,
        __second_args: tuple_5,
    ) -> Self {
        Self::with_piecewise_construct_t_isolate(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(IntegerSequence0_3),
            rt::zeroed!(__integer_sequence),
        )
    }

    #[inline]
    pub unsafe fn with_piecewise_construct_t_isolate(
        p1: piecewise_construct_t,
        __first_args: *mut tuple<*const *mut Isolate>,
        __second_args: tuple_5,
        p4: IntegerSequence0_3,
        p5: __integer_sequence,
    ) -> Self {
        Self { first: *get_0::<*const *mut Isolate>(__first_args), second: PairFunction::new() }
    }
}

impl PairStringBasicStringScriptType {
    #[inline]
    pub unsafe fn construct_with_u1_script_type(this: *mut Self, __u1: *mut i8, __u2: *mut ScriptType) {
        <basic_string<i8>>::construct_with_s(&raw mut (*this).first, __u1, rt::zeroed!(allocator<i8>));
        (*this).second = *__u2;
    }
}

impl PairStringBasicStringConstCounterPtr {
    #[inline]
    pub unsafe fn construct_from_string(this: *mut Self, __p: *const PairStringBasicStringConstCounterPtr) {
        <basic_string<i8>>::construct_copy(&raw mut (*this).first, &raw const (*__p).first);
        (*this).second = (*__p).second;
    }
}

impl PairStringBasicStringConstF64 {
    #[inline]
    pub unsafe fn construct_with_pc_f64(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: tuple<*mut basic_string<i8>>,
        __second_args: tuple_5,
    ) {
        Self::construct_with_piecewise_construct_t_f64(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(IntegerSequence0_3),
            rt::zeroed!(__integer_sequence),
        );
    }

    #[inline]
    pub unsafe fn construct_with_piecewise_construct_t_f64(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut tuple<*mut basic_string<i8>>,
        __second_args: tuple_5,
        p4: IntegerSequence0_3,
        p5: __integer_sequence,
    ) {
        <basic_string<i8>>::construct_move(&raw mut (*this).first, get_0::<*mut basic_string<i8>>(__first_args));
        (*this).second = 0.0;
    }
}

impl PairFunction {
    #[inline]
    pub unsafe fn assign_move_function(this: *mut Self, __p: *mut Self) -> *mut Self {
        Global::<Function>::assign(&raw mut (*this).first, &raw mut (*__p).first);
        Global::<Context>::assign(&raw mut (*this).second, &raw mut (*__p).second);
        this
    }
}

impl rt::Destroy for PairStringPairConstModule {
    #[inline(always)]
    unsafe fn destroy(this: *mut PairStringPairConstModule) { PairStringPairConstModule::destroy_5(this) }
}

impl rt::Destroy for PairStringPairConstObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut PairStringPairConstObject) { PairStringPairConstObject::destroy_5(this) }
}

impl rt::Destroy for PairStringBasicStringConstCounterPtr {
    #[inline(always)]
    unsafe fn destroy(this: *mut PairStringBasicStringConstCounterPtr) {
        PairStringBasicStringConstCounterPtr::destroy_4(this)
    }
}

impl rt::Destroy for PairStringBasicStringModuleType {
    #[inline(always)]
    unsafe fn destroy(this: *mut PairStringBasicStringModuleType) { PairStringBasicStringModuleType::destroy_4(this) }
}

impl rt::Destroy for PairStringBasicStringScriptType {
    #[inline(always)]
    unsafe fn destroy(this: *mut PairStringBasicStringScriptType) { PairStringBasicStringScriptType::destroy_4(this) }
}

impl rt::Destroy for PairContextGlobalFunction {
    #[inline(always)]
    unsafe fn destroy(this: *mut PairContextGlobalFunction) { PairContextGlobalFunction::destroy_6(this) }
}

impl rt::Destroy for PairFunction {
    #[inline(always)]
    unsafe fn destroy(this: *mut PairFunction) { PairFunction::destroy_6(this) }
}

impl rt::Destroy for PairModuleGlobalConst {
    #[inline(always)]
    unsafe fn destroy(this: *mut PairModuleGlobalConst) { PairModuleGlobalConst::destroy_6(this) }
}

pub unsafe fn __try_key_extraction_impl(
    p1: PriorityTag1,
    __with_key: TreeEmplaceUniqueClosureContext,
    p3: TreeEmplaceUniqueClosureContext_2,
    __arg1: *const shared_ptr<Worker>,
    __arg2: *mut PairContextGlobalFunction,
) -> pair<TreeIteratorContextGlobalPair, bool> {
    TreeEmplaceUniqueClosureContext::call_worker(&raw const __with_key, __arg1, __arg1, __arg2)
}

/// This function tries extracting the given _KeyT from _Args...
/// If it succeeds to extract the key, it calls the `__with_key` function with the extracted key and all of the
/// arguments. Otherwise it calls the `__without_key` function with all of the arguments.
///
/// Both `__with_key` and `__without_key` must take all arguments by reference.
pub unsafe fn __try_key_extraction(
    __with_key: TreeEmplaceUniqueClosureContext,
    __without_key: TreeEmplaceUniqueClosureContext_2,
    __args: *const shared_ptr<Worker>,
    __args_4: *mut PairContextGlobalFunction,
) -> pair<TreeIteratorContextGlobalPair, bool> {
    __try_key_extraction_impl(rt::zeroed!(PriorityTag1), __with_key, __without_key, __args, __args_4)
}
