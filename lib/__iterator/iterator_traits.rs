// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/iterator_traits.h

#[repr(C)]
#[derive(Clone, Copy)]
pub struct input_iterator_tag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct forward_iterator_tag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct bidirectional_iterator_tag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct random_access_iterator_tag {
    pub _empty: u8,
}
