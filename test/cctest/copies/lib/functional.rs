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

use std::marker::PhantomData;
use crate::include::v8_local_handle::MaybeLocal;
use crate::include::v8_value::Value;
use crate::lib::functional;
use crate::lib::functional::{
    __hash_impl, __policy, __policy_func, __policy_func_105, __policy_func_77, __policy_func_78, __policy_func_79,
    __policy_func_80, __policy_func_89, __policy_func_92, __policy_func_93, __policy_func_94, __policy_storage,
    function, hash,
};
use crate::lib::type_traits::{__invoke_r_2, false_type};
use crate::src::codegen::code_stub_assembler::CodeStubAssembler;
use crate::src::codegen::tnode::{IntPtrT, TNode};
use crate::src::objects::dictionary::NameDictionary;
use crate::src::objects::ordered_hash_table::{OrderedHashMap, OrderedHashSet, OrderedNameDictionary};
use crate::src::objects::union::JSAny;
use crate::test_::cctest::copies::test_code_stub_assembler::CallFunctionWithStackPointerChecksClosure;
use crate::test_::cctest::test_api::{
    TestFastApiCallsStringClosure, TestFastApiCallsStringClosure_2, TestFastApiCallsStringClosure_3,
    TestFastApiCallsStringClosure_4, TestFastApiCallsStringClosure_5, TestFastApiCallsStringClosure_6,
    TestFastApiCallsStringClosure_7,
};
use crate::test_::cctest::test_code_stub_assembler::{
    TestAllocateNameDictionaryClosure, TestAllocateOrderedHashMapClosure, TestAllocateOrderedHashSetClosure,
    TestAllocateOrderedNameDictionaryClosure, TestArgumentsForEachClosure,
};
use crate::test_::cctest::test_disasm_regex_helper::{Closure, Closure_2, RegexParser};
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn __is_null(__ptr: Option<unsafe fn() -> MaybeLocal<Value>>) -> bool { __ptr.is_none() }

pub static CREATE_POLICY: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_call_function_with_stack_pointer_checks_closure),
    __destroy: Some(__policy::__large_destroy_c_call_function_with_stack_pointer_checks_closure),
    __is_null: false,
    __type_info: Ptr::null(),
});

impl __policy {
    pub unsafe extern "C" fn __large_clone_c_call_function_with_stack_pointer_checks_closure(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<CallFunctionWithStackPointerChecksClosure>(Ptr::new(p0)).raw()
    }

    pub unsafe extern "C" fn __large_destroy_c_call_function_with_stack_pointer_checks_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<CallFunctionWithStackPointerChecksClosure>(Ptr::new(p0))
    }
}

