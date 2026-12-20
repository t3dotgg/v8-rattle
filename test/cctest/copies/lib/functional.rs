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
// From third_party/libc++/src/include/__functional/function.h, third_party/libc++/src/include/__functional/hash.h

use crate::include::v8_context::Context;
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_message::Message;
use crate::include::v8_value::Value;
use crate::lib::functional;
use crate::lib::functional::{
    __hash_impl, __policy, __policy_func, __policy_func_113, __policy_func_132, __policy_func_144, __policy_func_159,
    __policy_func_64, __policy_func_67, __policy_func_69, __policy_func_70, __policy_func_71, __policy_func_91,
    __policy_func_95, __policy_func_96, __policy_func_97, __policy_func_98, __policy_storage, function,
};
use crate::lib::type_traits::{
    __invoke_r, __invoke_r_isize_test_fast_api_calls_string_closure, __invoke_r_ref_2, __invoke_r_usize,
    __invoke_r_void, __invoke_r_void_3, integral_constant,
};
use crate::lib::typeinfo::type_info;
use crate::src::codegen::code_stub_assembler::CodeStubAssembler;
use crate::src::codegen::tnode::{IntPtrT, TNode};
use crate::src::compiler::node::Node;
use crate::src::compiler::node_observer::{NodeObserverObservation, ObservableNodeState};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::Handle;
use crate::src::objects::dictionary::NameDictionary;
use crate::src::objects::objects::Object;
use crate::src::objects::ordered_hash_table::{OrderedHashMap, OrderedHashSet, OrderedNameDictionary};
use crate::src::objects::smi::Smi;
use crate::src::objects::union::UnionHeapNumberBigInt;
use crate::test_::cctest::copies::lib::type_traits::{__invoke_r_f32, __invoke_r_f64, __invoke_r_u32};
use crate::test_::cctest::test_api::{
    TestDeepFreezesJSApiObjectWithDelegateClosure, TestDeepFreezesJSApiObjectWithDelegateClosure_2,
    TestDeepFreezesJSApiObjectWithDelegateClosure_3, TestFastApiCallsStringClosure, TestFastApiCallsStringClosure_10,
    TestFastApiCallsStringClosure_11, TestFastApiCallsStringClosure_12, TestFastApiCallsStringClosure_13,
    TestFastApiCallsStringClosure_14, TestFastApiCallsStringClosure_15, TestFastApiCallsStringClosure_16,
    TestFastApiCallsStringClosure_17, TestFastApiCallsStringClosure_18, TestFastApiCallsStringClosure_19,
    TestFastApiCallsStringClosure_2, TestFastApiCallsStringClosure_20, TestFastApiCallsStringClosure_21,
    TestFastApiCallsStringClosure_22, TestFastApiCallsStringClosure_23, TestFastApiCallsStringClosure_24,
    TestFastApiCallsStringClosure_25, TestFastApiCallsStringClosure_26, TestFastApiCallsStringClosure_27,
    TestFastApiCallsStringClosure_28, TestFastApiCallsStringClosure_29, TestFastApiCallsStringClosure_3,
    TestFastApiCallsStringClosure_30, TestFastApiCallsStringClosure_31, TestFastApiCallsStringClosure_32,
    TestFastApiCallsStringClosure_4, TestFastApiCallsStringClosure_5, TestFastApiCallsStringClosure_6,
    TestFastApiCallsStringClosure_7, TestFastApiCallsStringClosure_8, TestFastApiCallsStringClosure_9,
    TestMessageGetEndColumnClosure, TestMessageGetEndPositionClosure, TestMessageGetLineNumberClosure,
    TestMessageGetSourceClosure, TestMessageGetSourceLineClosure, TestMessageGetStartColumnClosure,
    TestMessageGetStartPositionClosure,
};
use crate::test_::cctest::test_code_stub_assembler::{
    CallFunctionWithStackPointerChecksClosure, TestAllocateNameDictionaryClosure, TestAllocateNameDictionaryClosure_2,
    TestAllocateOrderedHashMapClosure, TestAllocateOrderedHashMapClosure_2, TestAllocateOrderedHashSetClosure,
    TestAllocateOrderedHashSetClosure_2, TestAllocateOrderedNameDictionaryClosure,
    TestAllocateOrderedNameDictionaryClosure_2, TestArgumentsForEachClosure,
};
use crate::test_::cctest::test_disasm_regex_helper::{
    Closure, Closure_2, RegexParser, TestRegexParserMultiLinesClosure, TestRegexParserMultiLinesClosure_2,
    TestRegexParserMultiLinesClosure_3, TestRegexParserSingleLinesClosure, TestRegexParserSingleLinesClosure_10,
    TestRegexParserSingleLinesClosure_11, TestRegexParserSingleLinesClosure_12, TestRegexParserSingleLinesClosure_2,
    TestRegexParserSingleLinesClosure_3, TestRegexParserSingleLinesClosure_4, TestRegexParserSingleLinesClosure_5,
    TestRegexParserSingleLinesClosure_6, TestRegexParserSingleLinesClosure_7, TestRegexParserSingleLinesClosure_8,
    TestRegexParserSingleLinesClosure_9,
};
use crate::test_::cctest::test_js_to_wasm::{
    FastJSWasmCallTesterCompileRunWithJSWasmCallNodeObserverClosure,
    FastJSWasmCallTesterCompileRunWithJSWasmCallNodeObserverClosure_2,
};
use crate::test_::cctest::torque::test_torque::TestTestRunLazyTwiceClosure;

pub unsafe fn __is_null(__ptr: Option<unsafe fn() -> MaybeLocal<Value>>) -> bool { !__ptr.is_some() }

pub static CREATE_POLICY: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_call_function_with_stack_pointer_checks_closure),
    __destroy: Some(__policy::__large_destroy_c_call_function_with_stack_pointer_checks_closure),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

impl __policy {
    pub unsafe extern "C" fn __large_clone_c_call_function_with_stack_pointer_checks_closure(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<CallFunctionWithStackPointerChecksClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_call_function_with_stack_pointer_checks_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<CallFunctionWithStackPointerChecksClosure>(p0)
    }
}

impl __policy_func<unsafe fn(*const __policy_storage) -> bool> {
    #[inline]
    pub unsafe fn __call_func_test_fast_api_calls_string_closure(__buf: *const __policy_storage) -> bool {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestFastApiCallsStringClosure_5;
        __invoke_r::<*mut TestFastApiCallsStringClosure_5, bool, TestFastApiCallsStringClosure_5>(func)
    }

    #[inline]
    pub unsafe fn __call_func_test_fast_api_calls_string_closure_2(__buf: *const __policy_storage) -> bool {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestFastApiCallsStringClosure_6;
        __invoke_r::<*mut TestFastApiCallsStringClosure_6, bool, TestFastApiCallsStringClosure_6>(func)
    }

    #[inline]
    pub unsafe fn construct_from_test_fast_api_calls_string_closure(
        this: *mut Self,
        __f: *mut TestFastApiCallsStringClosure_5,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const TestFastApiCallsStringClosure_5>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_fast_api_calls_string_closure);
        (*this).__policy = __policy::__create::<TestFastApiCallsStringClosure_5>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut TestFastApiCallsStringClosure_5;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<TestFastApiCallsStringClosure_5>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_fast_api_calls_string_closure_2(
        this: *mut Self,
        __f: *mut TestFastApiCallsStringClosure_6,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const TestFastApiCallsStringClosure_6>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_fast_api_calls_string_closure_2);
        (*this).__policy = __policy::__create::<TestFastApiCallsStringClosure_6>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut TestFastApiCallsStringClosure_6;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<TestFastApiCallsStringClosure_6>());
        }
    }

    #[inline]
    pub unsafe fn new_copy(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }
}

impl __policy_func<unsafe fn(*const __policy_storage) -> f64> {
    #[inline]
    pub unsafe fn __call_func_test_fast_api_calls_string_closure(__buf: *const __policy_storage) -> f64 {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestFastApiCallsStringClosure_3;
        __invoke_r_f64(func)
    }

