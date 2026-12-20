// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__filesystem/file_type.h

/// On Windows, the library never identifies files as block, character, fifo
/// or socket.
pub type file_type = i8;
pub mod file_type_ {
    pub const none: i8 = 0;
    pub const not_found: i8 = -1;
    pub const regular: i8 = 1;
    pub const directory: i8 = 2;
    pub const symlink: i8 = 3;
    pub const block: i8 = 4;
    pub const character: i8 = 5;
    pub const fifo: i8 = 6;
    pub const socket: i8 = 7;
    pub const unknown: i8 = 8;
}
