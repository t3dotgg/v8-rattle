// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/wasm-result.cc, src/wasm/wasm-result.h

use crate::builtin::__va_list_tag;
use crate::experimental::fuzztests::modules_fuzztest::New;
use crate::experimental::redline::fast::scope;
use crate::lib::bit::bit_ceil;
use crate::lib::memory::shared_ptr;
use crate::lib::span::span;
use crate::lib::string::basic_string;
use crate::lib::utility::PairWasmModuleSignatureStorage;
use crate::src::base::logging::unreachable;
use crate::src::base::strings::vsn_print_f;
use crate::src::base::vector::Vector;
use crate::src::common::globals::{AllocationType, MAX_UINT32};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::DirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::objects::Object;
use crate::src::objects::string::String;
use crate::src::objects::tagged::TaggedObject;
use crate::src::wasm::wasm_module::WasmModule;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmError {
    pub offset: u32,
    pub message: basic_string<i8>,
}

impl WasmError {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        (*this).offset = (*p1).offset;
        <basic_string<i8>>::construct_copy(&raw mut (*this).message, &raw const (*p1).message);
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        (*this).offset = (*p1).offset;
        <basic_string<i8>>::construct_move(&raw mut (*this).message, &raw mut (*p1).message);
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self {
        (*this).offset = (*p1).offset;
        <basic_string<i8>>::assign_move(&raw mut (*this).message, &raw mut (*p1).message);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <basic_string<i8>>::destroy(&raw mut (*this).message); }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).offset = Self::NO_ERROR_OFFSET;
        <basic_string<i8>>::construct(&raw mut (*this).message);
    }

    #[inline]
    pub unsafe fn construct_with_offset(this: *mut Self, offset: u32, message: *mut basic_string<i8>) {
        (*this).offset = offset;
        <basic_string<i8>>::construct_move(&raw mut (*this).message, message);
    }

    #[inline]
    pub unsafe fn construct_with_offset_and_format(this: *mut Self, offset: u32, format: *const i8, va_: rt::Varargs) {
        (*this).offset = offset;
        <basic_string<i8>>::construct(&raw mut (*this).message);
        let mut args = rt::room!([__va_list_tag; 1]);
        rt::va_start(&raw mut args as *mut rt::VaList, va_);
        {
            rt::temp!(t, basic_string<i8>);
            Self::format_error(t.p(), format, &raw mut args as *mut __va_list_tag);
            <basic_string<i8>>::assign_move(&raw mut (*this).message, t.live());
        }
    }

    #[inline]
    pub unsafe fn has_error(this: *const Self) -> bool { (*this).offset != Self::NO_ERROR_OFFSET }

    #[inline]
    pub unsafe fn to_bool(this: *const Self) -> bool { Self::has_error(this) }

    #[inline]
    pub unsafe fn offset(this: *const Self) -> u32 { (*this).offset }

    #[inline]
    pub unsafe fn message(this: *const Self) -> *const basic_string<i8> { &raw const (*this).message }

    pub const NO_ERROR_OFFSET: u32 = MAX_UINT32;
}

impl rt::Destroy for WasmError {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmError) { WasmError::destroy(this) }
}

/// Either a result of type T, or a WasmError.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Result<T> {
    pub value: T,
    pub error: WasmError,
}

impl Result<*mut rt::c_void> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmError::destroy(&raw mut (*this).error); }

    /// Construct a Result from anything that can be used to construct a T value.
    #[inline]
    pub unsafe fn construct_from_mutrtcvoid(this: *mut Self, value: *mut *mut rt::c_void) {
        (*this).value = std::ptr::null_mut::<rt::c_void>();
        WasmError::construct(&raw mut (*this).error);
    }

    #[inline]
    pub unsafe fn construct_from_wasm_error_mutrtcvoid(this: *mut Self, error: *mut WasmError) {
        (*this).value = std::ptr::null_mut::<rt::c_void>();
        WasmError::construct_move(&raw mut (*this).error, error);
    }

    /// Implicitly convert a Result<T> to Result<U> if T implicitly converts to U.
    /// Only provide that for r-value references (i.e. temporary objects) though,
    /// to be used if passing or returning a result by value.
    #[inline]
    pub unsafe fn to_wasm_module_shared_ptr_result(ret: *mut Result<shared_ptr<WasmModule>>, this: *const Self) {
        {
            rt::temp!(t, WasmError);
            if Self::ok(this) {
                Result::<shared_ptr<WasmModule>>::construct_from_mutrtcvoid_const(ret, &raw const (*this).value);
            } else {
                WasmError::construct_copy(t.p(), &raw const (*this).error);
                Result::<shared_ptr<WasmModule>>::construct_from_wasm_error(ret, t.live());
            }
        }
    }
}