    #[inline]
    pub unsafe fn __call_func_test_fast_api_calls_string_closure_2(__buf: *const __policy_storage) -> f64 {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestFastApiCallsStringClosure_16;
        __invoke_r::<*mut TestFastApiCallsStringClosure_16, f64, TestFastApiCallsStringClosure_16>(func)
    }

    #[inline]
    pub unsafe fn __call_func_test_fast_api_calls_string_closure_3(__buf: *const __policy_storage) -> f64 {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestFastApiCallsStringClosure_17;
        __invoke_r::<*mut TestFastApiCallsStringClosure_17, f64, TestFastApiCallsStringClosure_17>(func)
    }

    #[inline]
    pub unsafe fn __call_func_test_fast_api_calls_string_closure_4(__buf: *const __policy_storage) -> f64 {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestFastApiCallsStringClosure_18;
        __invoke_r::<*mut TestFastApiCallsStringClosure_18, f64, TestFastApiCallsStringClosure_18>(func)
    }

    #[inline]
    pub unsafe fn __call_func_test_fast_api_calls_string_closure_5(__buf: *const __policy_storage) -> f64 {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestFastApiCallsStringClosure_19;
        __invoke_r::<*mut TestFastApiCallsStringClosure_19, f64, TestFastApiCallsStringClosure_19>(func)
    }

