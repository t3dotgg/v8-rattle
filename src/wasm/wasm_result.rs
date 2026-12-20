// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/wasm-result.cc, src/wasm/wasm-result.h

use crate::builtin::__va_list_tag;
use crate::include::v8_maybe::New;
use crate::lib::bit::bit_ceil;
use crate::lib::memory::shared_ptr;
use crate::lib::span::span;
use crate::lib::string::string;
use crate::lib::utility::pair;
use crate::src::base::logging::unreachable;
use crate::src::base::strings::vsn_print_f;
use crate::src::base::vector::Vector;
use crate::src::codegen::signature::FunctionSig;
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
use crate::src::wasm::decoder;
use crate::src::wasm::decoder::NewWithValue;
use crate::src::wasm::wasm_module::{WasmModule, WasmModuleSignatureStorage};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmError {
    pub offset: u32,
    pub message: string,
}

impl WasmError {
    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        Self { offset: (*other).offset, message: string::new_copy(&raw const (*other).message) }
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self { offset: (*other).offset, message: string::new_move(&raw mut (*other).message) }
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        (*this).offset = (*other).offset;
        string::assign_move(&raw mut (*this).message, &raw mut (*other).message);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { string::destroy(&raw mut (*this).message); }

    #[inline]
    pub unsafe fn new() -> Self { Self { offset: Self::NO_ERROR_OFFSET, message: string::new() } }

    #[inline]
    pub unsafe fn with_offset(offset: u32, message: *mut string) -> Self {
        Self { offset, message: string::new_move(message) }
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn with_offset_and_format(offset: u32, format: *const i8, va_: rt::Varargs) -> Self {
        let mut this = Self { offset, message: string::new() };
        let mut args = rt::room!([__va_list_tag; 1]);
        rt::va_start(&raw mut args as *mut rt::VaList, va_);
        {
            rt::temp!(t, string);
            Self::format_error(t.p(), format, &raw mut args as *mut __va_list_tag);
            string::assign_move(&raw mut this.message, t.live());
        }
        this
    }

    #[inline]
    pub unsafe fn has_error(this: *const Self) -> bool { (*this).offset != Self::NO_ERROR_OFFSET }

    #[inline]
    pub unsafe fn to_bool(this: *const Self) -> bool { Self::has_error(this) }

    #[inline]
    pub unsafe fn offset(this: *const Self) -> u32 { (*this).offset }

    #[inline]
    pub unsafe fn message(this: *const Self) -> *const string { &raw const (*this).message }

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

pub type VoidResult = Result<*mut rt::c_void>;

impl VoidResult {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmError::destroy(&raw mut (*this).error); }

    /// Construct a Result from anything that can be used to construct a T value.
    #[inline]
    pub unsafe fn from_mutrtcvoid(value: *mut *mut rt::c_void) -> Self {
        Self { value: std::ptr::null_mut::<rt::c_void>(), error: WasmError::new() }
    }

    #[inline]
    pub unsafe fn from_wasm_error_mutrtcvoid(error: *mut WasmError) -> Self {
        Self { value: std::ptr::null_mut::<rt::c_void>(), error: WasmError::new_move(error) }
    }

    /// Implicitly convert a Result<T> to Result<U> if T implicitly converts to U.
    /// Only provide that for r-value references (i.e. temporary objects) though,
    /// to be used if passing or returning a result by value.
    #[inline]
    pub unsafe fn to_wasm_module_shared_ptr_result(ret: *mut Result<shared_ptr<WasmModule>>, this: *const Self) {
        *ret = {
            if Self::ok(this) {
                Result::<shared_ptr<WasmModule>>::from_mutrtcvoid_const(&raw const (*this).value)
            } else {
                Result::<shared_ptr<WasmModule>>::from_wasm_error(
                    &mut rt::scoped(WasmError::new_copy(&raw const (*this).error)).0,
                )
            }
        };
    }
}

impl Result<shared_ptr<WasmModule>> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WasmError::destroy(&raw mut (*this).error);
        <shared_ptr<WasmModule>>::destroy(&raw mut (*this).value);
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        <shared_ptr<WasmModule>>::assign_move(&raw mut (*this).value, &raw mut (*other).value);
        WasmError::assign_move(&raw mut (*this).error, &raw mut (*other).error);
        this
    }

    #[inline]
    pub unsafe fn from_mutrtcvoid_const(value: *const *mut rt::c_void) -> Self {
        Self {
            value: <shared_ptr<WasmModule>>::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
            error: WasmError::new(),
        }
    }

    #[inline]
    pub unsafe fn from_wasm_module(value: shared_ptr<WasmModule>) -> Self {
        Self { value: <shared_ptr<WasmModule>>::new_copy(value), error: WasmError::new() }
    }

    /// Accessor for the value. Returns const reference if {this} is l-value or
    /// const, and returns r-value reference if {this} is r-value. This allows to
    /// extract non-copyable values like {std::unique_ptr} by using
    /// {std::move(result).value()}.
    #[inline]
    pub unsafe fn value(this: *const Self) -> *const shared_ptr<WasmModule> { &raw const (*this).value }
}

