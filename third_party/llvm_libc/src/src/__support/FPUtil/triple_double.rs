//===-- Utilities for triple-double data type. ------------------*- C++ -*-===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/llvm-libc/src/src/__support/FPUtil/triple_double.h

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TripleDouble {
    pub lo: f64,
    pub mid: f64,
    pub hi: f64,
}