    #[inline]
    pub unsafe fn construct_from_test_fast_api_calls_string_closure(
        this: *mut Self,
        __f: *mut TestFastApiCallsStringClosure_3,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const TestFastApiCallsStringClosure_3>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_fast_api_calls_string_closure);
        (*this).__policy = __policy::__create::<TestFastApiCallsStringClosure_3>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut TestFastApiCallsStringClosure_3;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<TestFastApiCallsStringClosure_3>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_fast_api_calls_string_closure_2(
        this: *mut Self,
        __f: *mut TestFastApiCallsStringClosure_16,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const TestFastApiCallsStringClosure_16>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_fast_api_calls_string_closure_2);
        (*this).__policy = __policy::__create::<TestFastApiCallsStringClosure_16>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut TestFastApiCallsStringClosure_16;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<TestFastApiCallsStringClosure_16>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_fast_api_calls_string_closure_3(
        this: *mut Self,
        __f: *mut TestFastApiCallsStringClosure_17,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const TestFastApiCallsStringClosure_17>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_fast_api_calls_string_closure_3);
        (*this).__policy = __policy::__create::<TestFastApiCallsStringClosure_17>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut TestFastApiCallsStringClosure_17;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<TestFastApiCallsStringClosure_17>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_fast_api_calls_string_closure_4(
        this: *mut Self,
        __f: *mut TestFastApiCallsStringClosure_18,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const TestFastApiCallsStringClosure_18>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_fast_api_calls_string_closure_4);
        (*this).__policy = __policy::__create::<TestFastApiCallsStringClosure_18>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut TestFastApiCallsStringClosure_18;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<TestFastApiCallsStringClosure_18>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_fast_api_calls_string_closure_5(
        this: *mut Self,
        __f: *mut TestFastApiCallsStringClosure_19,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const TestFastApiCallsStringClosure_19>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_fast_api_calls_string_closure_5);
        (*this).__policy = __policy::__create::<TestFastApiCallsStringClosure_19>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut TestFastApiCallsStringClosure_19;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<TestFastApiCallsStringClosure_19>());
        }
    }

    #[inline]
    pub unsafe fn new_copy(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage) -> f32> {
    #[inline]
    pub unsafe fn __call_func_test_fast_api_calls_string_closure(__buf: *const __policy_storage) -> f32 {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestFastApiCallsStringClosure_2;
        __invoke_r_f32(func)
    }

    #[inline]
    pub unsafe fn __call_func_test_fast_api_calls_string_closure_2(__buf: *const __policy_storage) -> f32 {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestFastApiCallsStringClosure_12;
        __invoke_r::<*mut TestFastApiCallsStringClosure_12, f32, TestFastApiCallsStringClosure_12>(func)
    }

    #[inline]
    pub unsafe fn __call_func_test_fast_api_calls_string_closure_3(__buf: *const __policy_storage) -> f32 {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestFastApiCallsStringClosure_13;
        __invoke_r::<*mut TestFastApiCallsStringClosure_13, f32, TestFastApiCallsStringClosure_13>(func)
    }

    #[inline]
    pub unsafe fn __call_func_test_fast_api_calls_string_closure_4(__buf: *const __policy_storage) -> f32 {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestFastApiCallsStringClosure_14;
        __invoke_r::<*mut TestFastApiCallsStringClosure_14, f32, TestFastApiCallsStringClosure_14>(func)
    }

    #[inline]
    pub unsafe fn __call_func_test_fast_api_calls_string_closure_5(__buf: *const __policy_storage) -> f32 {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestFastApiCallsStringClosure_15;
        __invoke_r::<*mut TestFastApiCallsStringClosure_15, f32, TestFastApiCallsStringClosure_15>(func)
    }

    #[inline]
    pub unsafe fn construct_from_test_fast_api_calls_string_closure(
        this: *mut Self,
        __f: *mut TestFastApiCallsStringClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const TestFastApiCallsStringClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_fast_api_calls_string_closure);
        (*this).__policy = __policy::__create::<TestFastApiCallsStringClosure_2>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut TestFastApiCallsStringClosure_2;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<TestFastApiCallsStringClosure_2>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_fast_api_calls_string_closure_2(
        this: *mut Self,
        __f: *mut TestFastApiCallsStringClosure_12,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const TestFastApiCallsStringClosure_12>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_fast_api_calls_string_closure_2);
        (*this).__policy = __policy::__create::<TestFastApiCallsStringClosure_12>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut TestFastApiCallsStringClosure_12;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<TestFastApiCallsStringClosure_12>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_fast_api_calls_string_closure_3(
        this: *mut Self,
        __f: *mut TestFastApiCallsStringClosure_13,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const TestFastApiCallsStringClosure_13>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_fast_api_calls_string_closure_3);
        (*this).__policy = __policy::__create::<TestFastApiCallsStringClosure_13>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut TestFastApiCallsStringClosure_13;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<TestFastApiCallsStringClosure_13>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_fast_api_calls_string_closure_4(
        this: *mut Self,
        __f: *mut TestFastApiCallsStringClosure_14,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const TestFastApiCallsStringClosure_14>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_fast_api_calls_string_closure_4);
        (*this).__policy = __policy::__create::<TestFastApiCallsStringClosure_14>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut TestFastApiCallsStringClosure_14;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<TestFastApiCallsStringClosure_14>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_fast_api_calls_string_closure_5(
        this: *mut Self,
        __f: *mut TestFastApiCallsStringClosure_15,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const TestFastApiCallsStringClosure_15>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_fast_api_calls_string_closure_5);
        (*this).__policy = __policy::__create::<TestFastApiCallsStringClosure_15>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut TestFastApiCallsStringClosure_15;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<TestFastApiCallsStringClosure_15>());
        }
    }

    #[inline]
    pub unsafe fn new_copy(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage) -> i32> {
    #[inline]
    pub unsafe fn __call_func_test_fast_api_calls_string_closure(__buf: *const __policy_storage) -> i32 {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestFastApiCallsStringClosure_7;
        __invoke_r::<*mut TestFastApiCallsStringClosure_7, i32, TestFastApiCallsStringClosure_7>(func)
    }

    #[inline]
    pub unsafe fn __call_func_test_fast_api_calls_string_closure_2(__buf: *const __policy_storage) -> i32 {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestFastApiCallsStringClosure_8;
        __invoke_r::<*mut TestFastApiCallsStringClosure_8, i32, TestFastApiCallsStringClosure_8>(func)
    }

    #[inline]
    pub unsafe fn __call_func_test_fast_api_calls_string_closure_3(__buf: *const __policy_storage) -> i32 {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestFastApiCallsStringClosure_9;
        __invoke_r::<*mut TestFastApiCallsStringClosure_9, i32, TestFastApiCallsStringClosure_9>(func)
    }

    #[inline]
    pub unsafe fn construct_from_test_fast_api_calls_string_closure(
        this: *mut Self,
        __f: *mut TestFastApiCallsStringClosure_7,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const TestFastApiCallsStringClosure_7>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_fast_api_calls_string_closure);
        (*this).__policy = __policy::__create::<TestFastApiCallsStringClosure_7>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut TestFastApiCallsStringClosure_7;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<TestFastApiCallsStringClosure_7>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_fast_api_calls_string_closure_2(
        this: *mut Self,
        __f: *mut TestFastApiCallsStringClosure_8,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const TestFastApiCallsStringClosure_8>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_fast_api_calls_string_closure_2);
        (*this).__policy = __policy::__create::<TestFastApiCallsStringClosure_8>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut TestFastApiCallsStringClosure_8;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<TestFastApiCallsStringClosure_8>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_fast_api_calls_string_closure_3(
        this: *mut Self,
        __f: *mut TestFastApiCallsStringClosure_9,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const TestFastApiCallsStringClosure_9>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_fast_api_calls_string_closure_3);
        (*this).__policy = __policy::__create::<TestFastApiCallsStringClosure_9>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut TestFastApiCallsStringClosure_9;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<TestFastApiCallsStringClosure_9>());
        }
    }

    #[inline]
    pub unsafe fn new_copy(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage) -> isize> {
    #[inline]
    pub unsafe fn __call_func_test_fast_api_calls_string_closure(__buf: *const __policy_storage) -> isize {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestFastApiCallsStringClosure_28;
        __invoke_r_isize_test_fast_api_calls_string_closure::<TestFastApiCallsStringClosure_28>(func)
    }

    #[inline]
    pub unsafe fn __call_func_test_fast_api_calls_string_closure_2(__buf: *const __policy_storage) -> isize {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestFastApiCallsStringClosure_20;
        __invoke_r::<*mut TestFastApiCallsStringClosure_20, isize, TestFastApiCallsStringClosure_20>(func)
    }

    #[inline]
    pub unsafe fn __call_func_test_fast_api_calls_string_closure_3(__buf: *const __policy_storage) -> isize {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestFastApiCallsStringClosure_21;
        __invoke_r::<*mut TestFastApiCallsStringClosure_21, isize, TestFastApiCallsStringClosure_21>(func)
    }

    #[inline]
    pub unsafe fn __call_func_test_fast_api_calls_string_closure_4(__buf: *const __policy_storage) -> isize {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestFastApiCallsStringClosure_29;
        __invoke_r_isize_test_fast_api_calls_string_closure::<TestFastApiCallsStringClosure_29>(func)
    }

    #[inline]
    pub unsafe fn __call_func_test_fast_api_calls_string_closure_5(__buf: *const __policy_storage) -> isize {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestFastApiCallsStringClosure_22;
        __invoke_r::<*mut TestFastApiCallsStringClosure_22, isize, TestFastApiCallsStringClosure_22>(func)
    }

    #[inline]
    pub unsafe fn __call_func_test_fast_api_calls_string_closure_6(__buf: *const __policy_storage) -> isize {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestFastApiCallsStringClosure_23;
        __invoke_r::<*mut TestFastApiCallsStringClosure_23, isize, TestFastApiCallsStringClosure_23>(func)
    }

    #[inline]
    pub unsafe fn construct_from_test_fast_api_calls_string_closure(
        this: *mut Self,
        __f: *mut TestFastApiCallsStringClosure_28,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const TestFastApiCallsStringClosure_28>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_fast_api_calls_string_closure);
        (*this).__policy = __policy::__create::<TestFastApiCallsStringClosure_28>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut TestFastApiCallsStringClosure_28;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<TestFastApiCallsStringClosure_28>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_fast_api_calls_string_closure_2(
        this: *mut Self,
        __f: *mut TestFastApiCallsStringClosure_20,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const TestFastApiCallsStringClosure_20>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_fast_api_calls_string_closure_2);
        (*this).__policy = __policy::__create::<TestFastApiCallsStringClosure_20>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut TestFastApiCallsStringClosure_20;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<TestFastApiCallsStringClosure_20>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_fast_api_calls_string_closure_3(
        this: *mut Self,
        __f: *mut TestFastApiCallsStringClosure_21,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const TestFastApiCallsStringClosure_21>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_fast_api_calls_string_closure_3);
        (*this).__policy = __policy::__create::<TestFastApiCallsStringClosure_21>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut TestFastApiCallsStringClosure_21;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<TestFastApiCallsStringClosure_21>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_fast_api_calls_string_closure_4(
        this: *mut Self,
        __f: *mut TestFastApiCallsStringClosure_29,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const TestFastApiCallsStringClosure_29>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_fast_api_calls_string_closure_4);
        (*this).__policy = __policy::__create::<TestFastApiCallsStringClosure_29>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut TestFastApiCallsStringClosure_29;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<TestFastApiCallsStringClosure_29>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_fast_api_calls_string_closure_5(
        this: *mut Self,
        __f: *mut TestFastApiCallsStringClosure_22,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const TestFastApiCallsStringClosure_22>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_fast_api_calls_string_closure_5);
        (*this).__policy = __policy::__create::<TestFastApiCallsStringClosure_22>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut TestFastApiCallsStringClosure_22;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<TestFastApiCallsStringClosure_22>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_fast_api_calls_string_closure_6(
        this: *mut Self,
        __f: *mut TestFastApiCallsStringClosure_23,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const TestFastApiCallsStringClosure_23>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_fast_api_calls_string_closure_6);
        (*this).__policy = __policy::__create::<TestFastApiCallsStringClosure_23>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut TestFastApiCallsStringClosure_23;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<TestFastApiCallsStringClosure_23>());
        }
    }

    #[inline]
    pub unsafe fn new_copy(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage) -> u32> {
    #[inline]
    pub unsafe fn __call_func_test_fast_api_calls_string_closure(__buf: *const __policy_storage) -> u32 {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestFastApiCallsStringClosure;
        __invoke_r_u32(func)
    }

    #[inline]
    pub unsafe fn __call_func_test_fast_api_calls_string_closure_2(__buf: *const __policy_storage) -> u32 {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestFastApiCallsStringClosure_10;
        __invoke_r::<*mut TestFastApiCallsStringClosure_10, u32, TestFastApiCallsStringClosure_10>(func)
    }

    #[inline]
    pub unsafe fn __call_func_test_fast_api_calls_string_closure_3(__buf: *const __policy_storage) -> u32 {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestFastApiCallsStringClosure_11;
        __invoke_r::<*mut TestFastApiCallsStringClosure_11, u32, TestFastApiCallsStringClosure_11>(func)
    }

    #[inline]
    pub unsafe fn construct_from_test_fast_api_calls_string_closure(
        this: *mut Self,
        __f: *mut TestFastApiCallsStringClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const TestFastApiCallsStringClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_fast_api_calls_string_closure);
        (*this).__policy = __policy::__create::<TestFastApiCallsStringClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut TestFastApiCallsStringClosure;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<TestFastApiCallsStringClosure>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_fast_api_calls_string_closure_2(
        this: *mut Self,
        __f: *mut TestFastApiCallsStringClosure_10,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const TestFastApiCallsStringClosure_10>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_fast_api_calls_string_closure_2);
        (*this).__policy = __policy::__create::<TestFastApiCallsStringClosure_10>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut TestFastApiCallsStringClosure_10;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<TestFastApiCallsStringClosure_10>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_fast_api_calls_string_closure_3(
        this: *mut Self,
        __f: *mut TestFastApiCallsStringClosure_11,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const TestFastApiCallsStringClosure_11>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_fast_api_calls_string_closure_3);
        (*this).__policy = __policy::__create::<TestFastApiCallsStringClosure_11>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut TestFastApiCallsStringClosure_11;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<TestFastApiCallsStringClosure_11>());
        }
    }

    #[inline]
    pub unsafe fn new_copy(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage) -> usize> {
    #[inline]
    pub unsafe fn __call_func_test_fast_api_calls_string_closure(__buf: *const __policy_storage) -> usize {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestFastApiCallsStringClosure_30;
        __invoke_r_usize::<TestFastApiCallsStringClosure_30>(func)
    }

    #[inline]
    pub unsafe fn __call_func_test_fast_api_calls_string_closure_2(__buf: *const __policy_storage) -> usize {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestFastApiCallsStringClosure_24;
        __invoke_r::<*mut TestFastApiCallsStringClosure_24, usize, TestFastApiCallsStringClosure_24>(func)
    }

    #[inline]
    pub unsafe fn __call_func_test_fast_api_calls_string_closure_3(__buf: *const __policy_storage) -> usize {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestFastApiCallsStringClosure_25;
        __invoke_r::<*mut TestFastApiCallsStringClosure_25, usize, TestFastApiCallsStringClosure_25>(func)
    }

    #[inline]
    pub unsafe fn __call_func_test_fast_api_calls_string_closure_4(__buf: *const __policy_storage) -> usize {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestFastApiCallsStringClosure_31;
        __invoke_r_usize::<TestFastApiCallsStringClosure_31>(func)
    }

    #[inline]
    pub unsafe fn __call_func_test_fast_api_calls_string_closure_5(__buf: *const __policy_storage) -> usize {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestFastApiCallsStringClosure_26;
        __invoke_r::<*mut TestFastApiCallsStringClosure_26, usize, TestFastApiCallsStringClosure_26>(func)
    }

    #[inline]
    pub unsafe fn __call_func_test_fast_api_calls_string_closure_6(__buf: *const __policy_storage) -> usize {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestFastApiCallsStringClosure_27;
        __invoke_r::<*mut TestFastApiCallsStringClosure_27, usize, TestFastApiCallsStringClosure_27>(func)
    }

    #[inline]
    pub unsafe fn construct_from_test_fast_api_calls_string_closure(
        this: *mut Self,
        __f: *mut TestFastApiCallsStringClosure_30,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const TestFastApiCallsStringClosure_30>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_fast_api_calls_string_closure);
        (*this).__policy = __policy::__create::<TestFastApiCallsStringClosure_30>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut TestFastApiCallsStringClosure_30;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<TestFastApiCallsStringClosure_30>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_fast_api_calls_string_closure_2(
        this: *mut Self,
        __f: *mut TestFastApiCallsStringClosure_24,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const TestFastApiCallsStringClosure_24>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_fast_api_calls_string_closure_2);
        (*this).__policy = __policy::__create::<TestFastApiCallsStringClosure_24>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut TestFastApiCallsStringClosure_24;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<TestFastApiCallsStringClosure_24>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_fast_api_calls_string_closure_3(
        this: *mut Self,
        __f: *mut TestFastApiCallsStringClosure_25,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const TestFastApiCallsStringClosure_25>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_fast_api_calls_string_closure_3);
        (*this).__policy = __policy::__create::<TestFastApiCallsStringClosure_25>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut TestFastApiCallsStringClosure_25;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<TestFastApiCallsStringClosure_25>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_fast_api_calls_string_closure_4(
        this: *mut Self,
        __f: *mut TestFastApiCallsStringClosure_31,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const TestFastApiCallsStringClosure_31>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_fast_api_calls_string_closure_4);
        (*this).__policy = __policy::__create::<TestFastApiCallsStringClosure_31>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut TestFastApiCallsStringClosure_31;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<TestFastApiCallsStringClosure_31>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_fast_api_calls_string_closure_5(
        this: *mut Self,
        __f: *mut TestFastApiCallsStringClosure_26,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const TestFastApiCallsStringClosure_26>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_fast_api_calls_string_closure_5);
        (*this).__policy = __policy::__create::<TestFastApiCallsStringClosure_26>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut TestFastApiCallsStringClosure_26;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<TestFastApiCallsStringClosure_26>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_fast_api_calls_string_closure_6(
        this: *mut Self,
        __f: *mut TestFastApiCallsStringClosure_27,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const TestFastApiCallsStringClosure_27>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_fast_api_calls_string_closure_6);
        (*this).__policy = __policy::__create::<TestFastApiCallsStringClosure_27>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut TestFastApiCallsStringClosure_27;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<TestFastApiCallsStringClosure_27>());
        }
    }
}