impl Result<shared_ptr<WasmModule>> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WasmError::destroy(&raw mut (*this).error);
        <shared_ptr<WasmModule>>::destroy(&raw mut (*this).value);
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self {
        <shared_ptr<WasmModule>>::assign_move(&raw mut (*this).value, &raw mut (*p1).value);
        WasmError::assign_move(&raw mut (*this).error, &raw mut (*p1).error);
        this
    }

    #[inline]
    pub unsafe fn construct_from_mutrtcvoid_const(this: *mut Self, value: *const *mut rt::c_void) {
        (*this).value = <shared_ptr<WasmModule>>::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        WasmError::construct(&raw mut (*this).error);
    }

    /// Accessor for the value. Returns const reference if {this} is l-value or
    /// const, and returns r-value reference if {this} is r-value. This allows to
    /// extract non-copyable values like {std::unique_ptr} by using
    /// {std::move(result).value()}.
    #[inline]
    pub unsafe fn value(this: *const Self) -> *const shared_ptr<WasmModule> { &raw const (*this).value }
}

impl<T: Copy> Result<T> {
    #[inline]
    pub unsafe fn construct<U: Copy>(this: *mut Self, value: U)
    where
        T: New<U, false, (), (), (), false>,
    {
        (*this).value = <T as New<U, false, (), (), (), false>>::new(value);
        WasmError::construct(&raw mut (*this).error);
    }

    #[inline]
    pub unsafe fn construct_from_wasm_error(this: *mut Self, error: *mut WasmError)
    where
        T: scope::New,
    {
        (*this).value = <T as scope::New>::new();
        WasmError::construct_move(&raw mut (*this).error, error);
    }

    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { !Self::failed(this) }

    #[inline]
    pub unsafe fn failed(this: *const Self) -> bool { WasmError::has_error(&raw const (*this).error) }

    #[inline]
    pub unsafe fn error(this: *const Self) -> *const WasmError { &raw const (*this).error }

    #[inline]
    pub unsafe fn error_mut(this: *mut Self) -> *mut WasmError { &raw mut (*this).error }

    #[inline]
    pub unsafe fn value_mut(this: *mut Self) -> *mut T { &raw mut (*this).value }
}

impl rt::Destroy for Result<*mut rt::c_void> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Result<*mut rt::c_void>) { Result::<*mut rt::c_void>::destroy(this) }
}

impl rt::Destroy for Result<shared_ptr<WasmModule>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Result<shared_ptr<WasmModule>>) { Result::<shared_ptr<WasmModule>>::destroy(this) }
}

pub trait Construct<T>: Sized {
    unsafe fn construct(this: *mut Self, value: T);
}

impl Construct<*mut *mut rt::c_void> for Result<*mut rt::c_void> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, value: *mut *mut rt::c_void) {
        Result::<*mut rt::c_void>::construct_from_mutrtcvoid(this, value)
    }
}

impl Construct<*mut PairWasmModuleSignatureStorage> for Result<PairWasmModuleSignatureStorage> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, value: *mut PairWasmModuleSignatureStorage) {
        Result::<PairWasmModuleSignatureStorage>::construct::<*mut PairWasmModuleSignatureStorage>(this, value)
    }
}

impl Construct<shared_ptr<WasmModule>> for Result<shared_ptr<WasmModule>> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, value: shared_ptr<WasmModule>) {
        Result::<shared_ptr<WasmModule>>::construct::<shared_ptr<WasmModule>>(this, value)
    }
}

pub trait Construct_2: Sized {
    unsafe fn construct(this: *mut Self, error: *mut WasmError);
}

impl Construct_2 for Result<*mut rt::c_void> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, error: *mut WasmError) {
        Result::<*mut rt::c_void>::construct_from_wasm_error_mutrtcvoid(this, error)
    }
}

