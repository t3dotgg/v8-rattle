// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/wasm-result.cc, src/wasm/wasm-result.h

use crate::builtin::__va_list_tag;
use crate::lib::__bit::bit_ceil::bit_ceil_usize;
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__utility::pair::pair_968c;
use crate::lib::span::__Cr_span_af3c9;
use crate::lib::string::basic_string;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::strings::VSNPrintF;
use crate::src::base::vector::base_Vector_02473;
use crate::src::common::globals::{allocation_type, kMaxUInt32};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::DirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::objects::Object;
use crate::src::objects::string::String_;
use crate::src::objects::tagged::Tagged_Object;
use crate::src::wasm::wasm_module::WasmModule;

pub unsafe fn VPrintFToString(
    str_: *mut basic_string<i8>,
    str_offset: usize,
    format: *const i8,
    args: *mut __va_list_tag,
) {
    let mut len = str_offset.wrapping_add(rt::strlen(format));
    // Allocate increasingly large buffers until the message fits.
    loop {
        'next: {
            <basic_string<i8>>::__Cr_resize_usize_e5ae4(str_, len);
            let mut args_copy = rt::room!([__va_list_tag; 1]);
            rt::va_copy(&raw mut args_copy as *mut rt::VaList, args as *mut rt::VaList);
            let written = VSNPrintF(
                <__Cr_span_af3c9<i8>>::__Cr_new_T_465_20c53(base_Vector_02473::<i8>::new_T_usize(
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
            <basic_string<i8>>::__Cr_resize_usize_e5ae4(str_, str_offset.wrapping_add(written as usize));
            return;
        }
        len = bit_ceil_usize(len.wrapping_add(1));
    }
}

pub unsafe fn PrintFToString(str_: *mut basic_string<i8>, str_offset: usize, format: *const i8, va_: rt::Varargs) {
    let mut args = rt::room!([__va_list_tag; 1]);
    rt::va_start(&raw mut args as *mut rt::VaList, va_);
    VPrintFToString(str_, str_offset, format, &raw mut args as *mut __va_list_tag);
}

impl WasmError {
    pub unsafe fn FormatError(ret: *mut basic_string<i8>, format: *const i8, args: *mut __va_list_tag) {
        <basic_string<i8>>::ctor(ret);
        let _result = rt::guard(ret);
        VPrintFToString(ret, 0, format, args);
        core::mem::forget(_result);
    }
}

impl ErrorThrower {
    pub unsafe fn Format(this: *mut Self, type_: ErrorThrower_ErrorType, format: *const i8, args: *mut __va_list_tag) {
        // Only report the first error.
        if Self::error(this) {
            return;
        }
        let mut context_len: usize = 0;
        if !(*this).context_.is_null() {
            PrintFToString(&raw mut (*this).error_msg_, 0, c"%s: ".as_ptr(), rt::va!((*this).context_));
            context_len = <basic_string<i8>>::__Cr_size_const_a6eef(&raw const (*this).error_msg_);
        }
        VPrintFToString(&raw mut (*this).error_msg_, context_len, format, args);
        (*this).error_type_ = type_;
    }

    pub unsafe fn TypeError(this: *mut Self, format: *const i8, va_: rt::Varargs) {
        let mut arguments = rt::room!([__va_list_tag; 1]);
        rt::va_start(&raw mut arguments as *mut rt::VaList, va_);
        Self::Format(this, Self::kTypeError, format, &raw mut arguments as *mut __va_list_tag);
    }

    pub unsafe fn RangeError(this: *mut Self, format: *const i8, va_: rt::Varargs) {
        let mut arguments = rt::room!([__va_list_tag; 1]);
        rt::va_start(&raw mut arguments as *mut rt::VaList, va_);
        Self::Format(this, Self::kRangeError, format, &raw mut arguments as *mut __va_list_tag);
    }

    pub unsafe fn CompileError(this: *mut Self, format: *const i8, va_: rt::Varargs) {
        let mut arguments = rt::room!([__va_list_tag; 1]);
        rt::va_start(&raw mut arguments as *mut rt::VaList, va_);
        Self::Format(this, Self::kCompileError, format, &raw mut arguments as *mut __va_list_tag);
    }

    pub unsafe fn LinkError(this: *mut Self, format: *const i8, va_: rt::Varargs) {
        let mut arguments = rt::room!([__va_list_tag; 1]);
        rt::va_start(&raw mut arguments as *mut rt::VaList, va_);
        Self::Format(this, Self::kLinkError, format, &raw mut arguments as *mut __va_list_tag);
    }

    pub unsafe fn RuntimeError(this: *mut Self, format: *const i8, va_: rt::Varargs) {
        let mut arguments = rt::room!([__va_list_tag; 1]);
        rt::va_start(&raw mut arguments as *mut rt::VaList, va_);
        Self::Format(this, Self::kRuntimeError, format, &raw mut arguments as *mut __va_list_tag);
    }

    /// Create and return exception object.
    pub unsafe fn Reify(this: *mut Self) -> DirectHandle<JSObject> {
        let mut constructor = DirectHandle::<JSFunction>::new();
        match (*this).error_type_ {
            Self::kNone => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            Self::kTypeError => {
                constructor = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::type_error_function(
                    (*this).isolate_,
                ));
            }
            Self::kRangeError => {
                constructor = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::range_error_function(
                    (*this).isolate_,
                ));
            }
            Self::kCompileError => {
                constructor = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(
                    Isolate::wasm_compile_error_function((*this).isolate_),
                );
            }
            Self::kLinkError => {
                constructor = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(Isolate::wasm_link_error_function(
                    (*this).isolate_,
                ));
            }
            Self::kRuntimeError => {
                constructor = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(
                    Isolate::wasm_runtime_error_function((*this).isolate_),
                );
            }
            _ => {}
        }
        let message = DirectHandle::<String_>::internal_new_T_674_f08ef(
            Factory::NewStringFromUtf8(
                Isolate::factory((*this).isolate_),
                <basic_string<i8>>::to_string_view(&raw const (*this).error_msg_),
                allocation_type::kYoung,
            )
            .ToHandleChecked(),
        );
        Self::Reset(this);
        DirectHandle::<JSObject>::internal_new_T_674_f08ef(
            Factory::NewError_DirectHandle_JSFunction_DirectHandle_String__Di(
                Isolate::factory((*this).isolate_),
                constructor,
                message,
                DirectHandle::<Object>::new(),
            ),
        )
    }

    /// Reset any error which was set on this thrower.
    pub unsafe fn Reset(this: *mut Self) {
        (*this).error_type_ = Self::kNone;
        <basic_string<i8>>::clear(&raw mut (*this).error_msg_);
    }

    pub unsafe fn dtor(this: *mut Self) {
        'body: {
            if !Self::error(this) || Isolate::has_exception((*this).isolate_) {
                break 'body;
            }
            Isolate::Throw(
                (*this).isolate_,
                Tagged_Object::new_TaggedImpl_1_usize(Self::Reify(this).internal_op_deref_const_6bcd5().base.base),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
        }
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).error_msg_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmError {
    pub offset_: u32,
    pub message_: basic_string<i8>,
}

impl rt::Destroy for WasmError {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmError) { WasmError::dtor(this) }
}

