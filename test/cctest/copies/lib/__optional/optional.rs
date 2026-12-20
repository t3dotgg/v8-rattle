//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__optional/optional.h

use crate::imports::__libcpp_verbose_abort_87ddb;
use crate::include::v8_context::Context_BackupIncumbentScope;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local_Context;
use crate::lib::__utility::in_place::{in_place, in_place_t};
use crate::src::builtins::copies::lib::__optional::optional::{
    __optional_copy_assign_base_TNode_Smi_1, __optional_copy_base_TNode_Smi_1, __optional_destruct_base_TNode_Smi_1,
    __optional_move_assign_base_TNode_Smi_1, __optional_move_base_TNode_Smi_1, __optional_storage_base_TNode_Smi,
    optional_TNode_Smi,
};
use crate::src::codegen::tnode::TNode_Smi;
use crate::src::profiler::heap_snapshot_generator::EntrySourceLocation;
use crate::test_::cctest::copies::lib::__memory::construct_at::{__construct_at_TryCatch_c52d, __construct_at_d029};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_destruct_base_BackupIncumbentScope_0 {
    pub __val_: Context_BackupIncumbentScope,
    pub __engaged_: bool,
}

impl __optional_destruct_base_BackupIncumbentScope_0 {
    #[inline(always)]
    pub unsafe fn __null_state_(&self) -> *mut i8 { &raw const *self as *mut i8 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_destruct_base_TryCatch_0 {
    pub __val_: TryCatch,
    pub __engaged_: bool,
}

impl __optional_destruct_base_TryCatch_0 {
    #[inline(always)]
    pub unsafe fn __null_state_(&self) -> *mut i8 { &raw const *self as *mut i8 }
}

impl __optional_destruct_base_BackupIncumbentScope_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if (*this).__engaged_ {
            Context_BackupIncumbentScope::dtor(&raw mut (*this).__val_);
        }
    }
}

impl __optional_destruct_base_TryCatch_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if (*this).__engaged_ {
            TryCatch::dtor(&raw mut (*this).__val_);
        }
    }
}

impl __optional_destruct_base_BackupIncumbentScope_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __val_: rt::room!(Context_BackupIncumbentScope), __engaged_: false } }
}

impl __optional_destruct_base_TryCatch_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __val_: rt::room!(TryCatch), __engaged_: false } }
}