impl Construct_2 for Result<PairWasmModuleSignatureStorage> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, error: *mut WasmError) {
        Result::<PairWasmModuleSignatureStorage>::construct_from_wasm_error(this, error)
    }
}

impl Construct_2 for Result<shared_ptr<WasmModule>> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, error: *mut WasmError) {
        Result::<shared_ptr<WasmModule>>::construct_from_wasm_error(this, error)
    }
}

/// A helper for generating error messages that bubble up to JS exceptions.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ErrorThrower {
    pub isolate: *mut Isolate,
    pub context: *const i8,
    pub error_type: ErrorType,
    pub error_msg: basic_string<i8>,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ErrorType {
    None,
    /// General errors.
    TypeError,
    RangeError,
    /// Wasm errors.
    CompileError,
    LinkError,
    RuntimeError,
}

impl ErrorType {
    /// Marker.
    pub const FirstWasmError: Self = Self::CompileError;
}

impl ErrorThrower {
    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, context: *const i8) {
        (*this).isolate = isolate;
        (*this).context = context;
        (*this).error_type = ErrorType::None;
        <basic_string<i8>>::construct(&raw mut (*this).error_msg);
    }

    #[inline]
    pub unsafe fn compile_failed(this: *mut Self, error: *const WasmError) {
        Self::compile_error(
            this,
            c"%s @+%u".as_ptr(),
            rt::va!(<basic_string<i8>>::c_str(WasmError::message(error)), WasmError::offset(error)),
        );
    }

    #[inline]
    pub unsafe fn error(this: *const Self) -> bool { !matches!((*this).error_type, ErrorType::None) }

    #[inline]
    pub unsafe fn wasm_error(this: *mut Self) -> bool { (*this).error_type as i32 >= ErrorType::FirstWasmError as i32 }

    #[inline]
    pub unsafe fn error_msg(this: *mut Self) -> *const i8 { <basic_string<i8>>::c_str(&raw const (*this).error_msg) }

    #[inline]
    pub unsafe fn context_name(this: *const Self) -> *const i8 { (*this).context }
}

impl rt::Destroy for ErrorThrower {
    #[inline(always)]
    unsafe fn destroy(this: *mut ErrorThrower) { ErrorThrower::destroy(this) }
}

pub unsafe fn v_print_f_to_string(
    str_: *mut basic_string<i8>,
    str_offset: usize,
    format: *const i8,
    args: *mut __va_list_tag,
) {
    let mut len = str_offset.wrapping_add(rt::strlen(format));
    // Allocate increasingly large buffers until the message fits.
    loop {
        'next: {
            <basic_string<i8>>::resize(str_, len);
            let mut args_copy = rt::room!([__va_list_tag; 1]);
            rt::va_copy(&raw mut args_copy as *mut rt::VaList, args as *mut rt::VaList);
            let written = vsn_print_f(
                <span<i8>>::from_r(Vector::<i8>::with_data(
                    <basic_string<i8>>::front(str_).add(str_offset),
                    len.wrapping_sub(str_offset) as i32 as usize,
                )),
                format,
                &raw mut args_copy as *mut __va_list_tag,
            );
            if written < 0 {
                // not enough space.
                break 'next;
            }
            <basic_string<i8>>::resize(str_, str_offset.wrapping_add(written as usize));
            return;
        }
        len = bit_ceil::<usize>(len.wrapping_add(1));
    }
}

pub unsafe fn print_f_to_string(str_: *mut basic_string<i8>, str_offset: usize, format: *const i8, va_: rt::Varargs) {
    let mut args = rt::room!([__va_list_tag; 1]);
    rt::va_start(&raw mut args as *mut rt::VaList, va_);
    v_print_f_to_string(str_, str_offset, format, &raw mut args as *mut __va_list_tag);
}

impl WasmError {
    pub unsafe fn format_error(ret: *mut basic_string<i8>, format: *const i8, args: *mut __va_list_tag) {
        <basic_string<i8>>::construct(ret);
        let _result = rt::guard(ret);
        v_print_f_to_string(ret, 0, format, args);
        core::mem::forget(_result);
    }
}

