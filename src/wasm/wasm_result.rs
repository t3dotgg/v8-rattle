// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/wasm-result.cc, src/wasm/wasm-result.h

use crate::builtin::__va_list_tag;
use crate::include::v8_maybe::{New, NewWithZone};
use crate::lib::bit::bit_ceil;
use crate::lib::memory::shared_ptr;
use crate::lib::span::span;
use crate::lib::string::string;
use crate::lib::utility::pair;
use crate::src::base::logging::unreachable;
use crate::src::base::strings::vsnprintf;
use crate::src::base::vector::Vector;
use crate::src::codegen::signature::FunctionSig;
use crate::src::common::globals::{AllocationType, MAX_UINT32};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::DirectHandle;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::string::String;
use crate::src::objects::tagged::TaggedObject;
use crate::src::wasm::decoder;
use crate::src::wasm::decoder::NewWithValue;
use crate::src::wasm::wasm_module::{WasmModule, WasmModuleSignatureStorage};
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::common::globals::MAX_INT};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmError {
    pub offset: u32,
    pub message: string,
}

impl WasmError {
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self { offset: other.offset, message: string::new_copy(other.message.p()) }
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self { offset: other.offset, message: string::new_move(other.message.p()) }
    }

    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.m().offset = other.offset;
        self.message.assign_move(other.message.p());
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.message.destroy(); }

    #[inline]
    pub unsafe fn new() -> Self { Self { offset: Self::NO_ERROR_OFFSET, message: string::new() } }

    #[inline]
    // DCHECK_NE(NO_ERROR_OFFSET, offset);
    // DCHECK(!message.empty());
    pub unsafe fn with_offset(offset: u32, message: Ptr<string>) -> Self {
        Self { offset, message: string::new_move(message) }
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn with_offset_and_format(offset: u32, format: Ptr<i8>, va_: rt::Varargs) -> Self {
        let this = Self { offset, message: string::new() };
        rt::dcheck!(Self::NO_ERROR_OFFSET != offset);
        let mut args = rt::room!([__va_list_tag; 1]);
        rt::va_start(args.p().cast::<rt::VaList>(), va_);
        {
            rt::object!(string, t = Self::format_error(format, args.p().cast()));
            this.message.assign_move(t);
        }
        // DCHECK(!message.empty());
        this
    }

    #[inline]
    // DCHECK_EQ(offset == NO_ERROR_OFFSET, message.empty());
    pub unsafe fn has_error(&self) -> bool { self.offset != Self::NO_ERROR_OFFSET }

    #[inline]
    pub unsafe fn to_bool(&self) -> bool { self.has_error() }

    #[inline]
    pub unsafe fn offset(&self) -> u32 { self.offset }

    #[inline]
    pub unsafe fn message(&self) -> Ptr<string> { self.message.p() }

    pub const NO_ERROR_OFFSET: u32 = MAX_UINT32;
}

impl rt::Destroy for WasmError {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmError) { WasmError::destroy(&*this) }
}

/// Either a result of type T, or a WasmError.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Result<T> {
    pub value: T,
    pub error: WasmError,
}

pub type VoidResult = Result<Ptr<rt::c_void>>;

impl VoidResult {
    #[inline]
    pub unsafe fn destroy(&self) { self.error.destroy(); }

    /// Construct a Result from anything that can be used to construct a T value.
    #[inline]
    pub unsafe fn new_2(value: Ptr<Ptr<rt::c_void>>) -> Self { Self { value: Ptr::null(), error: WasmError::new() } }

    #[inline]
    pub unsafe fn from_wasm_error_ptrrtcvoid(error: Ptr<WasmError>) -> Self {
        Self { value: Ptr::null(), error: WasmError::new_move(error) }
    }

    /// Implicitly convert a Result<T> to Result<U> if T implicitly converts to U.
    /// Only provide that for r-value references (i.e. temporary objects) though,
    /// to be used if passing or returning a result by value.
    #[inline]
    pub unsafe fn to_result(&self, ret: Ptr<Result<shared_ptr<WasmModule>>>) {
        *ret.m() = {
            if self.ok() {
                Result::<shared_ptr<WasmModule>>::from_const(self.value.p())
            } else {
                Result::<shared_ptr<WasmModule>>::from_wasm_error(Ptr::to(
                    &mut rt::scoped(WasmError::new_copy(self.error.p())).0,
                ))
            }
        };
    }
}

impl Result<shared_ptr<WasmModule>> {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.error.destroy();
        self.value.destroy();
    }

    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.value.assign_move(other.value.p());
        self.error.assign_move(other.error.p());
        self.p()
    }

    #[inline]
    pub unsafe fn from_const(value: Ptr<Ptr<rt::c_void>>) -> Self {
        Self { value: shared_ptr::from_ptrrtcvoid(Ptr::null()), error: WasmError::new() }
    }

    /// Accessor for the value. Returns const reference if {this} is l-value or
    /// const, and returns r-value reference if {this} is r-value. This allows to
    /// extract non-copyable values like {std::unique_ptr} by using
    /// {std::move(result).value()}.
    #[inline]
    // DCHECK(ok());
    pub unsafe fn value(&self) -> Ptr<shared_ptr<WasmModule>> { self.value.p() }
}