impl __optional_destruct_base_BackupIncumbentScope_0 {
    #[inline]
    pub unsafe fn reset(this: *mut Self) {
        if (*this).__engaged_ {
            Context_BackupIncumbentScope::dtor(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __optional_destruct_base_TryCatch_0 {
    #[inline]
    pub unsafe fn reset(this: *mut Self) {
        if (*this).__engaged_ {
            TryCatch::dtor(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_destruct_base_EntrySourceLocation_1 {
    pub __val_: EntrySourceLocation,
    pub __engaged_: bool,
}

impl __optional_destruct_base_EntrySourceLocation_1 {
    #[inline(always)]
    pub unsafe fn __null_state_(&self) -> *mut i8 { &raw const *self as *mut i8 }
}

impl __optional_destruct_base_EntrySourceLocation_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __val_: rt::room!(EntrySourceLocation), __engaged_: false } }

    #[inline]
    pub unsafe fn new_EntrySourceLocation_ref(p1: in_place_t, __args: *const EntrySourceLocation) -> Self {
        Self { __val_: *__args, __engaged_: true }
    }
}

impl __optional_destruct_base_TNode_Smi_1 {
    #[inline]
    pub unsafe fn new_TNode_Smi(p1: in_place_t, __args: TNode_Smi) -> Self { Self { __val_: __args, __engaged_: true } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_storage_base_BackupIncumbentScope {
    pub base: __optional_destruct_base_BackupIncumbentScope_0,
}

impl __optional_storage_base_BackupIncumbentScope {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_destruct_base_BackupIncumbentScope_0::new() } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_destruct_base_BackupIncumbentScope_0::dtor(
            this as *mut __optional_destruct_base_BackupIncumbentScope_0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_storage_base_TryCatch {
    pub base: __optional_destruct_base_TryCatch_0,
}

impl __optional_storage_base_TryCatch {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_destruct_base_TryCatch_0::new() } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_destruct_base_TryCatch_0::dtor(this as *mut __optional_destruct_base_TryCatch_0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_storage_base_EntrySourceLocation {
    pub base: __optional_destruct_base_EntrySourceLocation_1,
}

impl __optional_storage_base_EntrySourceLocation {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: *const EntrySourceLocation) -> Self {
        Self { base: __optional_destruct_base_EntrySourceLocation_1::new_EntrySourceLocation_ref(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_destruct_base_EntrySourceLocation_1::new() } }
}

impl __optional_storage_base_TNode_Smi {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_Smi_ref_01e71(p1: in_place_t, p2: TNode_Smi) -> Self {
        Self { base: __optional_destruct_base_TNode_Smi_1::new_TNode_Smi(p1, p2) }
    }
}

impl __optional_storage_base_TryCatch {
    #[inline]
    pub unsafe fn has_value(this: *const Self) -> bool { (*this).base.__engaged_ }
}

impl __optional_storage_base_EntrySourceLocation {
    #[inline]
    pub unsafe fn has_value(this: *const Self) -> bool { (*this).base.__engaged_ }
}

impl __optional_storage_base_BackupIncumbentScope {
    #[inline]
    pub unsafe fn __get(this: *mut Self) -> *mut Context_BackupIncumbentScope { &raw mut (*this).base.__val_ }
}

impl __optional_storage_base_TryCatch {
    #[inline]
    pub unsafe fn __get(this: *mut Self) -> *mut TryCatch { &raw mut (*this).base.__val_ }
}

impl __optional_storage_base_EntrySourceLocation {
    #[inline]
    pub unsafe fn __get(this: *mut Self) -> *mut EntrySourceLocation { &raw mut (*this).base.__val_ }
}

impl __optional_storage_base_BackupIncumbentScope {
    #[inline]
    pub unsafe fn __construct_Local_Context_ref(this: *mut Self, __args: Local_Context) {
        __construct_at_d029(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_TryCatch {
    #[inline]
    pub unsafe fn __construct_Isolate_ptr_ref(this: *mut Self, __args: *mut Isolate) {
        __construct_at_TryCatch_c52d(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_base_EntrySourceLocation_1 {
    pub base: __optional_storage_base_EntrySourceLocation,
}

impl __optional_copy_base_EntrySourceLocation_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_storage_base_EntrySourceLocation::new() } }

    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: *const EntrySourceLocation) -> Self {
        Self { base: __optional_storage_base_EntrySourceLocation::new_in_place_t(p1, p2) }
    }
}

impl __optional_copy_base_TNode_Smi_1 {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_Smi_ref_1ac64(p1: in_place_t, p2: TNode_Smi) -> Self {
        Self { base: __optional_storage_base_TNode_Smi::__Cr_new_in_place_t_TNode_Smi_ref_01e71(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_base_BackupIncumbentScope_0 {
    pub base: __optional_storage_base_BackupIncumbentScope,
}

impl __optional_copy_base_BackupIncumbentScope_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_storage_base_BackupIncumbentScope::dtor(this as *mut __optional_storage_base_BackupIncumbentScope);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_base_TryCatch_0 {
    pub base: __optional_storage_base_TryCatch,
}

impl __optional_copy_base_TryCatch_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_storage_base_TryCatch::dtor(this as *mut __optional_storage_base_TryCatch);
    }
}

impl __optional_copy_base_BackupIncumbentScope_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_storage_base_BackupIncumbentScope::new() } }
}

impl __optional_copy_base_TryCatch_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_storage_base_TryCatch::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_base_EntrySourceLocation_1 {
    pub base: __optional_copy_base_EntrySourceLocation_1,
}

impl __optional_move_base_EntrySourceLocation_1 {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: *const EntrySourceLocation) -> Self {
        Self { base: __optional_copy_base_EntrySourceLocation_1::new_in_place_t(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_base_EntrySourceLocation_1::new() } }
}

impl __optional_move_base_TNode_Smi_1 {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_Smi_ref_02003(p1: in_place_t, p2: TNode_Smi) -> Self {
        Self { base: __optional_copy_base_TNode_Smi_1::__Cr_new_in_place_t_TNode_Smi_ref_1ac64(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_base_BackupIncumbentScope_0 {
    pub base: __optional_copy_base_BackupIncumbentScope_0,
}

impl __optional_move_base_BackupIncumbentScope_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_copy_base_BackupIncumbentScope_0::dtor(this as *mut __optional_copy_base_BackupIncumbentScope_0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_base_TryCatch_0 {
    pub base: __optional_copy_base_TryCatch_0,
}

impl __optional_move_base_TryCatch_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_copy_base_TryCatch_0::dtor(this as *mut __optional_copy_base_TryCatch_0);
    }
}

impl __optional_move_base_BackupIncumbentScope_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_base_BackupIncumbentScope_0::new() } }
}

impl __optional_move_base_TryCatch_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_base_TryCatch_0::new() } }
}

impl __optional_copy_assign_base_TNode_Smi_1 {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_Smi_ref_5edbb(p1: in_place_t, p2: TNode_Smi) -> Self {
        Self { base: __optional_move_base_TNode_Smi_1::__Cr_new_in_place_t_TNode_Smi_ref_02003(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_assign_base_BackupIncumbentScope_0 {
    pub base: __optional_move_base_BackupIncumbentScope_0,
}

impl __optional_copy_assign_base_BackupIncumbentScope_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_move_base_BackupIncumbentScope_0::dtor(this as *mut __optional_move_base_BackupIncumbentScope_0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_assign_base_TryCatch_0 {
    pub base: __optional_move_base_TryCatch_0,
}

impl __optional_copy_assign_base_TryCatch_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_move_base_TryCatch_0::dtor(this as *mut __optional_move_base_TryCatch_0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_assign_base_EntrySourceLocation_0 {
    pub base: __optional_move_base_EntrySourceLocation_1,
}

impl __optional_copy_assign_base_EntrySourceLocation_0 {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: *const EntrySourceLocation) -> Self {
        Self { base: __optional_move_base_EntrySourceLocation_1::new_in_place_t(p1, p2) }
    }
}

impl __optional_copy_assign_base_BackupIncumbentScope_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_base_BackupIncumbentScope_0::new() } }
}

impl __optional_copy_assign_base_TryCatch_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_base_TryCatch_0::new() } }
}

impl __optional_copy_assign_base_EntrySourceLocation_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_base_EntrySourceLocation_1::new() } }
}

impl __optional_move_assign_base_TNode_Smi_1 {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_TNode_Smi_ref_212aa(p1: in_place_t, p2: TNode_Smi) -> Self {
        Self { base: __optional_copy_assign_base_TNode_Smi_1::__Cr_new_in_place_t_TNode_Smi_ref_5edbb(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_assign_base_BackupIncumbentScope_0 {
    pub base: __optional_copy_assign_base_BackupIncumbentScope_0,
}

impl __optional_move_assign_base_BackupIncumbentScope_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_copy_assign_base_BackupIncumbentScope_0::dtor(
            this as *mut __optional_copy_assign_base_BackupIncumbentScope_0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_assign_base_TryCatch_0 {
    pub base: __optional_copy_assign_base_TryCatch_0,
}

impl __optional_move_assign_base_TryCatch_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_copy_assign_base_TryCatch_0::dtor(this as *mut __optional_copy_assign_base_TryCatch_0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_assign_base_EntrySourceLocation_0 {
    pub base: __optional_copy_assign_base_EntrySourceLocation_0,
}

impl __optional_move_assign_base_EntrySourceLocation_0 {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: *const EntrySourceLocation) -> Self {
        Self { base: __optional_copy_assign_base_EntrySourceLocation_0::new_in_place_t(p1, p2) }
    }
}

impl __optional_move_assign_base_BackupIncumbentScope_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_assign_base_BackupIncumbentScope_0::new() } }
}

impl __optional_move_assign_base_TryCatch_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_assign_base_TryCatch_0::new() } }
}

impl __optional_move_assign_base_EntrySourceLocation_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_assign_base_EntrySourceLocation_0::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct optional_BackupIncumbentScope {
    pub base: __optional_move_assign_base_BackupIncumbentScope_0,
}

impl rt::Destroy for optional_BackupIncumbentScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_BackupIncumbentScope) { optional_BackupIncumbentScope::dtor(this) }
}