impl WasmError {
    #[inline]
    pub unsafe fn wasm_ctor_WasmError_ref_ad0c7(this: *mut Self, p1: *const Self) {
        (*this).offset_ = (*p1).offset_;
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).message_, &raw const (*p1).message_);
    }

    #[inline]
    pub unsafe fn wasm_ctor_WasmError_ref_44398(this: *mut Self, p1: *mut Self) {
        (*this).offset_ = (*p1).offset_;
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).message_, &raw mut (*p1).message_);
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        (*this).offset_ = (*p1).offset_;
        <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*this).message_, &raw mut (*p1).message_);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).message_); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).offset_ = Self::kNoErrorOffset;
        <basic_string<i8>>::ctor(&raw mut (*this).message_);
    }

    #[inline]
    pub unsafe fn ctor_u32_string(this: *mut Self, offset: u32, message: *mut basic_string<i8>) {
        (*this).offset_ = offset;
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).message_, message);
    }

    #[inline]
    pub unsafe fn ctor_u32_i8_ptr(this: *mut Self, offset: u32, format: *const i8, va_: rt::Varargs) {
        (*this).offset_ = offset;
        <basic_string<i8>>::ctor(&raw mut (*this).message_);
        let mut args = rt::room!([__va_list_tag; 1]);
        rt::va_start(&raw mut args as *mut rt::VaList, va_);
        {
            rt::temp!(t_1, basic_string<i8>);
            Self::FormatError(t_1.p(), format, &raw mut args as *mut __va_list_tag);
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*this).message_, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn has_error(this: *const Self) -> bool { (*this).offset_ != Self::kNoErrorOffset }

    #[inline]
    pub unsafe fn to_bool(this: *const Self) -> bool { Self::has_error(this) }

    #[inline]
    pub unsafe fn offset(this: *const Self) -> u32 { (*this).offset_ }

    #[inline]
    pub unsafe fn message(this: *const Self) -> *const basic_string<i8> { &raw const (*this).message_ }

    pub const kNoErrorOffset: u32 = kMaxUInt32;
}

