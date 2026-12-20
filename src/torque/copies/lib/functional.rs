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

use crate::lib::compare::{CmpUnspecifiedParam, lt_strong_ordering};
use crate::lib::functional::{
    LessVoid, __is_null, __is_null_fn_3, __policy, __policy_func, __policy_storage, __throw_bad_function_call,
    equal_to, function, function_7, less,
};
use crate::lib::ostream::ostream;
use crate::lib::string::{cmp, string};
use crate::lib::type_traits::{__invoke_r_ref_void, __invoke_r_void, false_type};
use crate::lib::typeinfo::type_info;
use crate::lib::vector::TypeVector;
use crate::src::torque::ast::Expression;
use crate::src::torque::copies::builtin::FN_TYPE_INFO;
use crate::src::torque::copies::lib::type_traits::{
    __invoke_r_fn, __invoke_r_generate_array_length_closure, __invoke_r_visit_closure, __invoke_usize,
};
use crate::src::torque::copies::lib::vector::eq;
use crate::src::torque::implementation_visitor::{
    GENERATE_ARRAY_LENGTH_CLOSURE_TYPE_INFO, GENERATE_MACRO_FUNCTION_DECLARATION_CLOSURE_TYPE_INFO,
    GenerateArrayLengthClosure, GenerateMacroFunctionDeclarationClosure,
    IMPLEMENTATION_VISITOR_GENERATE_EXPORTED_MACROS_ASSEMBLER_CLOSURE_2_TYPE_INFO,
    IMPLEMENTATION_VISITOR_GENERATE_EXPORTED_MACROS_ASSEMBLER_CLOSURE_TYPE_INFO,
    ImplementationVisitorGenerateExportedMacrosAssemblerClosure,
    ImplementationVisitorGenerateExportedMacrosAssemblerClosure_2, LocationReference, VISIT_CLOSURE_TYPE_INFO,
    VisitClosure, WRITE_FIELD_OFFSET_GETTER_CLOSURE_TYPE_INFO, WriteFieldOffsetGetterClosure,
};
use crate::src::torque::ls::json::JsonValue;
use crate::src::torque::source_positions::SourceId;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::HashKeyUsizePair;

pub static CREATE_POLICY_WRITE_FIELD_OFFSET_GETTER_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: None,
    __destroy: None,
    __is_null: false,
    __type_info: WRITE_FIELD_OFFSET_GETTER_CLOSURE_TYPE_INFO.p() as *const type_info,
});

pub static CREATE_POLICY_FN: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: None,
    __destroy: None,
    __is_null: false,
    __type_info: FN_TYPE_INFO.p() as *const type_info,
});

pub static CREATE_POLICY_GENERATE_EXPORTED_MACROS_ASSEMBLER_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: None,
    __destroy: None,
    __is_null: false,
    __type_info: IMPLEMENTATION_VISITOR_GENERATE_EXPORTED_MACROS_ASSEMBLER_CLOSURE_2_TYPE_INFO.p() as *const type_info,
});

pub static CREATE_POLICY_GENERATE_MACRO_FUNCTION_DECLARATION_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_generate_macro_function_declaration_closure),
    __destroy: Some(__policy::__large_destroy_c_generate_macro_function_declaration_closure),
    __is_null: false,
    __type_info: GENERATE_MACRO_FUNCTION_DECLARATION_CLOSURE_TYPE_INFO.p() as *const type_info,
});

pub static CREATE_POLICY_GENERATE_ARRAY_LENGTH_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_generate_array_length_closure),
    __destroy: Some(__policy::__large_destroy_c_generate_array_length_closure),
    __is_null: false,
    __type_info: GENERATE_ARRAY_LENGTH_CLOSURE_TYPE_INFO.p() as *const type_info,
});

pub static CREATE_POLICY_VISIT_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_visit_closure),
    __destroy: Some(__policy::__large_destroy_c_visit_closure),
    __is_null: false,
    __type_info: VISIT_CLOSURE_TYPE_INFO.p() as *const type_info,
});

