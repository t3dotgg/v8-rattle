// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__filesystem/copy_options.h

pub type copy_options = u16;
pub mod copy_options_ {
    pub const none: u16 = 0;
    pub const skip_existing: u16 = 1;
    pub const overwrite_existing: u16 = 2;
    pub const update_existing: u16 = 4;
    pub const recursive: u16 = 8;
    pub const copy_symlinks: u16 = 16;
    pub const skip_symlinks: u16 = 32;
    pub const directories_only: u16 = 64;
    pub const create_symlinks: u16 = 128;
    pub const create_hard_links: u16 = 256;
    pub const __in_recursive_copy: u16 = 512;
}