impl<T: Copy> Result<T> {
    #[inline]
    pub unsafe fn new<U: Copy>(value: U) -> Self
    where
        T: NewWithZone<U, false, (), (), (), false>,
    {
        Self { value: <T as NewWithZone<U, false, (), (), (), false>>::new(value), error: WasmError::new() }
    }

    #[inline]
    pub unsafe fn from_wasm_error(error: Ptr<WasmError>) -> Self
    where
        T: New,
    {
        Self { value: <T as New>::new(), error: WasmError::new_move(error) }
    }

    #[inline]
    pub unsafe fn ok(&self) -> bool { !self.failed() }

    #[inline]
    pub unsafe fn failed(&self) -> bool { self.error.has_error() }

    #[inline]
    pub unsafe fn error(&self) -> Ptr<WasmError> { self.error.p() }

    #[inline]
    pub unsafe fn error_move(&self) -> Ptr<WasmError> { self.error.p() }

    #[inline]
    // DCHECK(ok());
    pub unsafe fn value_move(&self) -> Ptr<T> { self.value.p() }
}

impl rt::Destroy for VoidResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut VoidResult) { VoidResult::destroy(&*this) }
}

impl rt::Destroy for Result<shared_ptr<WasmModule>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Result<shared_ptr<WasmModule>>) { Result::<shared_ptr<WasmModule>>::destroy(&*this) }
}

rt::forward!(VoidResult as NewWithValue<Ptr<Ptr<rt::c_void>>>: new(value: Ptr<Ptr<rt::c_void>>) -> Self = Self::new_2);
rt::forward!(Result<pair<WasmModuleSignatureStorage, Ptr<FunctionSig>>> as NewWithValue<Ptr<pair<WasmModuleSignatureStorage, Ptr<FunctionSig>>>>: new(value: Ptr<pair<WasmModuleSignatureStorage, Ptr<FunctionSig>>>) -> Self = Self::new::<Ptr<pair<WasmModuleSignatureStorage, Ptr<FunctionSig>>>>);
rt::forward!(Result<shared_ptr<WasmModule>> as NewWithValue<shared_ptr<WasmModule>>: new(value: shared_ptr<WasmModule>) -> Self = Self::new::<shared_ptr<WasmModule>>);
rt::forward!(VoidResult as decoder::New: new(error: Ptr<WasmError>) -> Self = Self::from_wasm_error_ptrrtcvoid);
rt::forward!(Result<pair<WasmModuleSignatureStorage, Ptr<FunctionSig>>> as decoder::New: new(error: Ptr<WasmError>) -> Self = Self::from_wasm_error);
rt::forward!(Result<shared_ptr<WasmModule>> as decoder::New: new(error: Ptr<WasmError>) -> Self = Self::from_wasm_error);

/// A helper for generating error messages that bubble up to JS exceptions.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ErrorThrower {
    pub isolate: Ptr<Isolate>,
    pub context: Ptr<i8>,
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
    pub unsafe fn new(isolate: Ptr<Isolate>, context: Ptr<i8>) -> Self {
        Self { isolate, context, error_type: ErrorType::None, error_msg: string::new() }
    }

    #[inline]
    pub unsafe fn compile_failed(&self, error: Ptr<WasmError>) {
        rt::dcheck!(error.has_error());
        self.compile_error(c"%s @+%u".p(), rt::va!(error.message().c_str(), (*error).offset()));
    }

    #[inline]
    pub unsafe fn error(&self) -> bool { !matches!(self.error_type, ErrorType::None) }

    #[inline]
    pub unsafe fn wasm_error(&self) -> bool { self.error_type as i32 >= ErrorType::FIRST_WASM_ERROR as i32 }

    #[inline]
    pub unsafe fn error_msg(&self) -> Ptr<i8> { self.error_msg.c_str() }

    #[inline]
    pub unsafe fn context_name(&self) -> Ptr<i8> { self.context }
}

impl rt::Destroy for ErrorThrower {
    #[inline(always)]
    unsafe fn destroy(this: *mut ErrorThrower) { ErrorThrower::destroy(&*this) }
}

