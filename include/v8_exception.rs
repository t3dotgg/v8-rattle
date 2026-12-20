// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-exception.h

use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local;
use crate::include::v8_object::Object;
use crate::include::v8_primitive::String;
use crate::src::execution::isolate;

/// *
/// Create new error objects by calling the corresponding error object
/// constructor with the message.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Exception {
    pub _empty: u8,
}

/// *
/// This is a part of experimental Api and might be changed without further
/// notice.
/// Do not use it.
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ExceptionContext {
    Unknown,
    Constructor,
    Operation,
    AttributeGet,
    AttributeSet,
    IndexedQuery,
    IndexedGetter,
    IndexedDescriptor,
    IndexedSetter,
    IndexedDefiner,
    IndexedDeleter,
    NamedQuery,
    NamedGetter,
    NamedDescriptor,
    NamedSetter,
    NamedDefiner,
    NamedDeleter,
    NamedEnumerator,
}

impl ExceptionContext {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn exception_context(number: u32) -> Self {
        if !matches!(number, 0..=17) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

/// *
/// This is a part of experimental Api and might be changed without further
/// notice.
/// Do not use it.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExceptionPropagationMessage {
    pub isolate: *mut Isolate,
    pub exception: Local<Object>,
    pub interface_name: Local<String>,
    pub property_name: Local<String>,
    pub exception_context: ExceptionContext,
}

impl ExceptionPropagationMessage {
    #[inline]
    pub unsafe fn new(
        isolate: *mut Isolate,
        exception: Local<Object>,
        interface_name: Local<String>,
        property_name: Local<String>,
        exception_context: ExceptionContext,
    ) -> Self {
        Self { isolate, exception, interface_name, property_name, exception_context }
    }

    #[inline(always)]
    pub unsafe fn get_isolate(this: *const Self) -> *mut Isolate { (*this).isolate }

    #[inline(always)]
    pub unsafe fn get_exception(this: *const Self) -> Local<Object> { (*this).exception }

    #[inline(always)]
    pub unsafe fn get_interface_name(this: *const Self) -> Local<String> { (*this).interface_name }

    #[inline(always)]
    pub unsafe fn get_property_name(this: *const Self) -> Local<String> { (*this).property_name }

    #[inline(always)]
    pub unsafe fn get_exception_context(this: *const Self) -> ExceptionContext { (*this).exception_context }
}

/// *
/// An external exception handler.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryCatch {
    pub i_isolate: *mut isolate::Isolate,
    pub next: *mut TryCatch,
    pub exception: *mut rt::c_void,
    pub message_obj: *mut rt::c_void,
    pub js_stack_comparable_address: usize,
    pub flags: u8,
}

impl TryCatch {
    /// *
    /// There are cases when the raw address of C++ TryCatch object cannot be
    /// used for comparisons with addresses into the JS stack. The cases are:
    /// 1) ARM, ARM64 and MIPS simulators which have separate JS stack.
    /// 2) Address sanitizer allocates local C++ object in the heap when
    ///   UseAfterReturn mode is enabled.
    /// This method returns address that can be used for comparisons with
    /// addresses into the JS stack. When neither simulator nor ASAN's
    /// UseAfterReturn is enabled, then the address returned will be the address
    /// of the C++ try catch handler itself.
    #[inline]
    pub unsafe fn js_stack_comparable_address_private(this: *mut Self) -> usize { (*this).js_stack_comparable_address }
}

impl rt::Destroy for TryCatch {
    #[inline(always)]
    unsafe fn destroy(this: *mut TryCatch) { TryCatch::destroy(this) }
}