pub static CREATE_POLICY_GENERATE_EXPORTED_MACROS_ASSEMBLER_CLOSURE_2: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_generate_exported_macros_assembler_closure),
    __destroy: Some(__policy::__large_destroy_c_generate_exported_macros_assembler_closure),
    __is_null: false,
    __type_info: IMPLEMENTATION_VISITOR_GENERATE_EXPORTED_MACROS_ASSEMBLER_CLOSURE_TYPE_INFO.p() as *const type_info,
});

impl __policy {
    #[inline]
    pub unsafe fn __large_clone_generate_array_length_closure(__s: *const rt::c_void) -> *mut rt::c_void {
        let f = __s as *const GenerateArrayLengthClosure;
        ({
            let p = rt::operator_new(size_of::<GenerateArrayLengthClosure>()) as *mut GenerateArrayLengthClosure;
            GenerateArrayLengthClosure::construct_copy(p, f);
            p
        }) as *mut rt::c_void
    }

    pub unsafe extern "C" fn __large_clone_c_generate_array_length_closure(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone_generate_array_length_closure(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_generate_macro_function_declaration_closure(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone_4::<GenerateMacroFunctionDeclarationClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_visit_closure(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<VisitClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_generate_exported_macros_assembler_closure(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone_4::<ImplementationVisitorGenerateExportedMacrosAssemblerClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_generate_array_length_closure(p0: *mut rt::c_void) {
        Self::__large_destroy_2::<GenerateArrayLengthClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_generate_macro_function_declaration_closure(p0: *mut rt::c_void) {
        Self::__large_destroy_2::<GenerateMacroFunctionDeclarationClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_visit_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<VisitClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_generate_exported_macros_assembler_closure(p0: *mut rt::c_void) {
        Self::__large_destroy_2::<ImplementationVisitorGenerateExportedMacrosAssemblerClosure>(p0)
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut ostream, usize, usize)> {
    #[inline]
    pub unsafe fn __empty_func_ostream(p1: *const __policy_storage, p2: *mut ostream, p3: usize, p4: usize) {
        __throw_bad_function_call()
    }

    #[inline]
    pub unsafe fn __call_func_generate_macro_function_declaration_closure(
        __buf: *const __policy_storage,
        __args: *mut ostream,
        __args_2: usize,
        __args_3: usize,
    ) {
        let func = *(*__buf).__large() as *mut GenerateMacroFunctionDeclarationClosure;
        __invoke_r_ref_void::<GenerateMacroFunctionDeclarationClosure, *mut ostream, usize, usize>(
            func, __args, __args_2, __args_3,
        );
    }

    #[inline]
    pub unsafe fn __call_func_generate_exported_macros_assembler_closure_usize(
        __buf: *const __policy_storage,
        __args: *mut ostream,
        __args_2: usize,
        __args_3: usize,
    ) {
        let func = *(*__buf).__large() as *mut ImplementationVisitorGenerateExportedMacrosAssemblerClosure;
        __invoke_r_ref_void::<ImplementationVisitorGenerateExportedMacrosAssemblerClosure, *mut ostream, usize, usize>(
            func, __args, __args_2, __args_3,
        );
    }

    #[inline]
    pub unsafe fn new_123() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_ostream),
            __policy: __policy::__create_empty(),
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_macro_function_declaration_closure(
        this: *mut Self,
        __f: *mut GenerateMacroFunctionDeclarationClosure,
    ) {
        (*this).__policy = __policy::__create_empty();
        if __is_null::<*const GenerateMacroFunctionDeclarationClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_generate_macro_function_declaration_closure);
        (*this).__policy = __policy::__create::<GenerateMacroFunctionDeclarationClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut GenerateMacroFunctionDeclarationClosure,
                GenerateMacroFunctionDeclarationClosure::new_move(__f),
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<GenerateMacroFunctionDeclarationClosure>())
                    as *mut GenerateMacroFunctionDeclarationClosure,
                GenerateMacroFunctionDeclarationClosure::new_move(__f),
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_exported_macros_assembler_closure_2(
        this: *mut Self,
        __f: *mut ImplementationVisitorGenerateExportedMacrosAssemblerClosure,
    ) {
        (*this).__policy = __policy::__create_empty();
        if __is_null::<*const ImplementationVisitorGenerateExportedMacrosAssemblerClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_generate_exported_macros_assembler_closure_usize);
        (*this).__policy = __policy::__create::<ImplementationVisitorGenerateExportedMacrosAssemblerClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut ImplementationVisitorGenerateExportedMacrosAssemblerClosure,
                ImplementationVisitorGenerateExportedMacrosAssemblerClosure::new_move(__f),
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<ImplementationVisitorGenerateExportedMacrosAssemblerClosure>())
                    as *mut ImplementationVisitorGenerateExportedMacrosAssemblerClosure,
                ImplementationVisitorGenerateExportedMacrosAssemblerClosure::new_move(__f),
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn destroy_233(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign_move_fn_4(this: *mut Self, __f: *mut Self) -> *mut Self {
        Self::assign_94(this, std::ptr::null_mut::<rt::c_void>());
        (*this).__buf = (*__f).__buf;
        (*this).__func = (*__f).__func;
        (*this).__policy = (*__f).__policy;
        (*__f).__policy = __policy::__create_empty();
        (*__f).__func = None;
        this
    }

    #[inline]
    pub unsafe fn assign_94(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func<unsafe fn(*mut LocationReference, *const __policy_storage)> {
    #[inline]
    pub unsafe fn __call_func_generate_array_length_closure(
        ret: *mut LocationReference,
        __buf: *const __policy_storage,
    ) {
        let func = *(*__buf).__large() as *mut GenerateArrayLengthClosure;
        rt::ok!(__invoke_r_generate_array_length_closure(ret, func));
    }

    #[inline]
    pub unsafe fn construct_from_generate_array_length_closure(this: *mut Self, __f: *mut GenerateArrayLengthClosure) {
        (*this).__policy = __policy::__create_empty();
        if __is_null::<*const GenerateArrayLengthClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_generate_array_length_closure);
        (*this).__policy = __policy::__create::<GenerateArrayLengthClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            let p = &raw mut (*this).__buf.__small as *mut GenerateArrayLengthClosure;
            GenerateArrayLengthClosure::construct_move(p, __f);
        } else {
            *(*this).__buf.__large() = {
                let p = rt::operator_new(size_of::<GenerateArrayLengthClosure>()) as *mut GenerateArrayLengthClosure;

                GenerateArrayLengthClosure::construct_move(p, __f);
                p
            } as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn new_copy_136(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_103(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_215(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn call_fn(ret: *mut LocationReference, this: *const Self) {
        rt::ok!(rt::known((*this).__func)(ret, &raw const (*this).__buf));
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut ostream)> {
    #[inline]
    pub unsafe fn __call_func_visit_closure(__buf: *const __policy_storage, __args: *mut ostream) {
        let func = *(*__buf).__large() as *mut VisitClosure;
        rt::ok!(__invoke_r_visit_closure(func, __args));
    }

    #[inline]
    pub unsafe fn __call_func_write_field_offset_getter_closure(__buf: *const __policy_storage, __args: *mut ostream) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut WriteFieldOffsetGetterClosure;
        __invoke_r_void::<
            *mut WriteFieldOffsetGetterClosure,
            *mut ostream,
            WriteFieldOffsetGetterClosure,
            *mut ostream,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_generate_exported_macros_assembler_closure(
        __buf: *const __policy_storage,
        __args: *mut ostream,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut ImplementationVisitorGenerateExportedMacrosAssemblerClosure_2;
        __invoke_r_void::<
            *mut ImplementationVisitorGenerateExportedMacrosAssemblerClosure_2,
            *mut ostream,
            ImplementationVisitorGenerateExportedMacrosAssemblerClosure_2,
            *mut ostream,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn construct_from_visit_closure(this: *mut Self, __f: *mut VisitClosure) {
        (*this).__policy = __policy::__create_empty();
        if __is_null::<*const VisitClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_visit_closure);
        (*this).__policy = __policy::__create::<VisitClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut VisitClosure, *__f);
        } else {
            *(*this).__buf.__large() =
                rt::new_at(rt::operator_new(size_of::<VisitClosure>()) as *mut VisitClosure, *__f) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_write_field_offset_getter_closure(
        this: *mut Self,
        __f: *mut WriteFieldOffsetGetterClosure,
    ) {
        (*this).__policy = __policy::__create_empty();
        if __is_null::<*const WriteFieldOffsetGetterClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_write_field_offset_getter_closure);
        (*this).__policy = __policy::__create::<WriteFieldOffsetGetterClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut WriteFieldOffsetGetterClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<WriteFieldOffsetGetterClosure>()) as *mut WriteFieldOffsetGetterClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_generate_exported_macros_assembler_closure(
        this: *mut Self,
        __f: *mut ImplementationVisitorGenerateExportedMacrosAssemblerClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty();
        if __is_null::<*const ImplementationVisitorGenerateExportedMacrosAssemblerClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_generate_exported_macros_assembler_closure);
        (*this).__policy = __policy::__create::<ImplementationVisitorGenerateExportedMacrosAssemblerClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut ImplementationVisitorGenerateExportedMacrosAssemblerClosure_2,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<ImplementationVisitorGenerateExportedMacrosAssemblerClosure_2>())
                    as *mut ImplementationVisitorGenerateExportedMacrosAssemblerClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn destroy_232(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn call_ostream(this: *const Self, __args: *mut ostream) {
        rt::ok!(rt::known((*this).__func)(&raw const (*this).__buf, __args));
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut JsonValue)> {
    #[inline]
    pub unsafe fn __call_func_fn_json_value(__buf: *const __policy_storage, __args: *mut JsonValue) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut Option<unsafe fn(*mut JsonValue)>;
        __invoke_r_fn(*func, __args);
    }

    #[inline]
    pub unsafe fn construct_from_fn_12(this: *mut Self, __f: Option<unsafe fn(*mut JsonValue)>) {
        (*this).__policy = __policy::__create_empty();
        if __is_null_fn_3::<JsonValue>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_fn_json_value);
        (*this).__policy = __policy::__create::<Option<unsafe fn(*mut JsonValue)>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut Option<unsafe fn(*mut JsonValue)>, __f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<Option<unsafe fn(*mut JsonValue)>>())
                    as *mut Option<unsafe fn(*mut JsonValue)>,
                __f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn new_copy_170(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_296(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut Expression)> {
    #[inline]
    pub unsafe fn new_copy_169(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_295(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl rt::Destroy for __policy_func<unsafe fn(*mut LocationReference, *const __policy_storage)> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __policy_func<unsafe fn(*mut LocationReference, *const __policy_storage)>) {
        __policy_func::<unsafe fn(*mut LocationReference, *const __policy_storage)>::destroy_215(this)
    }
}

impl rt::Destroy for __policy_func<unsafe fn(*const __policy_storage, *mut ostream)> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __policy_func<unsafe fn(*const __policy_storage, *mut ostream)>) {
        __policy_func::<unsafe fn(*const __policy_storage, *mut ostream)>::destroy_232(this)
    }
}

impl rt::Destroy for __policy_func<unsafe fn(*const __policy_storage, *mut ostream, usize, usize)> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __policy_func<unsafe fn(*const __policy_storage, *mut ostream, usize, usize)>) {
        __policy_func::<unsafe fn(*const __policy_storage, *mut ostream, usize, usize)>::destroy_233(this)
    }
}

impl rt::Destroy for __policy_func<unsafe fn(*const __policy_storage, *mut Expression)> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __policy_func<unsafe fn(*const __policy_storage, *mut Expression)>) {
        __policy_func::<unsafe fn(*const __policy_storage, *mut Expression)>::destroy_295(this)
    }
}

impl rt::Destroy for __policy_func<unsafe fn(*const __policy_storage, *mut JsonValue)> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __policy_func<unsafe fn(*const __policy_storage, *mut JsonValue)>) {
        __policy_func::<unsafe fn(*const __policy_storage, *mut JsonValue)>::destroy_296(this)
    }
}

impl function_7<*mut ostream, usize> {
    /// construct/copy/destroy:
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __f: __policy_func::<unsafe fn(*const __policy_storage, *mut ostream, usize, usize)>::new_123() }
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, __f: *mut Self) -> *mut Self {
        __policy_func::<unsafe fn(*const __policy_storage, *mut ostream, usize, usize)>::assign_move_fn_4(
            &raw mut (*this).__f,
            &raw mut (*__f).__f,
        );
        this
    }
}

impl function<*mut LocationReference> {
    /// function invocation:
    #[inline]
    pub unsafe fn call_fn(ret: *mut LocationReference, this: *const Self) {
        rt::ok!(__policy_func::<unsafe fn(*mut LocationReference, *const __policy_storage)>::call_fn(
            ret,
            &raw const (*this).__f
        ));
    }
}

impl function<*const __policy_storage, *mut ostream> {
    #[inline]
    pub unsafe fn call_ostream(this: *const Self, __args: *mut ostream) {
        rt::ok!(__policy_func::<unsafe fn(*const __policy_storage, *mut ostream)>::call_ostream(
            &raw const (*this).__f,
            __args
        ));
    }
}

impl rt::Destroy for function<*mut LocationReference> {
    #[inline(always)]
    unsafe fn destroy(this: *mut function<*mut LocationReference>) { <function<*mut LocationReference>>::destroy(this) }
}

impl rt::Destroy for function<*const __policy_storage, *mut ostream> {
    #[inline(always)]
    unsafe fn destroy(this: *mut function<*const __policy_storage, *mut ostream>) {
        function::<*const __policy_storage, *mut ostream>::destroy(this)
    }
}

impl rt::Destroy for function<*const __policy_storage, *mut Expression> {
    #[inline(always)]
    unsafe fn destroy(this: *mut function<*const __policy_storage, *mut Expression>) {
        function::<*const __policy_storage, *mut Expression>::destroy(this)
    }
}

impl rt::Destroy for function<*const __policy_storage, *mut JsonValue> {
    #[inline(always)]
    unsafe fn destroy(this: *mut function<*const __policy_storage, *mut JsonValue>) {
        function::<*const __policy_storage, *mut JsonValue>::destroy(this)
    }
}

#[inline]
pub unsafe fn invoke(__f: *mut HashKeyUsizePair, __args: usize) -> usize { __invoke_usize(__f, __args) }

impl equal_to<TypeVector> {
    #[inline]
    pub unsafe fn call(self, __x: *const TypeVector, __y: *const TypeVector) -> bool { eq(__x, __y) }
}

impl less<string> {
    #[inline]
    pub unsafe fn call(self, __x: *const string, __y: *const string) -> bool {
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
        __t: Option<unsafe fn(*mut *const i8) -> bool>,
        __u: Option<unsafe fn(*mut *const i8) -> bool>,
    ) -> bool {
        rt::fn_address(__t) < rt::fn_address(__u)
    }

    #[inline]
    pub unsafe fn call_source_id(self, __t: SourceId, __u: SourceId) -> bool { __t.lt(__u) }
}