impl Result<pair<WasmModuleSignatureStorage, *const FunctionSig>> {
    #[inline]
    pub unsafe fn from_wasm_module_signature_storage(
        value: *mut pair<WasmModuleSignatureStorage, *const FunctionSig>,
    ) -> Self {
        Self { value: pair::<WasmModuleSignatureStorage, *const FunctionSig>::new_move(value), error: WasmError::new() }
    }
}

impl<T: Copy> Result<T> {
    #[inline]
    pub unsafe fn from_wasm_error(error: *mut WasmError) -> Self
    where
        T: New,
    {
        Self { value: <T as New>::new(), error: WasmError::new_move(error) }
    }

    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { !Self::failed(this) }

    #[inline]
    pub unsafe fn failed(this: *const Self) -> bool { WasmError::has_error(&raw const (*this).error) }

    #[inline]
    pub unsafe fn error(this: *const Self) -> *const WasmError { &raw const (*this).error }

    #[inline]
    pub unsafe fn error_move(this: *mut Self) -> *mut WasmError { &raw mut (*this).error }

    #[inline]
    pub unsafe fn value_move(this: *mut Self) -> *mut T { &raw mut (*this).value }
}

impl rt::Destroy for VoidResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut VoidResult) { VoidResult::destroy(this) }
}

impl rt::Destroy for Result<shared_ptr<WasmModule>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Result<shared_ptr<WasmModule>>) { Result::<shared_ptr<WasmModule>>::destroy(this) }
}

rt::forward!(VoidResult as NewWithValue<*mut rt::c_void>: new(value: *mut *mut rt::c_void) -> Self = Self::from_mutrtcvoid);
rt::forward!(Result<pair<WasmModuleSignatureStorage, *const FunctionSig>> as NewWithValue<pair<WasmModuleSignatureStorage, *const FunctionSig>>: new(value: *mut pair<WasmModuleSignatureStorage, *const FunctionSig>) -> Self = Result::<pair<WasmModuleSignatureStorage, *const FunctionSig>>::from_wasm_module_signature_storage);
rt::forward!(VoidResult as decoder::New: new(error: *mut WasmError) -> Self = Self::from_wasm_error_mutrtcvoid);
rt::forward!(Result<pair<WasmModuleSignatureStorage, *const FunctionSig>> as decoder::New: new(error: *mut WasmError) -> Self = Self::from_wasm_error);
rt::forward!(Result<shared_ptr<WasmModule>> as decoder::New: new(error: *mut WasmError) -> Self = Self::from_wasm_error);

/// A helper for generating error messages that bubble up to JS exceptions.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ErrorThrower {
    pub isolate: *mut Isolate,
    pub context: *const i8,
    pub error_type: ErrorType,
    pub error_msg: string,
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
    pub const FIRST_WASM_ERROR: Self = Self::CompileError;
}

