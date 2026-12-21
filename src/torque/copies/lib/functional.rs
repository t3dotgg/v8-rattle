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
use crate::lib::compare::{CmpUnspecifiedParam, lt_strong_ordering};
use crate::lib::functional::{
    LessVoid, __is_null, __is_null_fn_3, __policy, __policy_func, __policy_storage, __throw_bad_function_call,
    equal_to, function, function_7, less,
};
use crate::lib::ostream::ostream;
use crate::lib::string::{cmp, string};
use crate::lib::type_traits::false_type;
use crate::lib::vector::TypeVector;
use crate::src::torque::ast::Expression;
use crate::src::torque::copies::builtin::FN_TYPE_INFO;
use crate::src::torque::copies::lib::type_traits::{__invoke_r_location_reference, __invoke_r_void};
use crate::src::torque::copies::lib::vector::eq;
use crate::src::torque::earley_parser::Item;
use crate::src::torque::implementation_visitor::{
    GENERATE_ARRAY_LENGTH_CLOSURE_TYPE_INFO, GENERATE_MACRO_FUNCTION_DECLARATION_CLOSURE_TYPE_INFO,
    GenerateArrayLengthClosure, GenerateMacroFunctionDeclarationClosure,
    IMPLEMENTATION_VISITOR_GENERATE_EXPORTED_MACROS_ASSEMBLER_CLOSURE_2_TYPE_INFO,
    IMPLEMENTATION_VISITOR_GENERATE_EXPORTED_MACROS_ASSEMBLER_CLOSURE_TYPE_INFO,
    ImplementationVisitorGenerateExportedMacrosAssemblerClosure,
    ImplementationVisitorGenerateExportedMacrosAssemblerClosure_2, LocationReference, VISIT_CLOSURE_TYPE_INFO,
    VisitClosure, WRITE_FIELD_OFFSET_GETTER_CLOSURE_TYPE_INFO, WriteFieldOffsetGetterClosure,
};
use crate::src::torque::instructions::DefinitionLocation;
use crate::src::torque::ls::json::JsonValue;
use crate::src::torque::source_positions::SourceId;
use crate::src::torque::types::{BuiltinPointerType, UnionType};
use rt::{Place as _, Ptr, Text as _};

pub static CREATE_POLICY_WRITE_FIELD_OFFSET_GETTER_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: None,
    __destroy: None,
    __is_null: false,
    __type_info: WRITE_FIELD_OFFSET_GETTER_CLOSURE_TYPE_INFO.p().cast(),
});

pub static CREATE_POLICY_FN: rt::Const<__policy> =
    rt::Const::new(__policy { __clone: None, __destroy: None, __is_null: false, __type_info: FN_TYPE_INFO.p().cast() });

pub static CREATE_POLICY_GENERATE_EXPORTED_MACROS_ASSEMBLER_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: None,
    __destroy: None,
    __is_null: false,
    __type_info: IMPLEMENTATION_VISITOR_GENERATE_EXPORTED_MACROS_ASSEMBLER_CLOSURE_2_TYPE_INFO.p().cast(),
});

pub static CREATE_POLICY_GENERATE_MACRO_FUNCTION_DECLARATION_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_generate_macro_function_declaration_closure),
    __destroy: Some(__policy::__large_destroy_c_generate_macro_function_declaration_closure),
    __is_null: false,
    __type_info: GENERATE_MACRO_FUNCTION_DECLARATION_CLOSURE_TYPE_INFO.p().cast(),
});

pub static CREATE_POLICY_GENERATE_ARRAY_LENGTH_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_generate_array_length_closure),
    __destroy: Some(__policy::__large_destroy_c_generate_array_length_closure),
    __is_null: false,
    __type_info: GENERATE_ARRAY_LENGTH_CLOSURE_TYPE_INFO.p().cast(),
});

pub static CREATE_POLICY_VISIT_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_visit_closure),
    __destroy: Some(__policy::__large_destroy_c_visit_closure),
    __is_null: false,
    __type_info: VISIT_CLOSURE_TYPE_INFO.p().cast(),
});

pub static CREATE_POLICY_GENERATE_EXPORTED_MACROS_ASSEMBLER_CLOSURE_2: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_generate_exported_macros_assembler_closure),
    __destroy: Some(__policy::__large_destroy_c_generate_exported_macros_assembler_closure),
    __is_null: false,
    __type_info: IMPLEMENTATION_VISITOR_GENERATE_EXPORTED_MACROS_ASSEMBLER_CLOSURE_TYPE_INFO.p().cast(),
});