impl optional_BackupIncumbentScope {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_move_assign_base_BackupIncumbentScope_0::dtor(
            this as *mut __optional_move_assign_base_BackupIncumbentScope_0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct optional_TryCatch {
    pub base: __optional_move_assign_base_TryCatch_0,
}

impl rt::Destroy for optional_TryCatch {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_TryCatch) { optional_TryCatch::dtor(this) }
}

impl optional_TryCatch {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_move_assign_base_TryCatch_0::dtor(this as *mut __optional_move_assign_base_TryCatch_0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct optional_EntrySourceLocation {
    pub base: __optional_move_assign_base_EntrySourceLocation_0,
}

impl optional_BackupIncumbentScope {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_assign_base_BackupIncumbentScope_0::new() } }
}

impl optional_TryCatch {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_assign_base_TryCatch_0::new() } }
}

impl optional_EntrySourceLocation {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_assign_base_EntrySourceLocation_0::new() } }

    #[inline]
    pub unsafe fn new_EntrySourceLocation_ref_0(__v: *const EntrySourceLocation) -> Self {
        Self { base: __optional_move_assign_base_EntrySourceLocation_0::new_in_place_t(in_place, __v) }
    }
}

impl optional_TNode_Smi {
    #[inline]
    pub unsafe fn new_TNode_Smi_0(__v: TNode_Smi) -> Self {
        Self { base: __optional_move_assign_base_TNode_Smi_1::__Cr_new_in_place_t_TNode_Smi_ref_212aa(in_place, __v) }
    }
}