impl __policy_func<unsafe fn(*const __policy_storage) -> f64> {
    pub unsafe fn __call_func_plain_test_fast_api_calls_string_closure(p0: *const __policy_storage) -> f64 {
        Self::__call_func::<TestFastApiCallsStringClosure_3, ()>(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn construct_from_test_fast_api_calls_string_closure(&self, __f: Ptr<TestFastApiCallsStringClosure_3>) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_fast_api_calls_string_closure);
        self.m().__policy = __policy::__create::<TestFastApiCallsStringClosure_3>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            self.__buf.__small.p().cast::<TestFastApiCallsStringClosure_3>();
        } else {
            *self.__buf.__large().m() = rt::operator_new(size_of::<TestFastApiCallsStringClosure_3>());
        }
    }

    #[inline]
    pub unsafe fn new_copy_10(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_27(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage) -> f32> {
    pub unsafe fn __call_func_plain_test_fast_api_calls_string_closure_2(p0: *const __policy_storage) -> f32 {
        Self::__call_func::<TestFastApiCallsStringClosure_2, ()>(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn construct_from_test_fast_api_calls_string_closure_2(
        &self,
        __f: Ptr<TestFastApiCallsStringClosure_2>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_fast_api_calls_string_closure_2);
        self.m().__policy = __policy::__create::<TestFastApiCallsStringClosure_2>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            self.__buf.__small.p().cast::<TestFastApiCallsStringClosure_2>();
        } else {
            *self.__buf.__large().m() = rt::operator_new(size_of::<TestFastApiCallsStringClosure_2>());
        }
    }

    #[inline]
    pub unsafe fn new_copy_15(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_32(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage) -> isize> {
    pub unsafe fn __call_func_plain_test_fast_api_calls_string_closure_3(p0: *const __policy_storage) -> isize {
        Self::__call_func::<TestFastApiCallsStringClosure_4, ()>(Ptr::new(p0))
    }

    pub unsafe fn __call_func_plain_test_fast_api_calls_string_closure_4(p0: *const __policy_storage) -> isize {
        Self::__call_func::<TestFastApiCallsStringClosure_5, ()>(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn construct_from_test_fast_api_calls_string_closure_3(
        &self,
        __f: Ptr<TestFastApiCallsStringClosure_4>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_fast_api_calls_string_closure_3);
        self.m().__policy = __policy::__create::<TestFastApiCallsStringClosure_4>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            self.__buf.__small.p().cast::<TestFastApiCallsStringClosure_4>();
        } else {
            *self.__buf.__large().m() = rt::operator_new(size_of::<TestFastApiCallsStringClosure_4>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_fast_api_calls_string_closure_4(
        &self,
        __f: Ptr<TestFastApiCallsStringClosure_5>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_fast_api_calls_string_closure_4);
        self.m().__policy = __policy::__create::<TestFastApiCallsStringClosure_5>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            self.__buf.__small.p().cast::<TestFastApiCallsStringClosure_5>();
        } else {
            *self.__buf.__large().m() = rt::operator_new(size_of::<TestFastApiCallsStringClosure_5>());
        }
    }

    #[inline]
    pub unsafe fn new_copy_18(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_38(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage) -> u32> {
    pub unsafe fn __call_func_plain_test_fast_api_calls_string_closure_5(p0: *const __policy_storage) -> u32 {
        Self::__call_func::<TestFastApiCallsStringClosure, ()>(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn construct_from_test_fast_api_calls_string_closure_5(&self, __f: Ptr<TestFastApiCallsStringClosure>) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_fast_api_calls_string_closure_5);
        self.m().__policy = __policy::__create::<TestFastApiCallsStringClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            self.__buf.__small.p().cast::<TestFastApiCallsStringClosure>();
        } else {
            *self.__buf.__large().m() = rt::operator_new(size_of::<TestFastApiCallsStringClosure>());
        }
    }

    #[inline]
    pub unsafe fn new_copy_109(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_150(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage) -> usize> {
    pub unsafe fn __call_func_plain_test_fast_api_calls_string_closure_6(p0: *const __policy_storage) -> usize {
        Self::__call_func::<TestFastApiCallsStringClosure_6, ()>(Ptr::new(p0))
    }

    pub unsafe fn __call_func_plain_test_fast_api_calls_string_closure_7(p0: *const __policy_storage) -> usize {
        Self::__call_func::<TestFastApiCallsStringClosure_7, ()>(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn construct_from_test_fast_api_calls_string_closure_6(
        &self,
        __f: Ptr<TestFastApiCallsStringClosure_6>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_fast_api_calls_string_closure_6);
        self.m().__policy = __policy::__create::<TestFastApiCallsStringClosure_6>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            self.__buf.__small.p().cast::<TestFastApiCallsStringClosure_6>();
        } else {
            *self.__buf.__large().m() = rt::operator_new(size_of::<TestFastApiCallsStringClosure_6>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_test_fast_api_calls_string_closure_7(
        &self,
        __f: Ptr<TestFastApiCallsStringClosure_7>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_fast_api_calls_string_closure_7);
        self.m().__policy = __policy::__create::<TestFastApiCallsStringClosure_7>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            self.__buf.__small.p().cast::<TestFastApiCallsStringClosure_7>();
        } else {
            *self.__buf.__large().m() = rt::operator_new(size_of::<TestFastApiCallsStringClosure_7>());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage) -> MaybeLocal<Value>> {
    #[inline]
    pub unsafe fn __call_func_fn(__buf: Ptr<__policy_storage>) -> MaybeLocal<Value> {
        let func = __buf.__small.p().cast::<Option<unsafe fn() -> MaybeLocal<Value>>>();
        __invoke_r_2::<_, Option<unsafe fn() -> MaybeLocal<Value>>, Option<unsafe fn() -> MaybeLocal<Value>>, _, _>(
            *func,
        )
    }

    pub unsafe fn __call_func_plain_fn(p0: *const __policy_storage) -> MaybeLocal<Value> {
        Self::__call_func_fn(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn construct_from_fn_7(&self, __f: Option<unsafe fn() -> MaybeLocal<Value>>) {
        self.m().__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_fn);
        self.m().__policy = __policy::__create::<Option<unsafe fn() -> MaybeLocal<Value>>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<Option<unsafe fn() -> MaybeLocal<Value>>>(), __f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<Option<unsafe fn() -> MaybeLocal<Value>>>())
                    .cast::<Option<unsafe fn() -> MaybeLocal<Value>>>(),
                __f,
            )
            .cast();
        }
    }
}

impl __policy_func_89 {
    pub unsafe fn __call_func_plain_test_allocate_name_dictionary_closure(
        p0: *const __policy_storage,
        p1: *mut CodeStubAssembler,
        p2: *mut TNode<IntPtrT>,
    ) -> TNode<NameDictionary> {
        Self::__call_func_with_2_args::<TestAllocateNameDictionaryClosure, Ptr<CodeStubAssembler>, _, _, _>(
            Ptr::new(p0),
            Ptr::new(p1),
            *p2,
        )
    }

    #[inline]
    pub unsafe fn construct_from_test_allocate_name_dictionary_closure(
        &self,
        __f: Ptr<TestAllocateNameDictionaryClosure>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_allocate_name_dictionary_closure);
        self.m().__policy = __policy::__create::<TestAllocateNameDictionaryClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            self.__buf.__small.p().cast::<TestAllocateNameDictionaryClosure>();
        } else {
            *self.__buf.__large().m() = rt::operator_new(size_of::<TestAllocateNameDictionaryClosure>());
        }
    }

    #[inline]
    pub unsafe fn destroy_187(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func_92 {
    pub unsafe fn __call_func_plain_test_allocate_ordered_hash_map_closure(
        p0: *const __policy_storage,
        p1: *mut CodeStubAssembler,
        p2: *mut TNode<IntPtrT>,
    ) -> TNode<OrderedHashMap> {
        Self::__call_func_with_2_args::<TestAllocateOrderedHashMapClosure, Ptr<CodeStubAssembler>, _, _, _>(
            Ptr::new(p0),
            Ptr::new(p1),
            *p2,
        )
    }

    #[inline]
    pub unsafe fn construct_from_test_allocate_ordered_hash_map_closure(
        &self,
        __f: Ptr<TestAllocateOrderedHashMapClosure>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_allocate_ordered_hash_map_closure);
        self.m().__policy = __policy::__create::<TestAllocateOrderedHashMapClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            self.__buf.__small.p().cast::<TestAllocateOrderedHashMapClosure>();
        } else {
            *self.__buf.__large().m() = rt::operator_new(size_of::<TestAllocateOrderedHashMapClosure>());
        }
    }

    #[inline]
    pub unsafe fn destroy_191(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func_93 {
    pub unsafe fn __call_func_plain_test_allocate_ordered_hash_set_closure(
        p0: *const __policy_storage,
        p1: *mut CodeStubAssembler,
        p2: *mut TNode<IntPtrT>,
    ) -> TNode<OrderedHashSet> {
        Self::__call_func_with_2_args::<TestAllocateOrderedHashSetClosure, Ptr<CodeStubAssembler>, _, _, _>(
            Ptr::new(p0),
            Ptr::new(p1),
            *p2,
        )
    }

    #[inline]
    pub unsafe fn construct_from_test_allocate_ordered_hash_set_closure(
        &self,
        __f: Ptr<TestAllocateOrderedHashSetClosure>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_allocate_ordered_hash_set_closure);
        self.m().__policy = __policy::__create::<TestAllocateOrderedHashSetClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            self.__buf.__small.p().cast::<TestAllocateOrderedHashSetClosure>();
        } else {
            *self.__buf.__large().m() = rt::operator_new(size_of::<TestAllocateOrderedHashSetClosure>());
        }
    }

    #[inline]
    pub unsafe fn destroy_192(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func_94 {
    pub unsafe fn __call_func_plain_test_allocate_ordered_name_dictionary_closure(
        p0: *const __policy_storage,
        p1: *mut CodeStubAssembler,
        p2: *mut TNode<IntPtrT>,
    ) -> TNode<OrderedNameDictionary> {
        Self::__call_func_with_2_args::<TestAllocateOrderedNameDictionaryClosure, Ptr<CodeStubAssembler>, _, _, _>(
            Ptr::new(p0),
            Ptr::new(p1),
            *p2,
        )
    }

    #[inline]
    pub unsafe fn construct_from_test_allocate_ordered_name_dictionary_closure(
        &self,
        __f: Ptr<TestAllocateOrderedNameDictionaryClosure>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_allocate_ordered_name_dictionary_closure);
        self.m().__policy = __policy::__create::<TestAllocateOrderedNameDictionaryClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            self.__buf.__small.p().cast::<TestAllocateOrderedNameDictionaryClosure>();
        } else {
            *self.__buf.__large().m() = rt::operator_new(size_of::<TestAllocateOrderedNameDictionaryClosure>());
        }
    }

    #[inline]
    pub unsafe fn destroy_193(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *const RegexParser)> {
    pub unsafe fn __call_func_plain_closure_regex_parser(p0: *const __policy_storage, p1: *const RegexParser) {
        Self::__call_func_with_arg_closure::<RegexParser>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __call_func_plain_closure_regex_parser_2(p0: *const __policy_storage, p1: *const RegexParser) {
        Self::__call_func_with_arg_closure::<RegexParser>(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn construct_from_closure_2(&self, __f: Ptr<Closure_2>) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_closure_regex_parser);
        self.m().__policy = __policy::__create::<Closure_2>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            self.__buf.__small.p().cast::<Closure_2>();
        } else {
            *self.__buf.__large().m() = rt::operator_new(size_of::<Closure_2>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_closure_3(&self, __f: Ptr<Closure>) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_closure_regex_parser_2);
        self.m().__policy = __policy::__create::<Closure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            self.__buf.__small.p().cast::<Closure>();
        } else {
            *self.__buf.__large().m() = rt::operator_new(size_of::<Closure>());
        }
    }

    #[inline]
    pub unsafe fn destroy_227(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut TNode<IntPtrT>)> {
    pub unsafe fn __call_func_plain_call_function_with_stack_pointer_checks_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<IntPtrT>,
    ) {
        Self::__call_func_with_arg_2::<CallFunctionWithStackPointerChecksClosure, _, _, _>(Ptr::new(p0), *p1)
    }

    #[inline]
    pub unsafe fn construct_from_call_function_with_stack_pointer_checks_closure(
        &self,
        __f: Ptr<CallFunctionWithStackPointerChecksClosure>,
    ) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_call_function_with_stack_pointer_checks_closure);
        self.m().__policy = __policy::__create::<CallFunctionWithStackPointerChecksClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(self.__buf.__small.p().cast::<CallFunctionWithStackPointerChecksClosure>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<CallFunctionWithStackPointerChecksClosure>())
                    .cast::<CallFunctionWithStackPointerChecksClosure>(),
                *__f,
            )
            .cast();
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut TNode<JSAny>)> {
    pub unsafe fn __call_func_plain_test_arguments_for_each_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<JSAny>,
    ) {
        Self::__call_func_with_arg::<TestArgumentsForEachClosure, _, _>(Ptr::new(p0), *p1)
    }

    #[inline]
    pub unsafe fn construct_from_test_arguments_for_each_closure(&self, __f: Ptr<TestArgumentsForEachClosure>) {
        self.m().__policy = __policy::__create_empty_2();
        if functional::__is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_test_arguments_for_each_closure);
        self.m().__policy = __policy::__create::<TestArgumentsForEachClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<TestArgumentsForEachClosure>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<TestArgumentsForEachClosure>()).cast::<TestArgumentsForEachClosure>(),
                *__f,
            )
            .cast();
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage) -> bool> {
    #[inline]
    pub unsafe fn new_copy(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }
}

impl __policy_func<unsafe fn(*const __policy_storage) -> i32> {
    #[inline]
    pub unsafe fn new_copy_16(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_34(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage) -> *mut rt::c_void> {
    #[inline]
    pub unsafe fn new_copy_173(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_304(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func_77 {
    #[inline]
    pub unsafe fn destroy_162(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func_78 {
    #[inline]
    pub unsafe fn destroy_164(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func_79 {
    #[inline]
    pub unsafe fn destroy_165(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func_80 {
    #[inline]
    pub unsafe fn destroy_166(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func_105 {
    #[inline]
    pub unsafe fn destroy_246(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl rt::Destroy for function<*const __policy_storage, *const RegexParser> {
    #[inline(always)]
    unsafe fn destroy(this: *mut function<*const __policy_storage, *const RegexParser>) {
        function::<*const __policy_storage, *const RegexParser>::destroy(&*this)
    }
}

impl __hash_impl<isize> {
    #[inline]
    pub unsafe fn call(self, __v: isize) -> usize { __v as usize }
}

rt::derives!(hash<isize> as __hash_impl<isize>);
