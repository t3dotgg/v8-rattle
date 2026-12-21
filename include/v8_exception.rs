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
use rt::{Place as _, Ptr, Text as _};

/// Create new error objects by calling the corresponding error object
/// constructor with the message.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Exception {
    pub _empty: u8,
}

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
    pub const fn from_raw(number: u32) -> Self {
        if number > Self::NamedEnumerator as u32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

/// This is a part of experimental Api and might be changed without further
/// notice.
/// Do not use it.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExceptionPropagationMessage {
    pub isolate: Ptr<Isolate>,
    pub exception: Local<Object>,
    pub interface_name: Local<String>,
    pub property_name: Local<String>,
    pub exception_context: ExceptionContext,
}

impl ExceptionPropagationMessage {
    #[inline]
    pub unsafe fn new(
        isolate: Ptr<Isolate>,
        exception: Local<Object>,
        interface_name: Local<String>,
        property_name: Local<String>,
        exception_context: ExceptionContext,
    ) -> Self {
        Self { isolate, exception, interface_name, property_name, exception_context }
    }

    #[inline(always)]
    pub unsafe fn get_isolate(&self) -> Ptr<Isolate> { self.isolate }

    #[inline(always)]
    pub unsafe fn get_exception(&self) -> Local<Object> { self.exception }

    #[inline(always)]
    pub unsafe fn get_interface_name(&self) -> Local<String> { self.interface_name }

    #[inline(always)]
    pub unsafe fn get_property_name(&self) -> Local<String> { self.property_name }

    #[inline(always)]
    pub unsafe fn get_exception_context(&self) -> ExceptionContext { self.exception_context }
}

/// An external exception handler.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryCatch {
    pub i_isolate: Ptr<isolate::Isolate>,
    pub next: Ptr<TryCatch>,
    pub exception: Ptr<rt::c_void>,
    pub message_obj: Ptr<rt::c_void>,
    pub js_stack_comparable_address: usize,
    pub flags: u8,
}

impl TryCatch {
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
    pub unsafe fn js_stack_comparable_address_private(&self) -> usize { self.js_stack_comparable_address }
}

impl rt::Destroy for TryCatch {
    #[inline(always)]
    unsafe fn destroy(this: *mut TryCatch) { TryCatch::destroy(&*this) }
}