impl __policy_func_64 {
    #[inline]
    pub unsafe fn __call_func_fn(__buf: *const __policy_storage) -> MaybeLocal<Value> {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut Option<unsafe fn() -> MaybeLocal<Value>>;
        __invoke_r::<
            Option<unsafe fn() -> MaybeLocal<Value>>,
            MaybeLocal<Value>,
            Option<unsafe fn() -> MaybeLocal<Value>>,
        >(*func)
    }

    #[inline]
    pub unsafe fn construct_from_fn(this: *mut Self, __f: Option<unsafe fn() -> MaybeLocal<Value>>) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_fn);
        (*this).__policy = __policy::__create::<Option<unsafe fn() -> MaybeLocal<Value>>>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut Option<unsafe fn() -> MaybeLocal<Value>>, __f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<Option<unsafe fn() -> MaybeLocal<Value>>>())
                    as *mut Option<unsafe fn() -> MaybeLocal<Value>>,
                __f,
            ) as *mut rt::c_void;
        }
    }
}

impl __policy_func_67 {
    #[inline]
    pub unsafe fn __call_func_test_allocate_name_dictionary_closure(
        __buf: *const __policy_storage,
        __args: *mut Isolate,
        __args_3: i32,
    ) -> Handle<NameDictionary> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestAllocateNameDictionaryClosure;
        __invoke_r_ref_2::<
            *mut TestAllocateNameDictionaryClosure,
            *mut Isolate,
            i32,
            Handle<NameDictionary>,
            TestAllocateNameDictionaryClosure,
            *mut Isolate,
            i32,
        >(func, __args, __args_3)
    }

    #[inline]
    pub unsafe fn construct_from_test_allocate_name_dictionary_closure(
        this: *mut Self,
        __f: *mut TestAllocateNameDictionaryClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const TestAllocateNameDictionaryClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_allocate_name_dictionary_closure);
        (*this).__policy = __policy::__create::<TestAllocateNameDictionaryClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut TestAllocateNameDictionaryClosure;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<TestAllocateNameDictionaryClosure>());
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func_69 {
    #[inline]
    pub unsafe fn __call_func_test_allocate_ordered_hash_map_closure(
        __buf: *const __policy_storage,
        __args: *mut Isolate,
        __args_3: i32,
    ) -> Handle<OrderedHashMap> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestAllocateOrderedHashMapClosure;
        __invoke_r_ref_2::<
            *mut TestAllocateOrderedHashMapClosure,
            *mut Isolate,
            i32,
            Handle<OrderedHashMap>,
            TestAllocateOrderedHashMapClosure,
            *mut Isolate,
            i32,
        >(func, __args, __args_3)
    }

    #[inline]
    pub unsafe fn construct_from_test_allocate_ordered_hash_map_closure(
        this: *mut Self,
        __f: *mut TestAllocateOrderedHashMapClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const TestAllocateOrderedHashMapClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_allocate_ordered_hash_map_closure);
        (*this).__policy = __policy::__create::<TestAllocateOrderedHashMapClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut TestAllocateOrderedHashMapClosure;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<TestAllocateOrderedHashMapClosure>());
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func_70 {
    #[inline]
    pub unsafe fn __call_func_test_allocate_ordered_hash_set_closure(
        __buf: *const __policy_storage,
        __args: *mut Isolate,
        __args_3: i32,
    ) -> Handle<OrderedHashSet> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestAllocateOrderedHashSetClosure;
        __invoke_r_ref_2::<
            *mut TestAllocateOrderedHashSetClosure,
            *mut Isolate,
            i32,
            Handle<OrderedHashSet>,
            TestAllocateOrderedHashSetClosure,
            *mut Isolate,
            i32,
        >(func, __args, __args_3)
    }

    #[inline]
    pub unsafe fn construct_from_test_allocate_ordered_hash_set_closure(
        this: *mut Self,
        __f: *mut TestAllocateOrderedHashSetClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const TestAllocateOrderedHashSetClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_allocate_ordered_hash_set_closure);
        (*this).__policy = __policy::__create::<TestAllocateOrderedHashSetClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut TestAllocateOrderedHashSetClosure;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<TestAllocateOrderedHashSetClosure>());
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func_71 {
    #[inline]
    pub unsafe fn __call_func_test_allocate_ordered_name_dictionary_closure(
        __buf: *const __policy_storage,
        __args: *mut Isolate,
        __args_3: i32,
    ) -> Handle<OrderedNameDictionary> {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestAllocateOrderedNameDictionaryClosure;
        __invoke_r_ref_2::<
            *mut TestAllocateOrderedNameDictionaryClosure,
            *mut Isolate,
            i32,
            Handle<OrderedNameDictionary>,
            TestAllocateOrderedNameDictionaryClosure,
            *mut Isolate,
            i32,
        >(func, __args, __args_3)
    }

    #[inline]
    pub unsafe fn construct_from_test_allocate_ordered_name_dictionary_closure(
        this: *mut Self,
        __f: *mut TestAllocateOrderedNameDictionaryClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const TestAllocateOrderedNameDictionaryClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_allocate_ordered_name_dictionary_closure);
        (*this).__policy = __policy::__create::<TestAllocateOrderedNameDictionaryClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut TestAllocateOrderedNameDictionaryClosure;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<TestAllocateOrderedNameDictionaryClosure>());
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func_91 {
    pub unsafe fn __call_func_plain_test_allocate_name_dictionary_closure(
        p0: *const __policy_storage,
        p1: *mut CodeStubAssembler,
        p2: *mut TNode<IntPtrT>,
    ) -> TNode<NameDictionary> {
        Self::__call_func_5::<
            *mut CodeStubAssembler,
            TNode<IntPtrT>,
            TNode<NameDictionary>,
            TestAllocateNameDictionaryClosure_2,
        >(p0, p1, *p2)
    }

    #[inline]
    pub unsafe fn construct_from_test_allocate_name_dictionary_closure(
        this: *mut Self,
        __f: *mut TestAllocateNameDictionaryClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const TestAllocateNameDictionaryClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_allocate_name_dictionary_closure);
        (*this).__policy = __policy::__create::<TestAllocateNameDictionaryClosure_2>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut TestAllocateNameDictionaryClosure_2;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<TestAllocateNameDictionaryClosure_2>());
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func_95 {
    pub unsafe fn __call_func_plain_test_allocate_ordered_hash_map_closure(
        p0: *const __policy_storage,
        p1: *mut CodeStubAssembler,
        p2: *mut TNode<IntPtrT>,
    ) -> TNode<OrderedHashMap> {
        Self::__call_func_5::<
            *mut CodeStubAssembler,
            TNode<IntPtrT>,
            TNode<OrderedHashMap>,
            TestAllocateOrderedHashMapClosure_2,
        >(p0, p1, *p2)
    }

    #[inline]
    pub unsafe fn construct_from_test_allocate_ordered_hash_map_closure(
        this: *mut Self,
        __f: *mut TestAllocateOrderedHashMapClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const TestAllocateOrderedHashMapClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_allocate_ordered_hash_map_closure);
        (*this).__policy = __policy::__create::<TestAllocateOrderedHashMapClosure_2>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut TestAllocateOrderedHashMapClosure_2;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<TestAllocateOrderedHashMapClosure_2>());
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func_96 {
    pub unsafe fn __call_func_plain_test_allocate_ordered_hash_set_closure(
        p0: *const __policy_storage,
        p1: *mut CodeStubAssembler,
        p2: *mut TNode<IntPtrT>,
    ) -> TNode<OrderedHashSet> {
        Self::__call_func_5::<
            *mut CodeStubAssembler,
            TNode<IntPtrT>,
            TNode<OrderedHashSet>,
            TestAllocateOrderedHashSetClosure_2,
        >(p0, p1, *p2)
    }

    #[inline]
    pub unsafe fn construct_from_test_allocate_ordered_hash_set_closure(
        this: *mut Self,
        __f: *mut TestAllocateOrderedHashSetClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const TestAllocateOrderedHashSetClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_allocate_ordered_hash_set_closure);
        (*this).__policy = __policy::__create::<TestAllocateOrderedHashSetClosure_2>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut TestAllocateOrderedHashSetClosure_2;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<TestAllocateOrderedHashSetClosure_2>());
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func_97 {
    pub unsafe fn __call_func_plain_test_allocate_ordered_name_dictionary_closure(
        p0: *const __policy_storage,
        p1: *mut CodeStubAssembler,
        p2: *mut TNode<IntPtrT>,
    ) -> TNode<OrderedNameDictionary> {
        Self::__call_func_5::<
            *mut CodeStubAssembler,
            TNode<IntPtrT>,
            TNode<OrderedNameDictionary>,
            TestAllocateOrderedNameDictionaryClosure_2,
        >(p0, p1, *p2)
    }

    #[inline]
    pub unsafe fn construct_from_test_allocate_ordered_name_dictionary_closure(
        this: *mut Self,
        __f: *mut TestAllocateOrderedNameDictionaryClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const TestAllocateOrderedNameDictionaryClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_allocate_ordered_name_dictionary_closure);
        (*this).__policy = __policy::__create::<TestAllocateOrderedNameDictionaryClosure_2>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut TestAllocateOrderedNameDictionaryClosure_2;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<TestAllocateOrderedNameDictionaryClosure_2>());
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func_98 {
    #[inline]
    pub unsafe fn __call_func_test_test_run_lazy_twice_closure(__buf: *const __policy_storage) -> TNode<Smi> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestTestRunLazyTwiceClosure;
        __invoke_r::<*mut TestTestRunLazyTwiceClosure, TNode<Smi>, TestTestRunLazyTwiceClosure>(func)
    }

    #[inline]
    pub unsafe fn construct_from_test_test_run_lazy_twice_closure(
        this: *mut Self,
        __f: *mut TestTestRunLazyTwiceClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const TestTestRunLazyTwiceClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_test_run_lazy_twice_closure);
        (*this).__policy = __policy::__create::<TestTestRunLazyTwiceClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut TestTestRunLazyTwiceClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<TestTestRunLazyTwiceClosure>()) as *mut TestTestRunLazyTwiceClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }
}