impl ErrorThrower {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, context: *const i8) -> Self {
        Self { isolate, context, error_type: ErrorType::None, error_msg: string::new() }
    }

    #[inline]
    pub unsafe fn compile_failed(this: *mut Self, error: *const WasmError) {
        Self::compile_error(
            this,
            c"%s @+%u".as_ptr(),
            rt::va!(string::c_str(WasmError::message(error)), WasmError::offset(error)),
        );
    }

    #[inline]
    pub unsafe fn error(this: *const Self) -> bool { !matches!((*this).error_type, ErrorType::None) }

    #[inline]
    pub unsafe fn wasm_error(this: *mut Self) -> bool {
        (*this).error_type as i32 >= ErrorType::FIRST_WASM_ERROR as i32
    }

    #[inline]
    pub unsafe fn error_msg(this: *mut Self) -> *const i8 { string::c_str(&raw const (*this).error_msg) }

    #[inline]
    pub unsafe fn context_name(this: *const Self) -> *const i8 { (*this).context }
}

impl rt::Destroy for ErrorThrower {
    #[inline(always)]
    unsafe fn destroy(this: *mut ErrorThrower) { ErrorThrower::destroy(this) }
}

pub unsafe fn v_print_f_to_string(str_: *mut string, str_offset: usize, format: *const i8, args: *mut __va_list_tag) {
    let mut len = str_offset.wrapping_add(rt::strlen(format));
    // Allocate increasingly large buffers until the message fits.
    loop {
        'next: {
            string::resize(str_, len);
            let mut args_copy = rt::room!([__va_list_tag; 1]);
            rt::va_copy(&raw mut args_copy as *mut rt::VaList, args as *mut rt::VaList);
            let written = vsn_print_f(
                <span<i8>>::from_r(Vector::<i8>::with_data(
                    string::front_mut(str_).add(str_offset),
                    len.wrapping_sub(str_offset) as i32 as usize,
                )),
                format,
                &raw mut args_copy as *mut __va_list_tag,
            );
            if written < 0 {
                // not enough space.
                break 'next;
            }
            string::resize(str_, str_offset.wrapping_add(written as usize));
            return;
        }
        len = bit_ceil::<usize>(len.wrapping_add(1));
    }
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn print_f_to_string(str_: *mut string, str_offset: usize, format: *const i8, va_: rt::Varargs) {
    let mut args = rt::room!([__va_list_tag; 1]);
    rt::va_start(&raw mut args as *mut rt::VaList, va_);
    v_print_f_to_string(str_, str_offset, format, &raw mut args as *mut __va_list_tag);
}

impl WasmError {
    pub unsafe fn format_error(ret: *mut string, format: *const i8, args: *mut __va_list_tag) {
        *ret = string::new();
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
            context_len = string::size(&raw const (*this).error_msg);
        }
        v_print_f_to_string(&raw mut (*this).error_msg, context_len, format, args);
        (*this).error_type = type_;
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn type_error(this: *mut Self, format: *const i8, va_: rt::Varargs) {
        let mut arguments = rt::room!([__va_list_tag; 1]);
        rt::va_start(&raw mut arguments as *mut rt::VaList, va_);
        Self::format(this, ErrorType::TypeError, format, &raw mut arguments as *mut __va_list_tag);
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn range_error(this: *mut Self, format: *const i8, va_: rt::Varargs) {
        let mut arguments = rt::room!([__va_list_tag; 1]);
        rt::va_start(&raw mut arguments as *mut rt::VaList, va_);
        Self::format(this, ErrorType::RangeError, format, &raw mut arguments as *mut __va_list_tag);
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn compile_error(this: *mut Self, format: *const i8, va_: rt::Varargs) {
        let mut arguments = rt::room!([__va_list_tag; 1]);
        rt::va_start(&raw mut arguments as *mut rt::VaList, va_);
        Self::format(this, ErrorType::CompileError, format, &raw mut arguments as *mut __va_list_tag);
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn link_error(this: *mut Self, format: *const i8, va_: rt::Varargs) {
        let mut arguments = rt::room!([__va_list_tag; 1]);
        rt::va_start(&raw mut arguments as *mut rt::VaList, va_);
        Self::format(this, ErrorType::LinkError, format, &raw mut arguments as *mut __va_list_tag);
    }

    #[cfg(not(feature = "libv8.so"))]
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
                string::to_string_view(&raw const (*this).error_msg),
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
        string::clear(&raw mut (*this).error_msg);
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
        string::destroy(&raw mut (*this).error_msg);
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/wasm/wasm_result.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
