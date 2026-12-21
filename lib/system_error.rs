// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__system_error/errc.h, third_party/libc++/src/include/__system_error/error_category.h, third_party/libc++/src/include/__system_error/error_code.h

#[cfg(feature = "testing")]
use crate::imports::{generic_category, system_category};
use rt::{Place as _, Ptr, Text as _};

// Some error codes are not present on all platforms, so we provide equivalents
// for them:

/// enum class errc
///
/// LWG3869 deprecates the UNIX STREAMS macros and enum values.
/// This makes the code cumbersome:
/// - the enum value is deprecated and should show a diagnostic,
/// - the macro is deprecated and should _not_ show a diagnostic in this
///   context, and
/// - the macro is not always available.
/// This leads to the odd pushing and popping of the deprecated
/// diagnostic.
pub type errc = i32;
pub mod errc_ {
    pub const ADDRESS_FAMILY_NOT_SUPPORTED: i32 = 97;
    pub const ADDRESS_IN_USE: i32 = 98;
    pub const ADDRESS_NOT_AVAILABLE: i32 = 99;
    pub const ALREADY_CONNECTED: i32 = 106;
    pub const ARGUMENT_LIST_TOO_LONG: i32 = 7;
    pub const ARGUMENT_OUT_OF_DOMAIN: i32 = 33;
    pub const BAD_ADDRESS: i32 = 14;
    pub const BAD_FILE_DESCRIPTOR: i32 = 9;
    pub const BAD_MESSAGE: i32 = 74;
    pub const BROKEN_PIPE: i32 = 32;
    pub const CONNECTION_ABORTED: i32 = 103;
    pub const CONNECTION_ALREADY_IN_PROGRESS: i32 = 114;
    pub const CONNECTION_REFUSED: i32 = 111;
    pub const CONNECTION_RESET: i32 = 104;
    pub const CROSS_DEVICE_LINK: i32 = 18;
    pub const DESTINATION_ADDRESS_REQUIRED: i32 = 89;
    pub const DEVICE_OR_RESOURCE_BUSY: i32 = 16;
    pub const DIRECTORY_NOT_EMPTY: i32 = 39;
    pub const EXECUTABLE_FORMAT_ERROR: i32 = 8;
    pub const FILE_EXISTS: i32 = 17;
    pub const FILE_TOO_LARGE: i32 = 27;
    pub const FILENAME_TOO_LONG: i32 = 36;
    pub const FUNCTION_NOT_SUPPORTED: i32 = 38;
    pub const HOST_UNREACHABLE: i32 = 113;
    pub const IDENTIFIER_REMOVED: i32 = 43;
    pub const ILLEGAL_BYTE_SEQUENCE: i32 = 84;
    pub const INAPPROPRIATE_IO_CONTROL_OPERATION: i32 = 25;
    pub const INTERRUPTED: i32 = 4;
    pub const INVALID_ARGUMENT: i32 = 22;
    pub const INVALID_SEEK: i32 = 29;
    pub const IO_ERROR: i32 = 5;
    pub const IS_A_DIRECTORY: i32 = 21;
    pub const MESSAGE_SIZE: i32 = 90;
    pub const NETWORK_DOWN: i32 = 100;
    pub const NETWORK_RESET: i32 = 102;
    pub const NETWORK_UNREACHABLE: i32 = 101;
    pub const NO_BUFFER_SPACE: i32 = 105;
    pub const NO_CHILD_PROCESS: i32 = 10;
    pub const NO_LINK: i32 = 67;
    pub const NO_LOCK_AVAILABLE: i32 = 37;
    /// clang-format off
    pub const NO_MESSAGE_AVAILABLE: i32 = 61;
    /// clang-format on
    pub const NO_MESSAGE: i32 = 42;
    pub const NO_PROTOCOL_OPTION: i32 = 92;
    pub const NO_SPACE_ON_DEVICE: i32 = 28;
    /// clang-format off
    pub const NO_STREAM_RESOURCES: i32 = 63;
    /// clang-format on
    pub const NO_SUCH_DEVICE_OR_ADDRESS: i32 = 6;
    pub const NO_SUCH_DEVICE: i32 = 19;
    pub const NO_SUCH_FILE_OR_DIRECTORY: i32 = 2;
    pub const NO_SUCH_PROCESS: i32 = 3;
    pub const NOT_A_DIRECTORY: i32 = 20;
    pub const NOT_A_SOCKET: i32 = 88;
    /// clang-format off
    pub const NOT_A_STREAM: i32 = 60;
    /// clang-format on
    pub const NOT_CONNECTED: i32 = 107;
    pub const NOT_ENOUGH_MEMORY: i32 = 12;
    pub const NOT_SUPPORTED: i32 = 95;
    pub const OPERATION_CANCELED: i32 = 125;
    pub const OPERATION_IN_PROGRESS: i32 = 115;
    pub const OPERATION_NOT_PERMITTED: i32 = 1;
    pub const OPERATION_NOT_SUPPORTED: i32 = 95;
    pub const OPERATION_WOULD_BLOCK: i32 = 11;
    pub const OWNER_DEAD: i32 = 130;
    pub const PERMISSION_DENIED: i32 = 13;
    pub const PROTOCOL_ERROR: i32 = 71;
    pub const PROTOCOL_NOT_SUPPORTED: i32 = 93;
    pub const READ_ONLY_FILE_SYSTEM: i32 = 30;
    pub const RESOURCE_DEADLOCK_WOULD_OCCUR: i32 = 35;
    pub const RESOURCE_UNAVAILABLE_TRY_AGAIN: i32 = 11;
    pub const RESULT_OUT_OF_RANGE: i32 = 34;
    pub const STATE_NOT_RECOVERABLE: i32 = 131;
    /// clang-format off
    pub const STREAM_TIMEOUT: i32 = 62;
    /// clang-format on
    pub const TEXT_FILE_BUSY: i32 = 26;
    pub const TIMED_OUT: i32 = 110;
    pub const TOO_MANY_FILES_OPEN_IN_SYSTEM: i32 = 23;
    pub const TOO_MANY_FILES_OPEN: i32 = 24;
    pub const TOO_MANY_LINKS: i32 = 31;
    pub const TOO_MANY_SYMBOLIC_LINK_LEVELS: i32 = 40;
    pub const VALUE_TOO_LARGE: i32 = 75;
    pub const WRONG_PROTOCOL_TYPE: i32 = 91;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct error_category {
    pub vptr: Ptr<rt::Table>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct error_code {
    pub __val: i32,
    pub __cat: Ptr<error_category>,
}

impl error_code {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn new() -> Self { Self { __val: 0, __cat: Ptr::new(system_category()) } }

    #[inline]
    pub unsafe fn with_val(__val: i32, __cat: Ptr<error_category>) -> Self { Self { __val, __cat } }

    #[cfg(feature = "testing")]
    #[inline]
    pub unsafe fn clear(&self) {
        self.m().__val = 0;
        self.m().__cat = Ptr::new(system_category());
    }

    #[inline]
    pub unsafe fn to_bool(self) -> bool { self.__val != 0 }
}

#[cfg(feature = "testing")]
#[inline]
pub unsafe fn make_error_code(__e: errc) -> error_code { error_code::with_val(__e, Ptr::new(generic_category())) }
