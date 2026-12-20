// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__filesystem/perms.h

/// On Windows, these permission bits map to one single readonly flag per
/// file, and the executable bit is always returned as set. When setting
/// permissions, as long as the write bit is set for either owner, group or
/// others, the readonly flag is cleared.
pub type perms = u32;
pub mod perms_ {
    pub const none: u32 = 0;
    pub const owner_read: u32 = 0o400;
    pub const owner_write: u32 = 0o200;
    pub const owner_exec: u32 = 0o100;
    pub const owner_all: u32 = 0o700;
    pub const group_read: u32 = 0o40;
    pub const group_write: u32 = 0o20;
    pub const group_exec: u32 = 8;
    pub const group_all: u32 = 0o70;
    pub const others_read: u32 = 4;
    pub const others_write: u32 = 2;
    pub const others_exec: u32 = 1;
    pub const others_all: u32 = 7;
    pub const all: u32 = 0o777;
    pub const set_uid: u32 = 0o4000;
    pub const set_gid: u32 = 0o2000;
    pub const sticky_bit: u32 = 0o1000;
    pub const mask: u32 = 0o7777;
    pub const unknown: u32 = 0xFFFF;
}