impl __policy {
    #[inline]
    pub unsafe fn __large_clone_generate_array_length_closure(__s: Ptr<rt::c_void>) -> Ptr<rt::c_void> {
        let f = __s.cast::<GenerateArrayLengthClosure>();
        ({
            let p = rt::operator_new(size_of::<GenerateArrayLengthClosure>()).cast::<GenerateArrayLengthClosure>();
            p.construct_copy(f);
            p
        })
        .cast()
    }

    pub unsafe extern "C" fn __large_clone_c_generate_array_length_closure(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone_generate_array_length_closure(Ptr::new(p0)).raw()
    }

    pub unsafe extern "C" fn __large_clone_c_generate_macro_function_declaration_closure(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone_4::<GenerateMacroFunctionDeclarationClosure>(Ptr::new(p0)).raw()
    }

    pub unsafe extern "C" fn __large_clone_c_visit_closure(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<VisitClosure>(Ptr::new(p0)).raw()
    }

    pub unsafe extern "C" fn __large_clone_c_generate_exported_macros_assembler_closure(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone_4::<ImplementationVisitorGenerateExportedMacrosAssemblerClosure>(Ptr::new(p0)).raw()
    }

    #[inline]
    pub unsafe fn __large_destroy_generate_array_length_closure(__s: Ptr<rt::c_void>) {
        if !__s.cast::<GenerateArrayLengthClosure>().is_null() {
            __s.cast::<GenerateArrayLengthClosure>().destroy();
            rt::operator_delete(__s);
        }
    }