/// Either a result of type T, or a WasmError.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Result_<T> {
    pub value_: T,
    pub error_: WasmError,
}

impl rt::Destroy for Result_<*mut rt::c_void> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Result_<*mut rt::c_void>) { Result_::<*mut rt::c_void>::wasm_dtor_fcd75(this) }
}

impl Result_<*mut rt::c_void> {
    #[inline]
    pub unsafe fn wasm_dtor_fcd75(this: *mut Self) { WasmError::dtor(&raw mut (*this).error_); }

    /// Construct a Result from anything that can be used to construct a T value.
    #[inline]
    pub unsafe fn ctor_mutrtcvoid(this: *mut Self, value: *mut *mut rt::c_void) {
        (*this).value_ = std::ptr::null_mut::<rt::c_void>();
        WasmError::ctor(&raw mut (*this).error_);
    }

    #[inline]
    pub unsafe fn wasm_ctor_WasmError_1c59c(this: *mut Self, error: *mut WasmError) {
        (*this).value_ = std::ptr::null_mut::<rt::c_void>();
        WasmError::wasm_ctor_WasmError_ref_44398(&raw mut (*this).error_, error);
    }

    /// Implicitly convert a Result<T> to Result<U> if T implicitly converts to U.
    /// Only provide that for r-value references (i.e. temporary objects) though,
    /// to be used if passing or returning a result by value.
    #[inline]
    pub unsafe fn to_Result__shared_ptr_WasmModule_shared_ptr_WasmModule(
        ret: *mut Result_<shared_ptr<WasmModule>>,
        this: *const Self,
    ) {
        {
            rt::temp!(t_1, WasmError);
            if Self::ok(this) {
                Result_::<shared_ptr<WasmModule>>::ctor_const_mutrtcvoid(ret, &raw const (*this).value_);
            } else {
                WasmError::wasm_ctor_WasmError_ref_ad0c7(t_1.p(), &raw const (*this).error_);
                Result_::<shared_ptr<WasmModule>>::wasm_ctor_WasmError_9a80f(ret, t_1.live());
            }
        }
    }
}

impl rt::Destroy for Result_<shared_ptr<WasmModule>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Result_<shared_ptr<WasmModule>>) {
        Result_::<shared_ptr<WasmModule>>::wasm_dtor_94284(this)
    }
}

impl Result_<shared_ptr<WasmModule>> {
    #[inline]
    pub unsafe fn wasm_dtor_94284(this: *mut Self) {
        WasmError::dtor(&raw mut (*this).error_);
        <shared_ptr<WasmModule>>::dtor(&raw mut (*this).value_);
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        <shared_ptr<WasmModule>>::__Cr_op_assign_T_9eac1(&raw mut (*this).value_, &raw mut (*p1).value_);
        WasmError::op_assign(&raw mut (*this).error_, &raw mut (*p1).error_);
        this
    }

    #[inline]
    pub unsafe fn ctor_const_mutrtcvoid(this: *mut Self, value: *const *mut rt::c_void) {
        (*this).value_ = <shared_ptr<WasmModule>>::__Cr_new_mutrtcvoid_870db(std::ptr::null_mut::<rt::c_void>());
        WasmError::ctor(&raw mut (*this).error_);
    }

    #[inline]
    pub unsafe fn ctor_const_shared_ptr_WasmModule(this: *mut Self, value: shared_ptr<WasmModule>) {
        (*this).value_ = <shared_ptr<WasmModule>>::__Cr_new_T_d58d3(value);
        WasmError::ctor(&raw mut (*this).error_);
    }