impl optional_BackupIncumbentScope {
    #[inline]
    pub unsafe fn emplace_Local_Context_ref_0(
        this: *mut Self,
        __args: *mut Local_Context,
    ) -> *mut Context_BackupIncumbentScope {
        __optional_destruct_base_BackupIncumbentScope_0::reset(&raw mut (*this).base.base.base.base.base.base);
        __optional_storage_base_BackupIncumbentScope::__construct_Local_Context_ref(
            &raw mut (*this).base.base.base.base.base,
            *__args,
        );
        __optional_storage_base_BackupIncumbentScope::__get(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional_TryCatch {
    #[inline]
    pub unsafe fn emplace_Isolate_ptr_ref_0(this: *mut Self, __args: *mut *mut Isolate) -> *mut TryCatch {
        __optional_destruct_base_TryCatch_0::reset(&raw mut (*this).base.base.base.base.base.base);
        __optional_storage_base_TryCatch::__construct_Isolate_ptr_ref(
            &raw mut (*this).base.base.base.base.base,
            *__args,
        );
        __optional_storage_base_TryCatch::__get(&raw mut (*this).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn op_arrow(this: *mut Self) -> *mut TryCatch {
        rt::check!(__optional_storage_base_TryCatch::has_value(&raw const (*this).base.base.base.base.base), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:523: libc++ Hardening assertion this->has_value() failed: optional operator-> called on a disengaged value\n".as_ptr()));
        __optional_storage_base_TryCatch::__get(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional_EntrySourceLocation {
    #[inline]
    pub unsafe fn op_arrow(this: *mut Self) -> *mut EntrySourceLocation {
        rt::check!(__optional_storage_base_EntrySourceLocation::has_value(&raw const (*this).base.base.base.base.base), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:523: libc++ Hardening assertion this->has_value() failed: optional operator-> called on a disengaged value\n".as_ptr()));
        __optional_storage_base_EntrySourceLocation::__get(&raw mut (*this).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn to_bool(this: *const Self) -> bool {
        __optional_storage_base_EntrySourceLocation::has_value(&raw const (*this).base.base.base.base.base)
    }
}