impl __policy_func_113 {
    pub unsafe fn __call_func_plain_compile_run_with_js_wasm_call_node_observer_closure(
        p0: *const __policy_storage,
        p1: *const Node,
        p2: *const ObservableNodeState,
    ) -> i32 {
        Self::__call_func_5::<
            *const Node,
            *const ObservableNodeState,
            NodeObserverObservation,
            FastJSWasmCallTesterCompileRunWithJSWasmCallNodeObserverClosure_2,
        >(p0, p1, p2) as i32
    }

    #[inline]
    pub unsafe fn construct_from_compile_run_with_js_wasm_call_node_observer_closure(
        this: *mut Self,
        __f: *mut FastJSWasmCallTesterCompileRunWithJSWasmCallNodeObserverClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const FastJSWasmCallTesterCompileRunWithJSWasmCallNodeObserverClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_compile_run_with_js_wasm_call_node_observer_closure);
        (*this).__policy = __policy::__create::<FastJSWasmCallTesterCompileRunWithJSWasmCallNodeObserverClosure_2>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut FastJSWasmCallTesterCompileRunWithJSWasmCallNodeObserverClosure_2,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<FastJSWasmCallTesterCompileRunWithJSWasmCallNodeObserverClosure_2>())
                    as *mut FastJSWasmCallTesterCompileRunWithJSWasmCallNodeObserverClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage)> {
    #[inline]
    pub unsafe fn __call_func_test_fast_api_calls_string_closure(__buf: *const __policy_storage) {}

    #[inline]
    pub unsafe fn __call_func_test_deep_freezes_js_api_object_with_delegate_closure(__buf: *const __policy_storage) {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestDeepFreezesJSApiObjectWithDelegateClosure;
        __invoke_r_void::<
            *mut TestDeepFreezesJSApiObjectWithDelegateClosure,
            TestDeepFreezesJSApiObjectWithDelegateClosure,
        >(func);
    }

    #[inline]
    pub unsafe fn __call_func_test_deep_freezes_js_api_object_with_delegate_closure_2(__buf: *const __policy_storage) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut TestDeepFreezesJSApiObjectWithDelegateClosure_2;
        __invoke_r_void::<
            *mut TestDeepFreezesJSApiObjectWithDelegateClosure_2,
            TestDeepFreezesJSApiObjectWithDelegateClosure_2,
        >(func);
    }

    #[inline]
    pub unsafe fn __call_func_test_deep_freezes_js_api_object_with_delegate_closure_3(__buf: *const __policy_storage) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut TestDeepFreezesJSApiObjectWithDelegateClosure_3;
        __invoke_r_void::<
            *mut TestDeepFreezesJSApiObjectWithDelegateClosure_3,
            TestDeepFreezesJSApiObjectWithDelegateClosure_3,
        >(func);
    }

    #[inline]
    pub unsafe fn construct_from_test_fast_api_calls_string_closure(
        this: *mut Self,
        __f: *mut TestFastApiCallsStringClosure_32,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const TestFastApiCallsStringClosure_32>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_fast_api_calls_string_closure);
        (*this).__policy = __policy::__create::<TestFastApiCallsStringClosure_32>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut TestFastApiCallsStringClosure_32;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<TestFastApiCallsStringClosure_32>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_deep_freezes_js_api_object_with_delegate_closure(
        this: *mut Self,
        __f: *mut TestDeepFreezesJSApiObjectWithDelegateClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const TestDeepFreezesJSApiObjectWithDelegateClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_deep_freezes_js_api_object_with_delegate_closure);
        (*this).__policy = __policy::__create::<TestDeepFreezesJSApiObjectWithDelegateClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut TestDeepFreezesJSApiObjectWithDelegateClosure;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<TestDeepFreezesJSApiObjectWithDelegateClosure>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_deep_freezes_js_api_object_with_delegate_closure_2(
        this: *mut Self,
        __f: *mut TestDeepFreezesJSApiObjectWithDelegateClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const TestDeepFreezesJSApiObjectWithDelegateClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_deep_freezes_js_api_object_with_delegate_closure_2);
        (*this).__policy = __policy::__create::<TestDeepFreezesJSApiObjectWithDelegateClosure_2>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut TestDeepFreezesJSApiObjectWithDelegateClosure_2;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<TestDeepFreezesJSApiObjectWithDelegateClosure_2>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_deep_freezes_js_api_object_with_delegate_closure_3(
        this: *mut Self,
        __f: *mut TestDeepFreezesJSApiObjectWithDelegateClosure_3,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const TestDeepFreezesJSApiObjectWithDelegateClosure_3>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_deep_freezes_js_api_object_with_delegate_closure_3);
        (*this).__policy = __policy::__create::<TestDeepFreezesJSApiObjectWithDelegateClosure_3>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut TestDeepFreezesJSApiObjectWithDelegateClosure_3;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<TestDeepFreezesJSApiObjectWithDelegateClosure_3>());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *const RegexParser)> {
    #[inline]
    pub unsafe fn __call_func_test_regex_parser_single_lines_closure(
        __buf: *const __policy_storage,
        __args: *const RegexParser,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestRegexParserSingleLinesClosure;
        __invoke_r_void_3::<
            *mut TestRegexParserSingleLinesClosure,
            *const RegexParser,
            TestRegexParserSingleLinesClosure,
            *const RegexParser,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_test_regex_parser_single_lines_closure_2(
        __buf: *const __policy_storage,
        __args: *const RegexParser,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestRegexParserSingleLinesClosure_2;
        __invoke_r_void_3::<
            *mut TestRegexParserSingleLinesClosure_2,
            *const RegexParser,
            TestRegexParserSingleLinesClosure_2,
            *const RegexParser,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_test_regex_parser_single_lines_closure_3(
        __buf: *const __policy_storage,
        __args: *const RegexParser,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestRegexParserSingleLinesClosure_3;
        __invoke_r_void_3::<
            *mut TestRegexParserSingleLinesClosure_3,
            *const RegexParser,
            TestRegexParserSingleLinesClosure_3,
            *const RegexParser,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_test_regex_parser_single_lines_closure_4(
        __buf: *const __policy_storage,
        __args: *const RegexParser,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestRegexParserSingleLinesClosure_4;
        __invoke_r_void_3::<
            *mut TestRegexParserSingleLinesClosure_4,
            *const RegexParser,
            TestRegexParserSingleLinesClosure_4,
            *const RegexParser,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_test_regex_parser_single_lines_closure_5(
        __buf: *const __policy_storage,
        __args: *const RegexParser,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestRegexParserSingleLinesClosure_5;
        __invoke_r_void_3::<
            *mut TestRegexParserSingleLinesClosure_5,
            *const RegexParser,
            TestRegexParserSingleLinesClosure_5,
            *const RegexParser,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_test_regex_parser_single_lines_closure_6(
        __buf: *const __policy_storage,
        __args: *const RegexParser,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestRegexParserSingleLinesClosure_6;
        __invoke_r_void_3::<
            *mut TestRegexParserSingleLinesClosure_6,
            *const RegexParser,
            TestRegexParserSingleLinesClosure_6,
            *const RegexParser,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_test_regex_parser_single_lines_closure_7(
        __buf: *const __policy_storage,
        __args: *const RegexParser,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestRegexParserSingleLinesClosure_7;
        __invoke_r_void_3::<
            *mut TestRegexParserSingleLinesClosure_7,
            *const RegexParser,
            TestRegexParserSingleLinesClosure_7,
            *const RegexParser,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_test_regex_parser_single_lines_closure_8(
        __buf: *const __policy_storage,
        __args: *const RegexParser,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestRegexParserSingleLinesClosure_8;
        __invoke_r_void_3::<
            *mut TestRegexParserSingleLinesClosure_8,
            *const RegexParser,
            TestRegexParserSingleLinesClosure_8,
            *const RegexParser,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_test_regex_parser_single_lines_closure_9(
        __buf: *const __policy_storage,
        __args: *const RegexParser,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestRegexParserSingleLinesClosure_9;
        __invoke_r_void_3::<
            *mut TestRegexParserSingleLinesClosure_9,
            *const RegexParser,
            TestRegexParserSingleLinesClosure_9,
            *const RegexParser,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_test_regex_parser_single_lines_closure_10(
        __buf: *const __policy_storage,
        __args: *const RegexParser,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestRegexParserSingleLinesClosure_10;
        __invoke_r_void_3::<
            *mut TestRegexParserSingleLinesClosure_10,
            *const RegexParser,
            TestRegexParserSingleLinesClosure_10,
            *const RegexParser,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_test_regex_parser_single_lines_closure_11(
        __buf: *const __policy_storage,
        __args: *const RegexParser,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestRegexParserSingleLinesClosure_11;
        __invoke_r_void_3::<
            *mut TestRegexParserSingleLinesClosure_11,
            *const RegexParser,
            TestRegexParserSingleLinesClosure_11,
            *const RegexParser,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_test_regex_parser_single_lines_closure_12(
        __buf: *const __policy_storage,
        __args: *const RegexParser,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestRegexParserSingleLinesClosure_12;
        __invoke_r_void_3::<
            *mut TestRegexParserSingleLinesClosure_12,
            *const RegexParser,
            TestRegexParserSingleLinesClosure_12,
            *const RegexParser,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_test_regex_parser_multi_lines_closure(
        __buf: *const __policy_storage,
        __args: *const RegexParser,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestRegexParserMultiLinesClosure;
        __invoke_r_void_3::<
            *mut TestRegexParserMultiLinesClosure,
            *const RegexParser,
            TestRegexParserMultiLinesClosure,
            *const RegexParser,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_test_regex_parser_multi_lines_closure_2(
        __buf: *const __policy_storage,
        __args: *const RegexParser,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestRegexParserMultiLinesClosure_2;
        __invoke_r_void_3::<
            *mut TestRegexParserMultiLinesClosure_2,
            *const RegexParser,
            TestRegexParserMultiLinesClosure_2,
            *const RegexParser,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_test_regex_parser_multi_lines_closure_3(
        __buf: *const __policy_storage,
        __args: *const RegexParser,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestRegexParserMultiLinesClosure_3;
        __invoke_r_void_3::<
            *mut TestRegexParserMultiLinesClosure_3,
            *const RegexParser,
            TestRegexParserMultiLinesClosure_3,
            *const RegexParser,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_closure_regex_parser(__buf: *const __policy_storage, __args: *const RegexParser) {}

    #[inline]
    pub unsafe fn __call_func_closure_regex_parser_2(__buf: *const __policy_storage, __args: *const RegexParser) {}

    #[inline]
    pub unsafe fn construct_from_test_regex_parser_single_lines_closure(
        this: *mut Self,
        __f: *mut TestRegexParserSingleLinesClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const TestRegexParserSingleLinesClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_regex_parser_single_lines_closure);
        (*this).__policy = __policy::__create::<TestRegexParserSingleLinesClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut TestRegexParserSingleLinesClosure;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<TestRegexParserSingleLinesClosure>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_regex_parser_single_lines_closure_2(
        this: *mut Self,
        __f: *mut TestRegexParserSingleLinesClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const TestRegexParserSingleLinesClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_regex_parser_single_lines_closure_2);
        (*this).__policy = __policy::__create::<TestRegexParserSingleLinesClosure_2>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut TestRegexParserSingleLinesClosure_2;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<TestRegexParserSingleLinesClosure_2>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_regex_parser_single_lines_closure_3(
        this: *mut Self,
        __f: *mut TestRegexParserSingleLinesClosure_3,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const TestRegexParserSingleLinesClosure_3>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_regex_parser_single_lines_closure_3);
        (*this).__policy = __policy::__create::<TestRegexParserSingleLinesClosure_3>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut TestRegexParserSingleLinesClosure_3;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<TestRegexParserSingleLinesClosure_3>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_regex_parser_single_lines_closure_4(
        this: *mut Self,
        __f: *mut TestRegexParserSingleLinesClosure_4,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const TestRegexParserSingleLinesClosure_4>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_regex_parser_single_lines_closure_4);
        (*this).__policy = __policy::__create::<TestRegexParserSingleLinesClosure_4>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut TestRegexParserSingleLinesClosure_4;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<TestRegexParserSingleLinesClosure_4>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_regex_parser_single_lines_closure_5(
        this: *mut Self,
        __f: *mut TestRegexParserSingleLinesClosure_5,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const TestRegexParserSingleLinesClosure_5>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_regex_parser_single_lines_closure_5);
        (*this).__policy = __policy::__create::<TestRegexParserSingleLinesClosure_5>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut TestRegexParserSingleLinesClosure_5;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<TestRegexParserSingleLinesClosure_5>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_regex_parser_single_lines_closure_6(
        this: *mut Self,
        __f: *mut TestRegexParserSingleLinesClosure_6,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const TestRegexParserSingleLinesClosure_6>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_regex_parser_single_lines_closure_6);
        (*this).__policy = __policy::__create::<TestRegexParserSingleLinesClosure_6>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut TestRegexParserSingleLinesClosure_6;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<TestRegexParserSingleLinesClosure_6>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_regex_parser_single_lines_closure_7(
        this: *mut Self,
        __f: *mut TestRegexParserSingleLinesClosure_7,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const TestRegexParserSingleLinesClosure_7>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_regex_parser_single_lines_closure_7);
        (*this).__policy = __policy::__create::<TestRegexParserSingleLinesClosure_7>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut TestRegexParserSingleLinesClosure_7;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<TestRegexParserSingleLinesClosure_7>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_regex_parser_single_lines_closure_8(
        this: *mut Self,
        __f: *mut TestRegexParserSingleLinesClosure_8,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const TestRegexParserSingleLinesClosure_8>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_regex_parser_single_lines_closure_8);
        (*this).__policy = __policy::__create::<TestRegexParserSingleLinesClosure_8>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut TestRegexParserSingleLinesClosure_8;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<TestRegexParserSingleLinesClosure_8>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_regex_parser_single_lines_closure_9(
        this: *mut Self,
        __f: *mut TestRegexParserSingleLinesClosure_9,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const TestRegexParserSingleLinesClosure_9>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_regex_parser_single_lines_closure_9);
        (*this).__policy = __policy::__create::<TestRegexParserSingleLinesClosure_9>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut TestRegexParserSingleLinesClosure_9;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<TestRegexParserSingleLinesClosure_9>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_regex_parser_single_lines_closure_10(
        this: *mut Self,
        __f: *mut TestRegexParserSingleLinesClosure_10,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const TestRegexParserSingleLinesClosure_10>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_regex_parser_single_lines_closure_10);
        (*this).__policy = __policy::__create::<TestRegexParserSingleLinesClosure_10>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut TestRegexParserSingleLinesClosure_10;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<TestRegexParserSingleLinesClosure_10>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_regex_parser_single_lines_closure_11(
        this: *mut Self,
        __f: *mut TestRegexParserSingleLinesClosure_11,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const TestRegexParserSingleLinesClosure_11>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_regex_parser_single_lines_closure_11);
        (*this).__policy = __policy::__create::<TestRegexParserSingleLinesClosure_11>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut TestRegexParserSingleLinesClosure_11;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<TestRegexParserSingleLinesClosure_11>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_regex_parser_single_lines_closure_12(
        this: *mut Self,
        __f: *mut TestRegexParserSingleLinesClosure_12,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const TestRegexParserSingleLinesClosure_12>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_regex_parser_single_lines_closure_12);
        (*this).__policy = __policy::__create::<TestRegexParserSingleLinesClosure_12>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut TestRegexParserSingleLinesClosure_12;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<TestRegexParserSingleLinesClosure_12>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_regex_parser_multi_lines_closure(
        this: *mut Self,
        __f: *mut TestRegexParserMultiLinesClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const TestRegexParserMultiLinesClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_regex_parser_multi_lines_closure);
        (*this).__policy = __policy::__create::<TestRegexParserMultiLinesClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut TestRegexParserMultiLinesClosure;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<TestRegexParserMultiLinesClosure>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_regex_parser_multi_lines_closure_2(
        this: *mut Self,
        __f: *mut TestRegexParserMultiLinesClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const TestRegexParserMultiLinesClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_regex_parser_multi_lines_closure_2);
        (*this).__policy = __policy::__create::<TestRegexParserMultiLinesClosure_2>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut TestRegexParserMultiLinesClosure_2;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<TestRegexParserMultiLinesClosure_2>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_regex_parser_multi_lines_closure_3(
        this: *mut Self,
        __f: *mut TestRegexParserMultiLinesClosure_3,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const TestRegexParserMultiLinesClosure_3>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_regex_parser_multi_lines_closure_3);
        (*this).__policy = __policy::__create::<TestRegexParserMultiLinesClosure_3>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut TestRegexParserMultiLinesClosure_3;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<TestRegexParserMultiLinesClosure_3>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_closure(this: *mut Self, __f: *mut Closure_2) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const Closure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_closure_regex_parser);
        (*this).__policy = __policy::__create::<Closure_2>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut Closure_2;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<Closure_2>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_closure_2(this: *mut Self, __f: *mut Closure) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const Closure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_closure_regex_parser_2);
        (*this).__policy = __policy::__create::<Closure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut Closure;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<Closure>());
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *const Node)> {
    #[inline]
    pub unsafe fn __call_func_compile_run_with_js_wasm_call_node_observer_closure(
        __buf: *const __policy_storage,
        __args: *const Node,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut FastJSWasmCallTesterCompileRunWithJSWasmCallNodeObserverClosure;
        __invoke_r_void_3::<
            *mut FastJSWasmCallTesterCompileRunWithJSWasmCallNodeObserverClosure,
            *const Node,
            FastJSWasmCallTesterCompileRunWithJSWasmCallNodeObserverClosure,
            *const Node,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn construct_from_compile_run_with_js_wasm_call_node_observer_closure(
        this: *mut Self,
        __f: *mut FastJSWasmCallTesterCompileRunWithJSWasmCallNodeObserverClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const FastJSWasmCallTesterCompileRunWithJSWasmCallNodeObserverClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_compile_run_with_js_wasm_call_node_observer_closure);
        (*this).__policy = __policy::__create::<FastJSWasmCallTesterCompileRunWithJSWasmCallNodeObserverClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut FastJSWasmCallTesterCompileRunWithJSWasmCallNodeObserverClosure;
        } else {
            *(*this).__buf.__large() =
                rt::operator_new(size_of::<FastJSWasmCallTesterCompileRunWithJSWasmCallNodeObserverClosure>());
        }
    }
}

impl __policy_func_132 {
    pub unsafe fn __call_func_plain_test_message_get_line_number_closure(
        p0: *const __policy_storage,
        p1: *mut Local<Context>,
        p2: *mut Local<Message>,
    ) {
        Self::__call_func_6::<Local<Context>, Local<Message>, TestMessageGetLineNumberClosure>(p0, *p1, *p2)
    }

    pub unsafe fn __call_func_plain_test_message_get_start_column_closure(
        p0: *const __policy_storage,
        p1: *mut Local<Context>,
        p2: *mut Local<Message>,
    ) {
        Self::__call_func_6::<Local<Context>, Local<Message>, TestMessageGetStartColumnClosure>(p0, *p1, *p2)
    }

    pub unsafe fn __call_func_plain_test_message_get_end_column_closure(
        p0: *const __policy_storage,
        p1: *mut Local<Context>,
        p2: *mut Local<Message>,
    ) {
        Self::__call_func_6::<Local<Context>, Local<Message>, TestMessageGetEndColumnClosure>(p0, *p1, *p2)
    }

    pub unsafe fn __call_func_plain_test_message_get_start_position_closure(
        p0: *const __policy_storage,
        p1: *mut Local<Context>,
        p2: *mut Local<Message>,
    ) {
        Self::__call_func_6::<Local<Context>, Local<Message>, TestMessageGetStartPositionClosure>(p0, *p1, *p2)
    }

    pub unsafe fn __call_func_plain_test_message_get_end_position_closure(
        p0: *const __policy_storage,
        p1: *mut Local<Context>,
        p2: *mut Local<Message>,
    ) {
        Self::__call_func_6::<Local<Context>, Local<Message>, TestMessageGetEndPositionClosure>(p0, *p1, *p2)
    }

    pub unsafe fn __call_func_plain_test_message_get_source_closure(
        p0: *const __policy_storage,
        p1: *mut Local<Context>,
        p2: *mut Local<Message>,
    ) {
        Self::__call_func_6::<Local<Context>, Local<Message>, TestMessageGetSourceClosure>(p0, *p1, *p2)
    }

    pub unsafe fn __call_func_plain_test_message_get_source_line_closure(
        p0: *const __policy_storage,
        p1: *mut Local<Context>,
        p2: *mut Local<Message>,
    ) {
        Self::__call_func_6::<Local<Context>, Local<Message>, TestMessageGetSourceLineClosure>(p0, *p1, *p2)
    }

    #[inline]
    pub unsafe fn construct_from_test_message_get_line_number_closure(
        this: *mut Self,
        __f: *mut TestMessageGetLineNumberClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const TestMessageGetLineNumberClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_message_get_line_number_closure);
        (*this).__policy = __policy::__create::<TestMessageGetLineNumberClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut TestMessageGetLineNumberClosure;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<TestMessageGetLineNumberClosure>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_message_get_start_column_closure(
        this: *mut Self,
        __f: *mut TestMessageGetStartColumnClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const TestMessageGetStartColumnClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_message_get_start_column_closure);
        (*this).__policy = __policy::__create::<TestMessageGetStartColumnClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut TestMessageGetStartColumnClosure;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<TestMessageGetStartColumnClosure>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_message_get_end_column_closure(
        this: *mut Self,
        __f: *mut TestMessageGetEndColumnClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const TestMessageGetEndColumnClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_message_get_end_column_closure);
        (*this).__policy = __policy::__create::<TestMessageGetEndColumnClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut TestMessageGetEndColumnClosure;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<TestMessageGetEndColumnClosure>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_message_get_start_position_closure(
        this: *mut Self,
        __f: *mut TestMessageGetStartPositionClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const TestMessageGetStartPositionClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_message_get_start_position_closure);
        (*this).__policy = __policy::__create::<TestMessageGetStartPositionClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut TestMessageGetStartPositionClosure;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<TestMessageGetStartPositionClosure>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_message_get_end_position_closure(
        this: *mut Self,
        __f: *mut TestMessageGetEndPositionClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const TestMessageGetEndPositionClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_message_get_end_position_closure);
        (*this).__policy = __policy::__create::<TestMessageGetEndPositionClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut TestMessageGetEndPositionClosure;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<TestMessageGetEndPositionClosure>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_message_get_source_closure(
        this: *mut Self,
        __f: *mut TestMessageGetSourceClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const TestMessageGetSourceClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_message_get_source_closure);
        (*this).__policy = __policy::__create::<TestMessageGetSourceClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut TestMessageGetSourceClosure;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<TestMessageGetSourceClosure>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_message_get_source_line_closure(
        this: *mut Self,
        __f: *mut TestMessageGetSourceLineClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const TestMessageGetSourceLineClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_message_get_source_line_closure);
        (*this).__policy = __policy::__create::<TestMessageGetSourceLineClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut TestMessageGetSourceLineClosure;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<TestMessageGetSourceLineClosure>());
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func_144 {
    pub unsafe fn __call_func_plain_call_function_with_stack_pointer_checks_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<IntPtrT>,
    ) {
        Self::__call_func_3::<TNode<IntPtrT>, CallFunctionWithStackPointerChecksClosure, TNode<IntPtrT>, ()>(p0, *p1)
    }

    #[inline]
    pub unsafe fn construct_from_call_function_with_stack_pointer_checks_closure(
        this: *mut Self,
        __f: *mut CallFunctionWithStackPointerChecksClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CallFunctionWithStackPointerChecksClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_call_function_with_stack_pointer_checks_closure);
        (*this).__policy = __policy::__create::<CallFunctionWithStackPointerChecksClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut CallFunctionWithStackPointerChecksClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CallFunctionWithStackPointerChecksClosure>())
                    as *mut CallFunctionWithStackPointerChecksClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }
}

impl __policy_func_159 {
    pub unsafe fn __call_func_plain_test_arguments_for_each_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<UnionHeapNumberBigInt>,
    ) {
        Self::__call_func_move_3::<TestArgumentsForEachClosure, TNode<Object>, UnionHeapNumberBigInt>(p0, *p1)
    }

    #[inline]
    pub unsafe fn construct_from_test_arguments_for_each_closure(
        this: *mut Self,
        __f: *mut TestArgumentsForEachClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const TestArgumentsForEachClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_test_arguments_for_each_closure);
        (*this).__policy = __policy::__create::<TestArgumentsForEachClosure>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut TestArgumentsForEachClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<TestArgumentsForEachClosure>()) as *mut TestArgumentsForEachClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage) -> *mut rt::c_void> {
    #[inline]
    pub unsafe fn __call_func_test_fast_api_calls_string_closure(__buf: *const __policy_storage) -> *mut rt::c_void {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestFastApiCallsStringClosure_4;
        __invoke_r::<*mut TestFastApiCallsStringClosure_4, *mut rt::c_void, TestFastApiCallsStringClosure_4>(func)
    }

    #[inline]
    pub unsafe fn construct_from_test_fast_api_calls_string_closure(
        this: *mut Self,
        __f: *mut TestFastApiCallsStringClosure_4,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const TestFastApiCallsStringClosure_4>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_test_fast_api_calls_string_closure);
        (*this).__policy = __policy::__create::<TestFastApiCallsStringClosure_4>();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut TestFastApiCallsStringClosure_4;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<TestFastApiCallsStringClosure_4>());
        }
    }

    #[inline]
    pub unsafe fn new_copy(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl rt::Destroy for function<*const __policy_storage, *const RegexParser> {
    #[inline(always)]
    unsafe fn destroy(this: *mut function<*const __policy_storage, *const RegexParser>) {
        function::<*const __policy_storage, *const RegexParser>::destroy(this)
    }
}

impl __hash_impl<isize> {
    #[inline]
    pub unsafe fn call(self, __v: isize) -> usize { __v as usize }
}
