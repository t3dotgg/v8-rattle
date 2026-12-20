// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__functional/operations.h

use crate::include::v8_persistent_handle::{Global_Module, PersistentBase_Module};
use crate::include::v8_platform::TaskRunner;
use crate::src::d8::copies::lib::__memory::shared_ptr::{op_eq_Worker_Worker, shared_ptr_Worker};
use crate::src::d8::d8::DynamicImportData;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_shared_ptr_Worker {
    pub _empty: u8,
}

impl equal_to_shared_ptr_Worker {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: Self) -> *mut Self { this }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_DynamicImportData_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_Global_Module {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_TaskRunner_ptr {
    pub _empty: u8,
}

impl equal_to_shared_ptr_Worker {
    #[inline]
    pub unsafe fn call(self, __x: shared_ptr_Worker, __y: shared_ptr_Worker) -> bool { op_eq_Worker_Worker(__x, __y) }
}

impl equal_to_DynamicImportData_ptr {
    #[inline]
    pub unsafe fn call(self, __x: *mut DynamicImportData, __y: *mut DynamicImportData) -> bool { __x == __y }
}

impl equal_to_Global_Module {
    #[inline]
    pub unsafe fn call(self, __x: *const Global_Module, __y: *const Global_Module) -> bool {
        PersistentBase_Module::op_eq_Module(__x as *const PersistentBase_Module, __y as *const PersistentBase_Module)
    }
}

impl equal_to_TaskRunner_ptr {
    #[inline]
    pub unsafe fn call(self, __x: *mut TaskRunner, __y: *mut TaskRunner) -> bool { __x == __y }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct less_pair_string_ModuleType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct less_pair_string_ScriptType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct less_shared_ptr_Worker {
    pub _empty: u8,
}