pub unsafe fn vprintf_to_string(str_: Ptr<string>, str_offset: usize, format: Ptr<i8>, args: Ptr<__va_list_tag>) {
    // DCHECK_LE(str_offset, str->size());
    let mut len = str_offset.wrapping_add(rt::strlen(format));
    // Allocate increasingly large buffers until the message fits.
    loop {
        'next: {
            rt::dcheck!(MAX_INT as usize >= len);
            str_.resize(len);
            let mut args_copy = rt::room!([__va_list_tag; 1]);
            rt::va_copy(args_copy.p().cast::<rt::VaList>(), args.cast::<rt::VaList>());
            let written = vsnprintf(
                span::from_value(Vector::with_data(
                    str_.front_mut().add(str_offset),
                    len.wrapping_sub(str_offset) as i32 as usize,
                )),
                format,
                args_copy.p().cast(),
            );
            if written < 0 {
                // not enough space.
                break 'next;
            }
            str_.resize(str_offset.wrapping_add(written as usize));
            return;
        }
        len = bit_ceil(len.wrapping_add(1));
    }
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn printf_to_string(str_: Ptr<string>, str_offset: usize, format: Ptr<i8>, va_: rt::Varargs) {
    let mut args = rt::room!([__va_list_tag; 1]);
    rt::va_start(args.p().cast::<rt::VaList>(), va_);
    vprintf_to_string(str_, str_offset, format, args.p().cast());
}

impl WasmError {
    pub unsafe fn format_error(ret: Ptr<string>, format: Ptr<i8>, args: Ptr<__va_list_tag>) {
        *ret.m() = string::new();
        let _result = rt::guard(ret);
        vprintf_to_string(ret, 0, format, args);
        core::mem::forget(_result);
    }
}

impl ErrorThrower {
    pub unsafe fn format(&self, type_: ErrorType, format: Ptr<i8>, args: Ptr<__va_list_tag>) {
        rt::dcheck!(!matches!(type_, ErrorType::None));
        // Only report the first error.
        if self.error() {
            return;
        }
        let mut context_len: usize = 0;
        if !self.context.is_null() {
            printf_to_string(self.error_msg.p(), 0, c"%s: ".p(), rt::va!(self.context));
            context_len = self.error_msg.size();
        }
        vprintf_to_string(self.error_msg.p(), context_len, format, args);
        self.m().error_type = type_;
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn type_error(&self, format: Ptr<i8>, va_: rt::Varargs) {
        let mut arguments = rt::room!([__va_list_tag; 1]);
        rt::va_start(arguments.p().cast::<rt::VaList>(), va_);
        self.format(ErrorType::TypeError, format, arguments.p().cast());
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn range_error(&self, format: Ptr<i8>, va_: rt::Varargs) {
        let mut arguments = rt::room!([__va_list_tag; 1]);
        rt::va_start(arguments.p().cast::<rt::VaList>(), va_);
        self.format(ErrorType::RangeError, format, arguments.p().cast());
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn compile_error(&self, format: Ptr<i8>, va_: rt::Varargs) {
        let mut arguments = rt::room!([__va_list_tag; 1]);
        rt::va_start(arguments.p().cast::<rt::VaList>(), va_);
        self.format(ErrorType::CompileError, format, arguments.p().cast());
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn link_error(&self, format: Ptr<i8>, va_: rt::Varargs) {
        let mut arguments = rt::room!([__va_list_tag; 1]);
        rt::va_start(arguments.p().cast::<rt::VaList>(), va_);
        self.format(ErrorType::LinkError, format, arguments.p().cast());
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn runtime_error(&self, format: Ptr<i8>, va_: rt::Varargs) {
        let mut arguments = rt::room!([__va_list_tag; 1]);
        rt::va_start(arguments.p().cast::<rt::VaList>(), va_);
        self.format(ErrorType::RuntimeError, format, arguments.p().cast());
    }

    /// Create and return exception object.
    pub unsafe fn reify(&self) -> DirectHandle<JSObject> {
        let constructor: DirectHandle<JSFunction> = match self.error_type {
            ErrorType::None => unreachable!(),
            ErrorType::TypeError => <DirectHandle<JSFunction>>::from_handle(self.isolate.type_error_function()),
            ErrorType::RangeError => <DirectHandle<JSFunction>>::from_handle(self.isolate.range_error_function()),
            ErrorType::CompileError => {
                <DirectHandle<JSFunction>>::from_handle(self.isolate.wasm_compile_error_function())
            }
            ErrorType::LinkError => <DirectHandle<JSFunction>>::from_handle(self.isolate.wasm_link_error_function()),
            ErrorType::RuntimeError => {
                <DirectHandle<JSFunction>>::from_handle(self.isolate.wasm_runtime_error_function())
            }
        };
        let message = <DirectHandle<String>>::from_handle(
            self.isolate
                .factory()
                .new_string_from_utf8(self.error_msg.to_basic_string_view(), AllocationType::Young)
                .to_handle_checked(),
        );
        self.reset();
        DirectHandle::from_handle(self.isolate.factory().new_error_js_function_string(
            constructor,
            message,
            DirectHandle::new(),
        ))
    }

    /// Reset any error which was set on this thrower.
    pub unsafe fn reset(&self) {
        self.m().error_type = ErrorType::None;
        self.error_msg.clear();
    }

    pub unsafe fn destroy(&self) {
        'body: {
            if !self.error() || self.isolate.has_exception() {
                break 'body;
            }
            self.isolate.throw(TaggedObject::from_tagged_impl(self.reify().deref().base.base), Ptr::null(), false);
        }
        self.error_msg.destroy();
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/wasm/wasm_result.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