    pub unsafe extern "C" fn __large_destroy_c_generate_array_length_closure(p0: *mut rt::c_void) {
        Self::__large_destroy_generate_array_length_closure(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn __large_destroy_generate_macro_function_declaration_closure(__s: Ptr<rt::c_void>) {
        if !__s.cast::<GenerateMacroFunctionDeclarationClosure>().is_null() {
            __s.cast::<GenerateMacroFunctionDeclarationClosure>().destroy();
            rt::operator_delete(__s);
        }
    }

    pub unsafe extern "C" fn __large_destroy_c_generate_macro_function_declaration_closure(p0: *mut rt::c_void) {
        Self::__large_destroy_generate_macro_function_declaration_closure(Ptr::new(p0))
    }

    pub unsafe extern "C" fn __large_destroy_c_visit_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<VisitClosure>(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn __large_destroy_generate_exported_macros_assembler_closure(__s: Ptr<rt::c_void>) {
        if !__s.cast::<ImplementationVisitorGenerateExportedMacrosAssemblerClosure>().is_null() {
            __s.cast::<ImplementationVisitorGenerateExportedMacrosAssemblerClosure>().destroy();
            rt::operator_delete(__s);
        }
    }

    pub unsafe extern "C" fn __large_destroy_c_generate_exported_macros_assembler_closure(p0: *mut rt::c_void) {
        Self::__large_destroy_generate_exported_macros_assembler_closure(Ptr::new(p0))
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut ostream, usize, usize)> {
    #[inline]
    pub unsafe fn __empty_func_ostream(p1: Ptr<__policy_storage>, p2: Ptr<ostream>, p3: usize, p4: usize) {
        __throw_bad_function_call()
    }

    pub unsafe fn __empty_func_plain_ostream(p0: *const __policy_storage, p1: *mut ostream, p2: usize, p3: usize) {
        Self::__empty_func_ostream(Ptr::new(p0), Ptr::new(p1), p2, p3)
    }

    pub unsafe fn __call_func_plain_generate_macro_function_declaration_closure(
        p0: *const __policy_storage,
        p1: *mut ostream,
        p2: usize,
        p3: usize,
    ) {
        Self::__call_func_with_3_args_3::<GenerateMacroFunctionDeclarationClosure>(Ptr::new(p0), Ptr::new(p1), p2, p3)
    }

    pub unsafe fn __call_func_plain_generate_exported_macros_assembler_closure_usize(
        p0: *const __policy_storage,
        p1: *mut ostream,
        p2: usize,
        p3: usize,
    ) {
        Self::__call_func_with_3_args_3::<ImplementationVisitorGenerateExportedMacrosAssemblerClosure>(
            Ptr::new(p0),
            Ptr::new(p1),
            p2,
            p3,
        )
    }

    #[inline]
    pub unsafe fn new_123() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_ostream),
            __policy: __policy::__create_empty(),
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_macro_function_declaration_closure(
        &self,
        __f: Ptr<GenerateMacroFunctionDeclarationClosure>,
    ) {
        self.m().__policy = __policy::__create_empty();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_generate_macro_function_declaration_closure);
        self.m().__policy = __policy::__create::<GenerateMacroFunctionDeclarationClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(
                self.__buf.__small.p().cast::<GenerateMacroFunctionDeclarationClosure>(),
                GenerateMacroFunctionDeclarationClosure::new_move(__f),
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<GenerateMacroFunctionDeclarationClosure>())
                    .cast::<GenerateMacroFunctionDeclarationClosure>(),
                GenerateMacroFunctionDeclarationClosure::new_move(__f),
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_exported_macros_assembler_closure_2(
        &self,
        __f: Ptr<ImplementationVisitorGenerateExportedMacrosAssemblerClosure>,
    ) {
        self.m().__policy = __policy::__create_empty();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_generate_exported_macros_assembler_closure_usize);
        self.m().__policy = __policy::__create::<ImplementationVisitorGenerateExportedMacrosAssemblerClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(
                self.__buf.__small.p().cast::<ImplementationVisitorGenerateExportedMacrosAssemblerClosure>(),
                ImplementationVisitorGenerateExportedMacrosAssemblerClosure::new_move(__f),
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<ImplementationVisitorGenerateExportedMacrosAssemblerClosure>())
                    .cast::<ImplementationVisitorGenerateExportedMacrosAssemblerClosure>(),
                ImplementationVisitorGenerateExportedMacrosAssemblerClosure::new_move(__f),
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn destroy_236(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }

    #[inline]
    pub unsafe fn assign_move_fn_4(&self, __f: Ptr<Self>) -> Ptr<Self> {
        self.assign_94(Ptr::null());
        self.m().__buf = __f.__buf;
        self.m().__func = __f.__func;
        self.m().__policy = __f.__policy;
        __f.m().__policy = __policy::__create_empty();
        __f.m().__func = None;
        self.p()
    }

    #[inline]
    pub unsafe fn assign_94(&self, p1: Ptr<rt::c_void>) -> Ptr<Self> {
        let p = self.__policy;
        self.m().__policy = __policy::__create_empty();
        self.m().__func = None;
        if p.__destroy.is_some() {
            rt::known(p.__destroy)((*self.__buf.__large()).raw());
        }
        self.p()
    }
}

impl __policy_func<unsafe fn(*mut LocationReference, *const __policy_storage)> {
    #[inline]
    pub unsafe fn __call_func_generate_array_length_closure(ret: Ptr<LocationReference>, __buf: Ptr<__policy_storage>) {
        let func = (*__buf.__large()).cast::<GenerateArrayLengthClosure>();
        rt::ok!(__invoke_r_location_reference(ret, func));
    }

    pub unsafe fn __call_func_plain_generate_array_length_closure(
        p0: *mut LocationReference,
        p1: *const __policy_storage,
    ) {
        Self::__call_func_generate_array_length_closure(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn construct_from_generate_array_length_closure(&self, __f: Ptr<GenerateArrayLengthClosure>) {
        self.m().__policy = __policy::__create_empty();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_generate_array_length_closure);
        self.m().__policy = __policy::__create::<GenerateArrayLengthClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            let p = self.__buf.__small.p().cast::<GenerateArrayLengthClosure>();
            p.construct_move(__f);
        } else {
            *self.__buf.__large().m() = ({
                let p = rt::operator_new(size_of::<GenerateArrayLengthClosure>()).cast::<GenerateArrayLengthClosure>();

                p.construct_move(__f);
                p
            })
            .cast();
        }
    }

    #[inline]
    pub unsafe fn new_copy_136(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_103(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__destroy.is_some() {
            __f.m().__policy = __policy::__create_empty();
            __f.m().__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_216(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }

    #[inline]
    pub unsafe fn call_fn_2(&self, ret: Ptr<LocationReference>) {
        rt::ok!(rt::known(self.__func)(ret.raw(), self.__buf.p().raw()));
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut ostream)> {
    #[inline]
    pub unsafe fn __call_func_visit_closure(__buf: Ptr<__policy_storage>, __args: Ptr<ostream>) {
        let func = (*__buf.__large()).cast::<VisitClosure>();
        rt::ok!(__invoke_r_void(func, __args));
    }

    pub unsafe fn __call_func_plain_visit_closure(p0: *const __policy_storage, p1: *mut ostream) {
        Self::__call_func_visit_closure(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __call_func_plain_write_field_offset_getter_closure(p0: *const __policy_storage, p1: *mut ostream) {
        Self::__call_func_with_arg::<WriteFieldOffsetGetterClosure, Ptr<ostream>, _>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __call_func_plain_generate_exported_macros_assembler_closure(
        p0: *const __policy_storage,
        p1: *mut ostream,
    ) {
        Self::__call_func_with_arg::<ImplementationVisitorGenerateExportedMacrosAssemblerClosure_2, Ptr<ostream>, _>(
            Ptr::new(p0),
            Ptr::new(p1),
        )
    }

    #[inline]
    pub unsafe fn construct_from_visit_closure(&self, __f: Ptr<VisitClosure>) {
        self.m().__policy = __policy::__create_empty();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_visit_closure);
        self.m().__policy = __policy::__create::<VisitClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<false>() {
            rt::new_at(self.__buf.__small.p().cast::<VisitClosure>(), *__f);
        } else {
            *self.__buf.__large().m() =
                rt::new_at(rt::operator_new(size_of::<VisitClosure>()).cast::<VisitClosure>(), *__f).cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_write_field_offset_getter_closure(&self, __f: Ptr<WriteFieldOffsetGetterClosure>) {
        self.m().__policy = __policy::__create_empty();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_write_field_offset_getter_closure);
        self.m().__policy = __policy::__create::<WriteFieldOffsetGetterClosure>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<WriteFieldOffsetGetterClosure>(), *__f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<WriteFieldOffsetGetterClosure>()).cast::<WriteFieldOffsetGetterClosure>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_exported_macros_assembler_closure(
        &self,
        __f: Ptr<ImplementationVisitorGenerateExportedMacrosAssemblerClosure_2>,
    ) {
        self.m().__policy = __policy::__create_empty();
        if __is_null(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_generate_exported_macros_assembler_closure);
        self.m().__policy = __policy::__create::<ImplementationVisitorGenerateExportedMacrosAssemblerClosure_2>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(
                self.__buf.__small.p().cast::<ImplementationVisitorGenerateExportedMacrosAssemblerClosure_2>(),
                *__f,
            );
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<ImplementationVisitorGenerateExportedMacrosAssemblerClosure_2>())
                    .cast::<ImplementationVisitorGenerateExportedMacrosAssemblerClosure_2>(),
                *__f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn destroy_235(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }

    #[inline]
    pub unsafe fn call_ostream(&self, __args: Ptr<ostream>) {
        rt::ok!(rt::known(self.__func)(self.__buf.p().raw(), __args.raw()));
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut JsonValue)> {
    pub unsafe fn __call_func_plain_fn_json_value(p0: *const __policy_storage, p1: *mut JsonValue) {
        Self::__call_func_with_arg_fn_2::<JsonValue>(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn construct_from_fn_12(&self, __f: Option<unsafe fn(*mut JsonValue)>) {
        self.m().__policy = __policy::__create_empty();
        if __is_null_fn_3::<JsonValue>(__f) {
            return;
        }
        self.m().__func = Some(Self::__call_func_plain_fn_json_value);
        self.m().__policy = __policy::__create::<Option<unsafe fn(*mut JsonValue)>>();
        if (false_type { _empty: 0, _of: PhantomData }).to_value_type::<true>() {
            rt::new_at(self.__buf.__small.p().cast::<Option<unsafe fn(*mut JsonValue)>>(), __f);
        } else {
            *self.__buf.__large().m() = rt::new_at(
                rt::operator_new(size_of::<Option<unsafe fn(*mut JsonValue)>>())
                    .cast::<Option<unsafe fn(*mut JsonValue)>>(),
                __f,
            )
            .cast();
        }
    }

    #[inline]
    pub unsafe fn new_copy_170(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_299(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut Expression)> {
    #[inline]
    pub unsafe fn new_copy_169(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_298(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl rt::Destroy for __policy_func<unsafe fn(*mut LocationReference, *const __policy_storage)> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __policy_func<unsafe fn(*mut LocationReference, *const __policy_storage)>) {
        __policy_func::<unsafe fn(*mut LocationReference, *const __policy_storage)>::destroy_216(&*this)
    }
}

impl rt::Destroy for __policy_func<unsafe fn(*const __policy_storage, *mut ostream)> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __policy_func<unsafe fn(*const __policy_storage, *mut ostream)>) {
        __policy_func::<unsafe fn(*const __policy_storage, *mut ostream)>::destroy_235(&*this)
    }
}

impl rt::Destroy for __policy_func<unsafe fn(*const __policy_storage, *mut ostream, usize, usize)> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __policy_func<unsafe fn(*const __policy_storage, *mut ostream, usize, usize)>) {
        __policy_func::<unsafe fn(*const __policy_storage, *mut ostream, usize, usize)>::destroy_236(&*this)
    }
}

impl rt::Destroy for __policy_func<unsafe fn(*const __policy_storage, *mut Expression)> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __policy_func<unsafe fn(*const __policy_storage, *mut Expression)>) {
        __policy_func::<unsafe fn(*const __policy_storage, *mut Expression)>::destroy_298(&*this)
    }
}

impl rt::Destroy for __policy_func<unsafe fn(*const __policy_storage, *mut JsonValue)> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __policy_func<unsafe fn(*const __policy_storage, *mut JsonValue)>) {
        __policy_func::<unsafe fn(*const __policy_storage, *mut JsonValue)>::destroy_299(&*this)
    }
}

impl function_7<*mut ostream, usize> {
    /// construct/copy/destroy:
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __f: __policy_func::<unsafe fn(*const __policy_storage, *mut ostream, usize, usize)>::new_123() }
    }

    #[inline]
    pub unsafe fn assign_move(&self, __f: Ptr<Self>) -> Ptr<Self> {
        self.__f.assign_move_fn_4(__f.__f.p());
        self.p()
    }
}

impl function<*mut LocationReference> {
    /// function invocation:
    #[inline]
    pub unsafe fn call_fn(&self, ret: Ptr<LocationReference>) {
        rt::ok!(self.__f.call_fn_2(ret));
    }
}

impl function<*const __policy_storage, *mut ostream> {
    #[inline]
    pub unsafe fn call_ostream(&self, __args: Ptr<ostream>) {
        rt::ok!(self.__f.call_ostream(__args));
    }
}

impl rt::Destroy for function<*mut LocationReference> {
    #[inline(always)]
    unsafe fn destroy(this: *mut function<*mut LocationReference>) {
        <function<*mut LocationReference>>::destroy(&*this)
    }
}

impl rt::Destroy for function<*const __policy_storage, *mut ostream> {
    #[inline(always)]
    unsafe fn destroy(this: *mut function<*const __policy_storage, *mut ostream>) {
        function::<*const __policy_storage, *mut ostream>::destroy(&*this)
    }
}

impl rt::Destroy for function<*const __policy_storage, *mut Expression> {
    #[inline(always)]
    unsafe fn destroy(this: *mut function<*const __policy_storage, *mut Expression>) {
        function::<*const __policy_storage, *mut Expression>::destroy(&*this)
    }
}

impl rt::Destroy for function<*const __policy_storage, *mut JsonValue> {
    #[inline(always)]
    unsafe fn destroy(this: *mut function<*const __policy_storage, *mut JsonValue>) {
        function::<*const __policy_storage, *mut JsonValue>::destroy(&*this)
    }
}

impl equal_to<TypeVector> {
    #[inline]
    pub unsafe fn call_type_vector(self, __x: Ptr<TypeVector>, __y: Ptr<TypeVector>) -> bool { eq(__x, __y) }
}

impl equal_to<BuiltinPointerType> {
    #[inline]
    pub unsafe fn call_builtin_pointer_type(self, __x: Ptr<BuiltinPointerType>, __y: Ptr<BuiltinPointerType>) -> bool {
        (*__x).eq(__y)
    }
}

impl equal_to<Item> {
    #[inline]
    pub unsafe fn call_item(self, __x: Ptr<Item>, __y: Ptr<Item>) -> bool { (*__x).eq(__y) }
}

impl equal_to<UnionType> {
    #[inline]
    pub unsafe fn call_union_type(self, __x: Ptr<UnionType>, __y: Ptr<UnionType>) -> bool { (*__x).eq(__y) }
}

impl less<string> {
    #[inline]
    pub unsafe fn call(self, __x: Ptr<string>, __y: Ptr<string>) -> bool {
        lt_strong_ordering(cmp(__x, __y), CmpUnspecifiedParam { _empty: 0 })
    }
}

impl less<SourceId> {
    #[inline]
    pub unsafe fn call(self, __x: SourceId, __y: SourceId) -> bool { __x.lt(__y) }
}

impl LessVoid {
    #[inline]
    pub unsafe fn call_fn(
        self,
        __t: Option<unsafe fn(*mut Ptr<i8>) -> bool>,
        __u: Option<unsafe fn(*mut Ptr<i8>) -> bool>,
    ) -> bool {
        rt::fn_address(__t) < rt::fn_address(__u)
    }

    #[inline]
    pub unsafe fn call_definition_location(self, __t: Ptr<DefinitionLocation>, __u: Ptr<DefinitionLocation>) -> bool {
        (*__t).lt(__u)
    }

    #[inline]
    pub unsafe fn call_source_id(self, __t: SourceId, __u: SourceId) -> bool { __t.lt(__u) }
}
