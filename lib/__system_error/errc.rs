// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__system_error/errc.h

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
    pub const address_family_not_supported: i32 = 97;
    pub const address_in_use: i32 = 98;
    pub const address_not_available: i32 = 99;
    pub const already_connected: i32 = 106;
    pub const argument_list_too_long: i32 = 7;
    pub const argument_out_of_domain: i32 = 33;
    pub const bad_address: i32 = 14;
    pub const bad_file_descriptor: i32 = 9;
    pub const bad_message: i32 = 74;
    pub const broken_pipe: i32 = 32;
    pub const connection_aborted: i32 = 103;
    pub const connection_already_in_progress: i32 = 114;
    pub const connection_refused: i32 = 111;
    pub const connection_reset: i32 = 104;
    pub const cross_device_link: i32 = 18;
    pub const destination_address_required: i32 = 89;
    pub const device_or_resource_busy: i32 = 16;
    pub const directory_not_empty: i32 = 39;
    pub const executable_format_error: i32 = 8;
    pub const file_exists: i32 = 17;
    pub const file_too_large: i32 = 27;
    pub const filename_too_long: i32 = 36;
    pub const function_not_supported: i32 = 38;
    pub const host_unreachable: i32 = 113;
    pub const identifier_removed: i32 = 43;
    pub const illegal_byte_sequence: i32 = 84;
    pub const inappropriate_io_control_operation: i32 = 25;
    pub const interrupted: i32 = 4;
    pub const invalid_argument: i32 = 22;
    pub const invalid_seek: i32 = 29;
    pub const io_error: i32 = 5;
    pub const is_a_directory: i32 = 21;
    pub const message_size: i32 = 90;
    pub const network_down: i32 = 100;
    pub const network_reset: i32 = 102;
    pub const network_unreachable: i32 = 101;
    pub const no_buffer_space: i32 = 105;
    pub const no_child_process: i32 = 10;
    pub const no_link: i32 = 67;
    pub const no_lock_available: i32 = 37;
    /// clang-format off
    pub const no_message_available: i32 = 61;
    /// clang-format on
    pub const no_message: i32 = 42;
    pub const no_protocol_option: i32 = 92;
    pub const no_space_on_device: i32 = 28;
    /// clang-format off
    pub const no_stream_resources: i32 = 63;
    /// clang-format on
    pub const no_such_device_or_address: i32 = 6;
    pub const no_such_device: i32 = 19;
    pub const no_such_file_or_directory: i32 = 2;
    pub const no_such_process: i32 = 3;
    pub const not_a_directory: i32 = 20;
    pub const not_a_socket: i32 = 88;
    /// clang-format off
    pub const not_a_stream: i32 = 60;
    /// clang-format on
    pub const not_connected: i32 = 107;
    pub const not_enough_memory: i32 = 12;
    pub const not_supported: i32 = 95;
    pub const operation_canceled: i32 = 125;
    pub const operation_in_progress: i32 = 115;
    pub const operation_not_permitted: i32 = 1;
    pub const operation_not_supported: i32 = 95;
    pub const operation_would_block: i32 = 11;
    pub const owner_dead: i32 = 130;
    pub const permission_denied: i32 = 13;
    pub const protocol_error: i32 = 71;
    pub const protocol_not_supported: i32 = 93;
    pub const read_only_file_system: i32 = 30;
    pub const resource_deadlock_would_occur: i32 = 35;
    pub const resource_unavailable_try_again: i32 = 11;
    pub const result_out_of_range: i32 = 34;
    pub const state_not_recoverable: i32 = 131;
    /// clang-format off
    pub const stream_timeout: i32 = 62;
    /// clang-format on
    pub const text_file_busy: i32 = 26;
    pub const timed_out: i32 = 110;
    pub const too_many_files_open_in_system: i32 = 23;
    pub const too_many_files_open: i32 = 24;
    pub const too_many_links: i32 = 31;
    pub const too_many_symbolic_link_levels: i32 = 40;
    pub const value_too_large: i32 = 75;
    pub const wrong_protocol_type: i32 = 91;
}