    #[inline]
    pub unsafe fn wasm_ctor_WasmError_9a80f(this: *mut Self, error: *mut WasmError) {
        (*this).value_ = <shared_ptr<WasmModule>>::__Cr_new_2f63b();
        WasmError::wasm_ctor_WasmError_ref_44398(&raw mut (*this).error_, error);
    }

    /// Accessor for the value. Returns const reference if {this} is l-value or
    /// const, and returns r-value reference if {this} is r-value. This allows to
    /// extract non-copyable values like {std::unique_ptr} by using
    /// {std::move(result).value()}.
    #[inline]
    pub unsafe fn value_const(this: *const Self) -> *const shared_ptr<WasmModule> { &raw const (*this).value_ }
}

impl Result_<pair_968c> {
    #[inline]
    pub unsafe fn ctor_56e6(this: *mut Self, value: *mut pair_968c) {
        (*this).value_ = pair_968c::new_pair_968c_ref(value);
        WasmError::ctor(&raw mut (*this).error_);
    }

    #[inline]
    pub unsafe fn wasm_ctor_WasmError_d376b(this: *mut Self, error: *mut WasmError) {
        (*this).value_ = pair_968c::new_1bf4();
        WasmError::wasm_ctor_WasmError_ref_44398(&raw mut (*this).error_, error);
    }
}

impl<T: Copy> Result_<T> {
    #[inline]
    pub unsafe fn ok(this: *const Self) -> bool { !Self::failed(this) }

    #[inline]
    pub unsafe fn failed(this: *const Self) -> bool { WasmError::has_error(&raw const (*this).error_) }

    #[inline]
    pub unsafe fn error_const(this: *const Self) -> *const WasmError { &raw const (*this).error_ }

    #[inline]
    pub unsafe fn error(this: *mut Self) -> *mut WasmError { &raw mut (*this).error_ }

    #[inline]
    pub unsafe fn value(this: *mut Self) -> *mut T { &raw mut (*this).value_ }
}

/// A helper for generating error messages that bubble up to JS exceptions.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ErrorThrower {
    pub isolate_: *mut Isolate,
    pub context_: *const i8,
    pub error_type_: ErrorThrower_ErrorType,
    pub error_msg_: basic_string<i8>,
}

impl rt::Destroy for ErrorThrower {
    #[inline(always)]
    unsafe fn destroy(this: *mut ErrorThrower) { ErrorThrower::dtor(this) }
}

impl ErrorThrower {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, context: *const i8) {
        (*this).isolate_ = isolate;
        (*this).context_ = context;
        (*this).error_type_ = Self::kNone;
        <basic_string<i8>>::ctor(&raw mut (*this).error_msg_);
    }

    #[inline]
    pub unsafe fn CompileFailed(this: *mut Self, error: *const WasmError) {
        Self::CompileError(
            this,
            c"%s @+%u".as_ptr(),
            rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(WasmError::message(error)), WasmError::offset(error)),
        );
    }

    #[inline]
    pub unsafe fn error(this: *const Self) -> bool { (*this).error_type_ != Self::kNone }

    #[inline]
    pub unsafe fn wasm_error(this: *mut Self) -> bool { (*this).error_type_ as i32 >= Self::kFirstWasmError as i32 }

    #[inline]
    pub unsafe fn error_msg(this: *mut Self) -> *const i8 {
        <basic_string<i8>>::__Cr_c_str_const_e0295(&raw const (*this).error_msg_)
    }

    #[inline]
    pub unsafe fn context_name(this: *const Self) -> *const i8 { (*this).context_ }
}

pub type ErrorThrower_ErrorType = u32;
impl ErrorThrower {
    pub const kNone: ErrorThrower_ErrorType = 0;
    /// General errors.
    pub const kTypeError: ErrorThrower_ErrorType = 1;
    pub const kRangeError: ErrorThrower_ErrorType = 2;
    /// Wasm errors.
    pub const kCompileError: ErrorThrower_ErrorType = 3;
    pub const kLinkError: ErrorThrower_ErrorType = 4;
    pub const kRuntimeError: ErrorThrower_ErrorType = 5;
    /// Marker.
    pub const kFirstWasmError: ErrorThrower_ErrorType = Self::kCompileError;
}
