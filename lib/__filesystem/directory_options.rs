// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__filesystem/directory_options.h

pub type directory_options = u8;
pub mod directory_options_ {
    pub const none: u8 = 0;
    pub const follow_directory_symlink: u8 = 1;
    pub const skip_permission_denied: u8 = 2;
}