impl ErrorThrower {
    pub unsafe fn format(this: *mut Self, type_: ErrorType, format: *const i8, args: *mut __va_list_tag) {
        // Only report the first error.
        if Self::error(this) {
            return;
        }
        let mut context_len: usize = 0;
        if !(*this).context.is_null() {
            print_f_to_string(&raw mut (*this).error_msg, 0, c"%s: ".as_ptr(), rt::va!((*this).context));
            context_len = <basic_string<i8>>::size(&raw const (*this).error_msg);
        }
        v_print_f_to_string(&raw mut (*this).error_msg, context_len, format, args);
        (*this).error_type = type_;
    }

    pub unsafe fn type_error(this: *mut Self, format: *const i8, va_: rt::Varargs) {
        let mut arguments = rt::room!([__va_list_tag; 1]);
        rt::va_start(&raw mut arguments as *mut rt::VaList, va_);
        Self::format(this, ErrorType::TypeError, format, &raw mut arguments as *mut __va_list_tag);
    }

    pub unsafe fn range_error(this: *mut Self, format: *const i8, va_: rt::Varargs) {
        let mut arguments = rt::room!([__va_list_tag; 1]);
        rt::va_start(&raw mut arguments as *mut rt::VaList, va_);
        Self::format(this, ErrorType::RangeError, format, &raw mut arguments as *mut __va_list_tag);
    }

    pub unsafe fn compile_error(this: *mut Self, format: *const i8, va_: rt::Varargs) {
        let mut arguments = rt::room!([__va_list_tag; 1]);
        rt::va_start(&raw mut arguments as *mut rt::VaList, va_);
        Self::format(this, ErrorType::CompileError, format, &raw mut arguments as *mut __va_list_tag);
    }

    pub unsafe fn link_error(this: *mut Self, format: *const i8, va_: rt::Varargs) {
        let mut arguments = rt::room!([__va_list_tag; 1]);
        rt::va_start(&raw mut arguments as *mut rt::VaList, va_);
        Self::format(this, ErrorType::LinkError, format, &raw mut arguments as *mut __va_list_tag);
    }

    pub unsafe fn runtime_error(this: *mut Self, format: *const i8, va_: rt::Varargs) {
        let mut arguments = rt::room!([__va_list_tag; 1]);
        rt::va_start(&raw mut arguments as *mut rt::VaList, va_);
        Self::format(this, ErrorType::RuntimeError, format, &raw mut arguments as *mut __va_list_tag);
    }

    /// Create and return exception object.
    pub unsafe fn reify(this: *mut Self) -> DirectHandle<JSObject> {
        let constructor: DirectHandle<JSFunction> = match (*this).error_type {
            ErrorType::None => unreachable!(),
            ErrorType::TypeError => {
                DirectHandle::<JSFunction>::from_handle(Isolate::type_error_function((*this).isolate))
            }
            ErrorType::RangeError => {
                DirectHandle::<JSFunction>::from_handle(Isolate::range_error_function((*this).isolate))
            }
            ErrorType::CompileError => {
                DirectHandle::<JSFunction>::from_handle(Isolate::wasm_compile_error_function((*this).isolate))
            }
            ErrorType::LinkError => {
                DirectHandle::<JSFunction>::from_handle(Isolate::wasm_link_error_function((*this).isolate))
            }
            ErrorType::RuntimeError => {
                DirectHandle::<JSFunction>::from_handle(Isolate::wasm_runtime_error_function((*this).isolate))
            }
        };
        let message = DirectHandle::<String>::from_handle(
            Factory::new_string_from_utf8(
                Isolate::factory((*this).isolate),
                <basic_string<i8>>::to_string_view(&raw const (*this).error_msg),
                AllocationType::Young,
            )
            .to_handle_checked(),
        );
        Self::reset(this);
        DirectHandle::from_handle(Factory::new_error_js_function_string_2(
            Isolate::factory((*this).isolate),
            constructor,
            message,
            DirectHandle::<Object>::new(),
        ))
    }

    /// Reset any error which was set on this thrower.
    pub unsafe fn reset(this: *mut Self) {
        (*this).error_type = ErrorType::None;
        <basic_string<i8>>::clear(&raw mut (*this).error_msg);
    }

    pub unsafe fn destroy(this: *mut Self) {
        'body: {
            if !Self::error(this) || Isolate::has_exception((*this).isolate) {
                break 'body;
            }
            Isolate::throw(
                (*this).isolate,
                TaggedObject::from_tagged_impl(Self::reify(this).deref().base.base),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
        }
        <basic_string<i8>>::destroy(&raw mut (*this).error_msg);
    }
}
