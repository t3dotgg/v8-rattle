// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-exception.h

use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local;
use crate::include::v8_object::Object;
use crate::include::v8_primitive::String_;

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
pub type ExceptionContext = u32;
pub mod exception_context {
    pub const kUnknown: u32 = 0;
    pub const kConstructor: u32 = 1;
    pub const kOperation: u32 = 2;
    pub const kAttributeGet: u32 = 3;
    pub const kAttributeSet: u32 = 4;
    pub const kIndexedQuery: u32 = 5;
    pub const kIndexedGetter: u32 = 6;
    pub const kIndexedDescriptor: u32 = 7;
    pub const kIndexedSetter: u32 = 8;
    pub const kIndexedDefiner: u32 = 9;
    pub const kIndexedDeleter: u32 = 10;
    pub const kNamedQuery: u32 = 11;
    pub const kNamedGetter: u32 = 12;
    pub const kNamedDescriptor: u32 = 13;
    pub const kNamedSetter: u32 = 14;
    pub const kNamedDefiner: u32 = 15;
    pub const kNamedDeleter: u32 = 16;
    pub const kNamedEnumerator: u32 = 17;
}

/// *
/// This is a part of experimental Api and might be changed without further
/// notice.
/// Do not use it.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExceptionPropagationMessage {
    pub isolate_: *mut Isolate,
    pub exception_: Local<Object>,
    pub interface_name_: Local<String_>,
    pub property_name_: Local<String_>,
    pub exception_context_: ExceptionContext,
}

impl ExceptionPropagationMessage {
    #[inline]
    pub unsafe fn new(
        isolate: *mut Isolate,
        exception: Local<Object>,
        interface_name: Local<String_>,
        property_name: Local<String_>,
        exception_context: ExceptionContext,
    ) -> Self {
        Self {
            isolate_: isolate,
            exception_: exception,
            interface_name_: interface_name,
            property_name_: property_name,
            exception_context_: exception_context,
        }
    }

    #[inline(always)]
    pub unsafe fn GetIsolate(this: *const Self) -> *mut Isolate { (*this).isolate_ }

    #[inline(always)]
    pub unsafe fn GetException(this: *const Self) -> Local<Object> { (*this).exception_ }

    #[inline(always)]
    pub unsafe fn GetInterfaceName(this: *const Self) -> Local<String_> { (*this).interface_name_ }

    #[inline(always)]
    pub unsafe fn GetPropertyName(this: *const Self) -> Local<String_> { (*this).property_name_ }

    #[inline(always)]
    pub unsafe fn GetExceptionContext(this: *const Self) -> ExceptionContext { (*this).exception_context_ }
}

/// *
/// An external exception handler.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryCatch {
    pub i_isolate_: *mut crate::src::execution::isolate::Isolate,
    pub next_: *mut TryCatch,
    pub exception_: *mut rt::c_void,
    pub message_obj_: *mut rt::c_void,
    pub js_stack_comparable_address_: usize,
    pub flags_: u8,
}

impl rt::Destroy for TryCatch {
    #[inline(always)]
    unsafe fn destroy(this: *mut TryCatch) { TryCatch::dtor(this) }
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
    pub unsafe fn JSStackComparableAddressPrivate(this: *mut Self) -> usize { (*this).js_stack_comparable_address_ }
}
