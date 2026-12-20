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
use crate::include::v8_platform::SharedMemoryHandle;
use crate::lib::__memory::construct_at::{
    __construct_at_MemoryRange_8fd0, __construct_at_Stream_string_ref_Stream_ptr,
    __construct_at_string_string_string_ptr,
};
use crate::lib::__optional::common::__Cr___throw_bad_optional_access_57131;
use crate::lib::__optional::nullopt_t::nullopt_t;
use crate::lib::__utility::in_place::{in_place, in_place_t};
use crate::lib::string::string;
use crate::lib::third_party::abseil_cpp::absl::strings::cord::Cord;
use crate::src::base::platform::platform::{AddressSpaceReservation, OS_MemoryRange};
use crate::src::base::platform::platform_linux::MemoryRegion;
use crate::third_party::abseil_cpp::absl::status::status_builder::Stream;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_destruct_base_Cord_0 {
    pub __val_: Cord,
    pub __engaged_: bool,
}

impl __optional_destruct_base_Cord_0 {
    #[inline(always)]
    pub unsafe fn __null_state_(&self) -> *mut i8 { &raw const *self as *mut i8 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_destruct_base_Stream_0 {
    pub __val_: Stream,
    pub __engaged_: bool,
}

impl __optional_destruct_base_Stream_0 {
    #[inline(always)]
    pub unsafe fn __null_state_(&self) -> *mut i8 { &raw const *self as *mut i8 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_destruct_base_string_0 {
    pub __val_: string,
    pub __engaged_: bool,
}

impl __optional_destruct_base_string_0 {
    #[inline(always)]
    pub unsafe fn __null_state_(&self) -> *mut i8 { &raw const *self as *mut i8 }
}

impl rt::Destroy for __optional_destruct_base_string_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_destruct_base_string_0) { __optional_destruct_base_string_0::dtor(this) }
}

impl __optional_destruct_base_Cord_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if (*this).__engaged_ {
            Cord::dtor(&raw mut (*this).__val_);
        }
    }
}

impl __optional_destruct_base_Stream_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if (*this).__engaged_ {
            Stream::dtor(&raw mut (*this).__val_);
        }
    }
}

impl __optional_destruct_base_string_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if (*this).__engaged_ {
            string::dtor(&raw mut (*this).__val_);
        }
    }
}

impl __optional_destruct_base_Cord_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __val_: rt::room!(Cord), __engaged_: false } }
}

impl __optional_destruct_base_Stream_0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        *(*this).__null_state_() = 0;
        (*this).__engaged_ = false;
    }
}

impl __optional_destruct_base_string_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __val_: rt::room!(string), __engaged_: false } }
}

impl __optional_destruct_base_Cord_0 {
    #[inline]
    pub unsafe fn ctor_Cord_ref(this: *mut Self, p1: in_place_t, __args: *mut Cord) {
        Cord::ctor(&raw mut (*this).__val_, __args);
        (*this).__engaged_ = true;
    }
}

impl __optional_destruct_base_string_0 {
    #[inline]
    pub unsafe fn ctor_string(this: *mut Self, p1: in_place_t, __args: *mut string) {
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).__val_, __args);
        (*this).__engaged_ = true;
    }
}

impl __optional_destruct_base_Stream_0 {
    #[inline]
    pub unsafe fn reset(this: *mut Self) {
        if (*this).__engaged_ {
            Stream::dtor(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

impl __optional_destruct_base_string_0 {
    #[inline]
    pub unsafe fn __Cr_reset_5d647(this: *mut Self) {
        if (*this).__engaged_ {
            string::dtor(&raw mut (*this).__val_);
            (*this).__engaged_ = false;
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_destruct_base_i32_1 {
    pub __val_: i32,
    pub __engaged_: bool,
}

impl __optional_destruct_base_i32_1 {
    #[inline(always)]
    pub unsafe fn __null_state_(&self) -> *mut i8 { &raw const *self as *mut i8 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_destruct_base_usize_1 {
    pub __val_: usize,
    pub __engaged_: bool,
}

impl __optional_destruct_base_usize_1 {
    #[inline(always)]
    pub unsafe fn __null_state_(&self) -> *mut i8 { &raw const *self as *mut i8 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_destruct_base_SharedMemoryHandle_1 {
    pub __val_: SharedMemoryHandle,
    pub __engaged_: bool,
}

impl __optional_destruct_base_SharedMemoryHandle_1 {
    #[inline(always)]
    pub unsafe fn __null_state_(&self) -> *mut i8 { &raw const *self as *mut i8 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_destruct_base_AddressSpaceReservation_1 {
    pub __val_: AddressSpaceReservation,
    pub __engaged_: bool,
}

impl __optional_destruct_base_AddressSpaceReservation_1 {
    #[inline(always)]
    pub unsafe fn __null_state_(&self) -> *mut i8 { &raw const *self as *mut i8 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_destruct_base_MemoryRegion_1 {
    pub __val_: MemoryRegion,
    pub __engaged_: bool,
}

impl __optional_destruct_base_MemoryRegion_1 {
    #[inline(always)]
    pub unsafe fn __null_state_(&self) -> *mut i8 { &raw const *self as *mut i8 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_destruct_base_MemoryRange_1 {
    pub __val_: OS_MemoryRange,
    pub __engaged_: bool,
}

impl __optional_destruct_base_MemoryRange_1 {
    #[inline(always)]
    pub unsafe fn __null_state_(&self) -> *mut i8 { &raw const *self as *mut i8 }
}

impl __optional_destruct_base_i32_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __val_: 0, __engaged_: false } }
}

impl __optional_destruct_base_usize_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __val_: 0, __engaged_: false } }
}

impl __optional_destruct_base_SharedMemoryHandle_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __val_: rt::room!(SharedMemoryHandle), __engaged_: false } }
}

impl __optional_destruct_base_AddressSpaceReservation_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __val_: rt::room!(AddressSpaceReservation), __engaged_: false } }
}

impl __optional_destruct_base_MemoryRegion_1 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        *(*this).__null_state_() = 0;
        (*this).__engaged_ = false;
    }
}

impl __optional_destruct_base_MemoryRange_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __val_: rt::room!(OS_MemoryRange), __engaged_: false } }
}

impl __optional_destruct_base_i32_1 {
    #[inline]
    pub unsafe fn __Cr_new_i32_ref_in_place_t_i32_ref_132_82ef5(p1: in_place_t, __args: i32) -> Self {
        Self { __val_: __args, __engaged_: true }
    }

    #[inline]
    pub unsafe fn __Cr_new_i32_ref_in_place_t_i32_ref_132_9a24c(p1: in_place_t, __args: i32) -> Self {
        Self { __val_: __args, __engaged_: true }
    }

    #[inline]
    pub unsafe fn new_i32(p1: in_place_t, __args: i32) -> Self { Self { __val_: __args, __engaged_: true } }
}

impl __optional_destruct_base_usize_1 {
    #[inline]
    pub unsafe fn __Cr_new_usize_ref_in_place_t_usize_ref_132_84d99(p1: in_place_t, __args: usize) -> Self {
        Self { __val_: __args, __engaged_: true }
    }

    #[inline]
    pub unsafe fn new_usize(p1: in_place_t, __args: usize) -> Self { Self { __val_: __args, __engaged_: true } }
}

impl __optional_destruct_base_SharedMemoryHandle_1 {
    #[inline]
    pub unsafe fn new_SharedMemoryHandle(p1: in_place_t, __args: SharedMemoryHandle) -> Self {
        Self { __val_: __args, __engaged_: true }
    }
}

impl __optional_destruct_base_AddressSpaceReservation_1 {
    #[inline]
    pub unsafe fn new_AddressSpaceReservation(p1: in_place_t, __args: AddressSpaceReservation) -> Self {
        Self { __val_: __args, __engaged_: true }
    }
}

impl __optional_destruct_base_MemoryRegion_1 {
    #[inline]
    pub unsafe fn ctor_MemoryRegion(this: *mut Self, p1: in_place_t, __args: *mut MemoryRegion) {
        (*this).__val_ = *__args;
        (*this).__engaged_ = true;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_storage_base_Cord {
    pub base: __optional_destruct_base_Cord_0,
}

impl __optional_storage_base_Cord {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: in_place_t, p2: *mut Cord) {
        __optional_destruct_base_Cord_0::ctor_Cord_ref(this as *mut __optional_destruct_base_Cord_0, p1, p2);
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_destruct_base_Cord_0::new() } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_destruct_base_Cord_0::dtor(this as *mut __optional_destruct_base_Cord_0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_storage_base_Stream {
    pub base: __optional_destruct_base_Stream_0,
}

impl __optional_storage_base_Stream {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __optional_destruct_base_Stream_0::ctor(this as *mut __optional_destruct_base_Stream_0);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_destruct_base_Stream_0::dtor(this as *mut __optional_destruct_base_Stream_0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_storage_base_i32 {
    pub base: __optional_destruct_base_i32_1,
}

impl __optional_storage_base_i32 {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_i32_ref_6437a(p1: in_place_t, p2: i32) -> Self {
        Self { base: __optional_destruct_base_i32_1::new_i32(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_i32_ref_8830f(p1: in_place_t, p2: i32) -> Self {
        Self { base: __optional_destruct_base_i32_1::__Cr_new_i32_ref_in_place_t_i32_ref_132_82ef5(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_i32_ref_59117(p1: in_place_t, p2: i32) -> Self {
        Self { base: __optional_destruct_base_i32_1::__Cr_new_i32_ref_in_place_t_i32_ref_132_9a24c(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_destruct_base_i32_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_storage_base_string {
    pub base: __optional_destruct_base_string_0,
}

impl rt::Destroy for __optional_storage_base_string {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_storage_base_string) { __optional_storage_base_string::dtor(this) }
}

impl __optional_storage_base_string {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_string_ref_7b603(this: *mut Self, p1: in_place_t, p2: *mut string) {
        __optional_destruct_base_string_0::ctor_string(this as *mut __optional_destruct_base_string_0, p1, p2);
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_destruct_base_string_0::new() } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_destruct_base_string_0::dtor(this as *mut __optional_destruct_base_string_0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_storage_base_usize {
    pub base: __optional_destruct_base_usize_1,
}

impl __optional_storage_base_usize {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_usize_ref_9fb32(p1: in_place_t, p2: usize) -> Self {
        Self { base: __optional_destruct_base_usize_1::__Cr_new_usize_ref_in_place_t_usize_ref_132_84d99(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_usize_ref_39101(p1: in_place_t, p2: usize) -> Self {
        Self { base: __optional_destruct_base_usize_1::new_usize(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_destruct_base_usize_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_storage_base_SharedMemoryHandle {
    pub base: __optional_destruct_base_SharedMemoryHandle_1,
}

impl __optional_storage_base_SharedMemoryHandle {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: SharedMemoryHandle) -> Self {
        Self { base: __optional_destruct_base_SharedMemoryHandle_1::new_SharedMemoryHandle(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_destruct_base_SharedMemoryHandle_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_storage_base_AddressSpaceReservation {
    pub base: __optional_destruct_base_AddressSpaceReservation_1,
}

impl __optional_storage_base_AddressSpaceReservation {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: AddressSpaceReservation) -> Self {
        Self { base: __optional_destruct_base_AddressSpaceReservation_1::new_AddressSpaceReservation(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_destruct_base_AddressSpaceReservation_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_storage_base_MemoryRegion {
    pub base: __optional_destruct_base_MemoryRegion_1,
}

impl __optional_storage_base_MemoryRegion {
    #[inline]
    pub unsafe fn ctor_in_place_t(this: *mut Self, p1: in_place_t, p2: *mut MemoryRegion) {
        __optional_destruct_base_MemoryRegion_1::ctor_MemoryRegion(
            this as *mut __optional_destruct_base_MemoryRegion_1,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __optional_destruct_base_MemoryRegion_1::ctor(this as *mut __optional_destruct_base_MemoryRegion_1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_storage_base_MemoryRange {
    pub base: __optional_destruct_base_MemoryRange_1,
}

impl __optional_storage_base_MemoryRange {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_destruct_base_MemoryRange_1::new() } }
}

impl __optional_storage_base_Cord {
    #[inline]
    pub unsafe fn has_value(this: *const Self) -> bool { (*this).base.__engaged_ }
}

impl __optional_storage_base_Stream {
    #[inline]
    pub unsafe fn has_value(this: *const Self) -> bool { (*this).base.__engaged_ }
}

impl __optional_storage_base_i32 {
    #[inline]
    pub unsafe fn __Cr_has_value_const_aec2f(self) -> bool { self.base.__engaged_ }
}

impl __optional_storage_base_string {
    #[inline]
    pub unsafe fn __Cr_has_value_const_df46b(this: *const Self) -> bool { (*this).base.__engaged_ }
}

impl __optional_storage_base_usize {
    #[inline]
    pub unsafe fn __Cr_has_value_const_914d6(self) -> bool { self.base.__engaged_ }
}

impl __optional_storage_base_SharedMemoryHandle {
    #[inline]
    pub unsafe fn has_value(self) -> bool { self.base.__engaged_ }
}

impl __optional_storage_base_AddressSpaceReservation {
    #[inline]
    pub unsafe fn has_value(this: *const Self) -> bool { (*this).base.__engaged_ }
}

impl __optional_storage_base_MemoryRegion {
    #[inline]
    pub unsafe fn has_value(this: *const Self) -> bool { (*this).base.__engaged_ }
}

impl __optional_storage_base_MemoryRange {
    #[inline]
    pub unsafe fn has_value(this: *const Self) -> bool { (*this).base.__engaged_ }
}

impl __optional_storage_base_Stream {
    #[inline]
    pub unsafe fn __get(this: *mut Self) -> *mut Stream { &raw mut (*this).base.__val_ }
}

impl __optional_storage_base_i32 {
    #[inline]
    pub unsafe fn __Cr___get_d4122(this: *mut Self) -> *mut i32 { &raw mut (*this).base.__val_ }
}

impl __optional_storage_base_string {
    #[inline]
    pub unsafe fn __Cr___get_c045b(this: *mut Self) -> *mut string { &raw mut (*this).base.__val_ }
}

impl __optional_storage_base_usize {
    #[inline]
    pub unsafe fn __Cr___get_147df(this: *mut Self) -> *mut usize { &raw mut (*this).base.__val_ }
}

impl __optional_storage_base_SharedMemoryHandle {
    #[inline]
    pub unsafe fn __get(this: *mut Self) -> *mut SharedMemoryHandle { &raw mut (*this).base.__val_ }
}

impl __optional_storage_base_AddressSpaceReservation {
    #[inline]
    pub unsafe fn __get(this: *mut Self) -> *mut AddressSpaceReservation { &raw mut (*this).base.__val_ }
}

impl __optional_storage_base_MemoryRegion {
    #[inline]
    pub unsafe fn __get(this: *mut Self) -> *mut MemoryRegion { &raw mut (*this).base.__val_ }
}

impl __optional_storage_base_MemoryRange {
    #[inline]
    pub unsafe fn __get(this: *mut Self) -> *mut OS_MemoryRange { &raw mut (*this).base.__val_ }
}

impl __optional_storage_base_i32 {
    #[inline]
    pub unsafe fn __Cr___get_const_a6d01(this: *const Self) -> *const i32 { &raw const (*this).base.__val_ }
}

impl __optional_storage_base_string {
    #[inline]
    pub unsafe fn __Cr___get_f6ac2(this: *mut Self) -> *mut string { &raw mut (*this).base.__val_ }
}

impl __optional_storage_base_Stream {
    #[inline]
    pub unsafe fn __construct_string_ref(this: *mut Self, __args: *mut string) {
        __construct_at_Stream_string_ref_Stream_ptr(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_string {
    #[inline]
    pub unsafe fn __Cr___construct_string_string_ref_163_52ee5(this: *mut Self, __args: *mut string) {
        __construct_at_string_string_string_ptr(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_MemoryRange {
    #[inline]
    pub unsafe fn __construct_MemoryRange(this: *mut Self, __args: OS_MemoryRange) {
        __construct_at_MemoryRange_8fd0(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_string {
    #[inline]
    pub unsafe fn __assign_from_c67d(this: *mut Self, __opt: *mut __optional_move_assign_base_string_0) {
        if (*this).base.__engaged_ == Self::__Cr_has_value_const_df46b(&raw const (*__opt).base.base.base.base) {
            if (*this).base.__engaged_ {
                string::__Cr_op_assign_string_ref_7549b(
                    &raw mut (*this).base.__val_,
                    Self::__Cr___get_f6ac2(&raw mut (*__opt).base.base.base.base),
                );
            }
        } else if (*this).base.__engaged_ {
            __optional_destruct_base_string_0::__Cr_reset_5d647(this as *mut __optional_destruct_base_string_0);
        } else {
            Self::__Cr___construct_string_string_ref_163_52ee5(
                this,
                Self::__Cr___get_f6ac2(&raw mut (*__opt).base.base.base.base),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_base_i32_1 {
    pub base: __optional_storage_base_i32,
}

impl __optional_copy_base_i32_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_storage_base_i32::new() } }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_i32_ref_1b5a2(p1: in_place_t, p2: i32) -> Self {
        Self { base: __optional_storage_base_i32::__Cr_new_in_place_t_i32_ref_6437a(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_i32_ref_e3815(p1: in_place_t, p2: i32) -> Self {
        Self { base: __optional_storage_base_i32::__Cr_new_in_place_t_i32_ref_59117(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_i32_ref_c80cc(p1: in_place_t, p2: i32) -> Self {
        Self { base: __optional_storage_base_i32::__Cr_new_in_place_t_i32_ref_8830f(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_base_usize_1 {
    pub base: __optional_storage_base_usize,
}

impl __optional_copy_base_usize_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_storage_base_usize::new() } }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_usize_ref_176bc(p1: in_place_t, p2: usize) -> Self {
        Self { base: __optional_storage_base_usize::__Cr_new_in_place_t_usize_ref_9fb32(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_usize_ref_9bd0d(p1: in_place_t, p2: usize) -> Self {
        Self { base: __optional_storage_base_usize::__Cr_new_in_place_t_usize_ref_39101(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_base_SharedMemoryHandle_1 {
    pub base: __optional_storage_base_SharedMemoryHandle,
}

impl __optional_copy_base_SharedMemoryHandle_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_storage_base_SharedMemoryHandle::new() } }

    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: SharedMemoryHandle) -> Self {
        Self { base: __optional_storage_base_SharedMemoryHandle::new_in_place_t(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_base_AddressSpaceReservation_1 {
    pub base: __optional_storage_base_AddressSpaceReservation,
}

impl __optional_copy_base_AddressSpaceReservation_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_storage_base_AddressSpaceReservation::new() } }

    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: AddressSpaceReservation) -> Self {
        Self { base: __optional_storage_base_AddressSpaceReservation::new_in_place_t(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_base_MemoryRegion_1 {
    pub base: __optional_storage_base_MemoryRegion,
}

impl __optional_copy_base_MemoryRegion_1 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __optional_storage_base_MemoryRegion::ctor(this as *mut __optional_storage_base_MemoryRegion);
    }

    #[inline]
    pub unsafe fn ctor_in_place_t(this: *mut Self, p1: in_place_t, p2: *mut MemoryRegion) {
        __optional_storage_base_MemoryRegion::ctor_in_place_t(
            this as *mut __optional_storage_base_MemoryRegion,
            p1,
            p2,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_base_MemoryRange_1 {
    pub base: __optional_storage_base_MemoryRange,
}

impl __optional_copy_base_MemoryRange_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_storage_base_MemoryRange::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_base_Cord_0 {
    pub base: __optional_storage_base_Cord,
}

impl __optional_copy_base_Cord_0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: in_place_t, p2: *mut Cord) {
        __optional_storage_base_Cord::ctor(this as *mut __optional_storage_base_Cord, p1, p2);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_storage_base_Cord::dtor(this as *mut __optional_storage_base_Cord);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_base_Stream_0 {
    pub base: __optional_storage_base_Stream,
}

impl __optional_copy_base_Stream_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_storage_base_Stream::dtor(this as *mut __optional_storage_base_Stream);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_base_string_0 {
    pub base: __optional_storage_base_string,
}

impl rt::Destroy for __optional_copy_base_string_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_copy_base_string_0) { __optional_copy_base_string_0::dtor(this) }
}

impl __optional_copy_base_string_0 {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_string_ref_9e946(this: *mut Self, p1: in_place_t, p2: *mut string) {
        __optional_storage_base_string::__Cr_ctor_in_place_t_string_ref_7b603(
            this as *mut __optional_storage_base_string,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_storage_base_string::dtor(this as *mut __optional_storage_base_string);
    }
}

impl __optional_copy_base_Cord_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_storage_base_Cord::new() } }
}

impl __optional_copy_base_Stream_0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __optional_storage_base_Stream::ctor(this as *mut __optional_storage_base_Stream);
    }
}

impl __optional_copy_base_string_0 {
    #[inline]
    pub unsafe fn __Cr_new_286c5() -> Self { Self { base: __optional_storage_base_string::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_base_i32_1 {
    pub base: __optional_copy_base_i32_1,
}

impl __optional_move_base_i32_1 {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_i32_ref_797c1(p1: in_place_t, p2: i32) -> Self {
        Self { base: __optional_copy_base_i32_1::__Cr_new_in_place_t_i32_ref_e3815(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_i32_ref_1e446(p1: in_place_t, p2: i32) -> Self {
        Self { base: __optional_copy_base_i32_1::__Cr_new_in_place_t_i32_ref_c80cc(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_i32_ref_06c38(p1: in_place_t, p2: i32) -> Self {
        Self { base: __optional_copy_base_i32_1::__Cr_new_in_place_t_i32_ref_1b5a2(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_base_i32_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_base_usize_1 {
    pub base: __optional_copy_base_usize_1,
}

impl __optional_move_base_usize_1 {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_usize_ref_b4df8(p1: in_place_t, p2: usize) -> Self {
        Self { base: __optional_copy_base_usize_1::__Cr_new_in_place_t_usize_ref_176bc(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_usize_ref_3214b(p1: in_place_t, p2: usize) -> Self {
        Self { base: __optional_copy_base_usize_1::__Cr_new_in_place_t_usize_ref_9bd0d(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_base_usize_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_base_SharedMemoryHandle_1 {
    pub base: __optional_copy_base_SharedMemoryHandle_1,
}

impl __optional_move_base_SharedMemoryHandle_1 {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: SharedMemoryHandle) -> Self {
        Self { base: __optional_copy_base_SharedMemoryHandle_1::new_in_place_t(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_base_SharedMemoryHandle_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_base_AddressSpaceReservation_1 {
    pub base: __optional_copy_base_AddressSpaceReservation_1,
}

impl __optional_move_base_AddressSpaceReservation_1 {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: AddressSpaceReservation) -> Self {
        Self { base: __optional_copy_base_AddressSpaceReservation_1::new_in_place_t(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_base_AddressSpaceReservation_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_base_MemoryRegion_1 {
    pub base: __optional_copy_base_MemoryRegion_1,
}

impl __optional_move_base_MemoryRegion_1 {
    #[inline]
    pub unsafe fn ctor_in_place_t(this: *mut Self, p1: in_place_t, p2: *mut MemoryRegion) {
        __optional_copy_base_MemoryRegion_1::ctor_in_place_t(this as *mut __optional_copy_base_MemoryRegion_1, p1, p2);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __optional_copy_base_MemoryRegion_1::ctor(this as *mut __optional_copy_base_MemoryRegion_1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_base_MemoryRange_1 {
    pub base: __optional_copy_base_MemoryRange_1,
}

impl __optional_move_base_MemoryRange_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_base_MemoryRange_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_base_Cord_0 {
    pub base: __optional_copy_base_Cord_0,
}

impl __optional_move_base_Cord_0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: in_place_t, p2: *mut Cord) {
        __optional_copy_base_Cord_0::ctor(this as *mut __optional_copy_base_Cord_0, p1, p2);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __optional_copy_base_Cord_0::dtor(this as *mut __optional_copy_base_Cord_0); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_base_Stream_0 {
    pub base: __optional_copy_base_Stream_0,
}

impl __optional_move_base_Stream_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_copy_base_Stream_0::dtor(this as *mut __optional_copy_base_Stream_0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_base_string_0 {
    pub base: __optional_copy_base_string_0,
}

impl rt::Destroy for __optional_move_base_string_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_move_base_string_0) { __optional_move_base_string_0::dtor(this) }
}

impl __optional_move_base_string_0 {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_string_ref_1ccd2(this: *mut Self, p1: in_place_t, p2: *mut string) {
        __optional_copy_base_string_0::__Cr_ctor_in_place_t_string_ref_9e946(
            this as *mut __optional_copy_base_string_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_copy_base_string_0::dtor(this as *mut __optional_copy_base_string_0);
    }
}

impl __optional_move_base_Cord_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_base_Cord_0::new() } }
}

impl __optional_move_base_Stream_0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __optional_copy_base_Stream_0::ctor(this as *mut __optional_copy_base_Stream_0);
    }
}

impl __optional_move_base_string_0 {
    #[inline]
    pub unsafe fn __Cr_new_a0684() -> Self { Self { base: __optional_copy_base_string_0::__Cr_new_286c5() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_assign_base_i32_1 {
    pub base: __optional_move_base_i32_1,
}

impl __optional_copy_assign_base_i32_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_base_i32_1::new() } }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_i32_ref_e73cf(p1: in_place_t, p2: i32) -> Self {
        Self { base: __optional_move_base_i32_1::__Cr_new_in_place_t_i32_ref_1e446(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_i32_ref_4f0f0(p1: in_place_t, p2: i32) -> Self {
        Self { base: __optional_move_base_i32_1::__Cr_new_in_place_t_i32_ref_797c1(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_i32_ref_34fcf(p1: in_place_t, p2: i32) -> Self {
        Self { base: __optional_move_base_i32_1::__Cr_new_in_place_t_i32_ref_06c38(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_assign_base_usize_1 {
    pub base: __optional_move_base_usize_1,
}

impl __optional_copy_assign_base_usize_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_base_usize_1::new() } }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_usize_ref_36640(p1: in_place_t, p2: usize) -> Self {
        Self { base: __optional_move_base_usize_1::__Cr_new_in_place_t_usize_ref_3214b(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_usize_ref_38c92(p1: in_place_t, p2: usize) -> Self {
        Self { base: __optional_move_base_usize_1::__Cr_new_in_place_t_usize_ref_b4df8(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_assign_base_SharedMemoryHandle_1 {
    pub base: __optional_move_base_SharedMemoryHandle_1,
}

impl __optional_copy_assign_base_SharedMemoryHandle_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_base_SharedMemoryHandle_1::new() } }

    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: SharedMemoryHandle) -> Self {
        Self { base: __optional_move_base_SharedMemoryHandle_1::new_in_place_t(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_assign_base_AddressSpaceReservation_1 {
    pub base: __optional_move_base_AddressSpaceReservation_1,
}

impl __optional_copy_assign_base_AddressSpaceReservation_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_base_AddressSpaceReservation_1::new() } }

    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: AddressSpaceReservation) -> Self {
        Self { base: __optional_move_base_AddressSpaceReservation_1::new_in_place_t(p1, p2) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_assign_base_MemoryRegion_1 {
    pub base: __optional_move_base_MemoryRegion_1,
}

impl __optional_copy_assign_base_MemoryRegion_1 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __optional_move_base_MemoryRegion_1::ctor(this as *mut __optional_move_base_MemoryRegion_1);
    }

    #[inline]
    pub unsafe fn ctor_in_place_t(this: *mut Self, p1: in_place_t, p2: *mut MemoryRegion) {
        __optional_move_base_MemoryRegion_1::ctor_in_place_t(this as *mut __optional_move_base_MemoryRegion_1, p1, p2);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_assign_base_MemoryRange_1 {
    pub base: __optional_move_base_MemoryRange_1,
}

impl __optional_copy_assign_base_MemoryRange_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_base_MemoryRange_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_assign_base_Cord_0 {
    pub base: __optional_move_base_Cord_0,
}

impl __optional_copy_assign_base_Cord_0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: in_place_t, p2: *mut Cord) {
        __optional_move_base_Cord_0::ctor(this as *mut __optional_move_base_Cord_0, p1, p2);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __optional_move_base_Cord_0::dtor(this as *mut __optional_move_base_Cord_0); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_assign_base_Stream_0 {
    pub base: __optional_move_base_Stream_0,
}

impl __optional_copy_assign_base_Stream_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_move_base_Stream_0::dtor(this as *mut __optional_move_base_Stream_0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_copy_assign_base_string_0 {
    pub base: __optional_move_base_string_0,
}

impl rt::Destroy for __optional_copy_assign_base_string_0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __optional_copy_assign_base_string_0) {
        __optional_copy_assign_base_string_0::dtor(this)
    }
}

impl __optional_copy_assign_base_string_0 {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_string_ref_11960(this: *mut Self, p1: in_place_t, p2: *mut string) {
        __optional_move_base_string_0::__Cr_ctor_in_place_t_string_ref_1ccd2(
            this as *mut __optional_move_base_string_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_move_base_string_0::dtor(this as *mut __optional_move_base_string_0);
    }
}

impl __optional_copy_assign_base_Cord_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_base_Cord_0::new() } }
}

impl __optional_copy_assign_base_Stream_0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __optional_move_base_Stream_0::ctor(this as *mut __optional_move_base_Stream_0);
    }
}

impl __optional_copy_assign_base_string_0 {
    #[inline]
    pub unsafe fn __Cr_new_68d81() -> Self { Self { base: __optional_move_base_string_0::__Cr_new_a0684() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_assign_base_i32_1 {
    pub base: __optional_copy_assign_base_i32_1,
}

impl __optional_move_assign_base_i32_1 {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_i32_ref_551e3(p1: in_place_t, p2: i32) -> Self {
        Self { base: __optional_copy_assign_base_i32_1::__Cr_new_in_place_t_i32_ref_4f0f0(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_i32_ref_07136(p1: in_place_t, p2: i32) -> Self {
        Self { base: __optional_copy_assign_base_i32_1::__Cr_new_in_place_t_i32_ref_e73cf(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_i32_ref_67a95(p1: in_place_t, p2: i32) -> Self {
        Self { base: __optional_copy_assign_base_i32_1::__Cr_new_in_place_t_i32_ref_34fcf(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_assign_base_i32_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_assign_base_usize_1 {
    pub base: __optional_copy_assign_base_usize_1,
}

impl __optional_move_assign_base_usize_1 {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_usize_ref_ab233(p1: in_place_t, p2: usize) -> Self {
        Self { base: __optional_copy_assign_base_usize_1::__Cr_new_in_place_t_usize_ref_38c92(p1, p2) }
    }

    #[inline]
    pub unsafe fn __Cr_new_in_place_t_usize_ref_7b41b(p1: in_place_t, p2: usize) -> Self {
        Self { base: __optional_copy_assign_base_usize_1::__Cr_new_in_place_t_usize_ref_36640(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_assign_base_usize_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_assign_base_SharedMemoryHandle_1 {
    pub base: __optional_copy_assign_base_SharedMemoryHandle_1,
}

impl __optional_move_assign_base_SharedMemoryHandle_1 {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: SharedMemoryHandle) -> Self {
        Self { base: __optional_copy_assign_base_SharedMemoryHandle_1::new_in_place_t(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_assign_base_SharedMemoryHandle_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_assign_base_AddressSpaceReservation_1 {
    pub base: __optional_copy_assign_base_AddressSpaceReservation_1,
}

impl __optional_move_assign_base_AddressSpaceReservation_1 {
    #[inline]
    pub unsafe fn new_in_place_t(p1: in_place_t, p2: AddressSpaceReservation) -> Self {
        Self { base: __optional_copy_assign_base_AddressSpaceReservation_1::new_in_place_t(p1, p2) }
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_assign_base_AddressSpaceReservation_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_assign_base_MemoryRegion_1 {
    pub base: __optional_copy_assign_base_MemoryRegion_1,
}

impl __optional_move_assign_base_MemoryRegion_1 {
    #[inline]
    pub unsafe fn ctor_in_place_t(this: *mut Self, p1: in_place_t, p2: *mut MemoryRegion) {
        __optional_copy_assign_base_MemoryRegion_1::ctor_in_place_t(
            this as *mut __optional_copy_assign_base_MemoryRegion_1,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __optional_copy_assign_base_MemoryRegion_1::ctor(this as *mut __optional_copy_assign_base_MemoryRegion_1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_assign_base_MemoryRange_1 {
    pub base: __optional_copy_assign_base_MemoryRange_1,
}

impl __optional_move_assign_base_MemoryRange_1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_assign_base_MemoryRange_1::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_assign_base_Cord_0 {
    pub base: __optional_copy_assign_base_Cord_0,
}

impl __optional_move_assign_base_Cord_0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: in_place_t, p2: *mut Cord) {
        __optional_copy_assign_base_Cord_0::ctor(this as *mut __optional_copy_assign_base_Cord_0, p1, p2);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_copy_assign_base_Cord_0::dtor(this as *mut __optional_copy_assign_base_Cord_0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_assign_base_Stream_0 {
    pub base: __optional_copy_assign_base_Stream_0,
}

impl __optional_move_assign_base_Stream_0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_copy_assign_base_Stream_0::dtor(this as *mut __optional_copy_assign_base_Stream_0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __optional_move_assign_base_string_0 {
    pub base: __optional_copy_assign_base_string_0,
}

impl __optional_move_assign_base_string_0 {
    #[inline]
    pub unsafe fn __Cr_ctor_in_place_t_string_ref_0e1ad(this: *mut Self, p1: in_place_t, p2: *mut string) {
        __optional_copy_assign_base_string_0::__Cr_ctor_in_place_t_string_ref_11960(
            this as *mut __optional_copy_assign_base_string_0,
            p1,
            p2,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_copy_assign_base_string_0::dtor(this as *mut __optional_copy_assign_base_string_0);
    }
}

impl __optional_move_assign_base_Cord_0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_copy_assign_base_Cord_0::new() } }
}

impl __optional_move_assign_base_Stream_0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __optional_copy_assign_base_Stream_0::ctor(this as *mut __optional_copy_assign_base_Stream_0);
    }
}

impl __optional_move_assign_base_string_0 {
    #[inline]
    pub unsafe fn __Cr_new_03f59() -> Self { Self { base: __optional_copy_assign_base_string_0::__Cr_new_68d81() } }

    #[inline]
    pub unsafe fn __Cr_op_assign___optional_move_assign_base_string_0_ref_657db(
        this: *mut Self,
        __opt: *mut Self,
    ) -> *mut Self {
        __optional_storage_base_string::__assign_from_c67d(&raw mut (*this).base.base.base.base, __opt);
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct optional_Cord {
    pub base: __optional_move_assign_base_Cord_0,
}

impl rt::Destroy for optional_Cord {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_Cord) { optional_Cord::dtor(this) }
}

impl optional_Cord {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_move_assign_base_Cord_0::dtor(this as *mut __optional_move_assign_base_Cord_0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct optional_Stream {
    pub base: __optional_move_assign_base_Stream_0,
}

impl optional_Stream {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_move_assign_base_Stream_0::dtor(this as *mut __optional_move_assign_base_Stream_0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct optional_i32 {
    pub base: __optional_move_assign_base_i32_1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct optional_string {
    pub base: __optional_move_assign_base_string_0,
}

impl rt::Destroy for optional_string {
    #[inline(always)]
    unsafe fn destroy(this: *mut optional_string) { optional_string::dtor(this) }
}

impl optional_string {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __optional_move_assign_base_string_0::dtor(this as *mut __optional_move_assign_base_string_0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct optional_usize {
    pub base: __optional_move_assign_base_usize_1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlatformSharedMemoryHandle {
    pub base: __optional_move_assign_base_SharedMemoryHandle_1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct optional_AddressSpaceReservation {
    pub base: __optional_move_assign_base_AddressSpaceReservation_1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct optional_MemoryRegion {
    pub base: __optional_move_assign_base_MemoryRegion_1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct optional_MemoryRange {
    pub base: __optional_move_assign_base_MemoryRange_1,
}

impl optional_Stream {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __optional_move_assign_base_Stream_0::ctor(this as *mut __optional_move_assign_base_Stream_0);
    }
}

impl optional_string {
    #[inline]
    pub unsafe fn __Cr_new_8fc27() -> Self { Self { base: __optional_move_assign_base_string_0::__Cr_new_03f59() } }
}

impl optional_AddressSpaceReservation {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_assign_base_AddressSpaceReservation_1::new() } }
}

impl optional_MemoryRange {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __optional_move_assign_base_MemoryRange_1::new() } }
}

impl optional_Cord {
    #[inline]
    pub unsafe fn new(p1: nullopt_t) -> Self { Self { base: __optional_move_assign_base_Cord_0::new() } }
}

impl optional_i32 {
    #[inline]
    pub unsafe fn __Cr_new_nullopt_t_c84d6(p1: nullopt_t) -> Self {
        Self { base: __optional_move_assign_base_i32_1::new() }
    }
}

impl optional_usize {
    #[inline]
    pub unsafe fn __Cr_new_nullopt_t_5a8fc(p1: nullopt_t) -> Self {
        Self { base: __optional_move_assign_base_usize_1::new() }
    }
}

impl PlatformSharedMemoryHandle {
    #[inline]
    pub unsafe fn new(p1: nullopt_t) -> Self { Self { base: __optional_move_assign_base_SharedMemoryHandle_1::new() } }
}

impl optional_MemoryRegion {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: nullopt_t) {
        __optional_move_assign_base_MemoryRegion_1::ctor(this as *mut __optional_move_assign_base_MemoryRegion_1);
    }
}

impl optional_Cord {
    #[inline]
    pub unsafe fn ctor_Cord_ref_0(this: *mut Self, __v: *mut Cord) {
        __optional_move_assign_base_Cord_0::ctor(this as *mut __optional_move_assign_base_Cord_0, in_place, __v);
    }
}

impl optional_usize {
    #[inline]
    pub unsafe fn __Cr_new_usize_0_usize_ref_389_5c79b(__v: usize) -> Self {
        Self { base: __optional_move_assign_base_usize_1::__Cr_new_in_place_t_usize_ref_7b41b(in_place, __v) }
    }
}

impl PlatformSharedMemoryHandle {
    #[inline]
    pub unsafe fn new_SharedMemoryHandle_0(__v: SharedMemoryHandle) -> Self {
        Self { base: __optional_move_assign_base_SharedMemoryHandle_1::new_in_place_t(in_place, __v) }
    }
}

impl optional_AddressSpaceReservation {
    #[inline]
    pub unsafe fn new_AddressSpaceReservation_0(__v: AddressSpaceReservation) -> Self {
        Self { base: __optional_move_assign_base_AddressSpaceReservation_1::new_in_place_t(in_place, __v) }
    }
}

impl optional_MemoryRegion {
    #[inline]
    pub unsafe fn ctor_MemoryRegion_0(this: *mut Self, __v: *mut MemoryRegion) {
        __optional_move_assign_base_MemoryRegion_1::ctor_in_place_t(
            this as *mut __optional_move_assign_base_MemoryRegion_1,
            in_place,
            __v,
        );
    }
}

impl optional_string {
    #[inline]
    pub unsafe fn __Cr_op_assign_optional_string_ref_da719(this: *mut Self, p1: *mut Self) -> *mut Self {
        __optional_move_assign_base_string_0::__Cr_op_assign___optional_move_assign_base_string_0_ref_657db(
            this as *mut __optional_move_assign_base_string_0,
            p1 as *mut __optional_move_assign_base_string_0,
        );
        this
    }
}

impl optional_MemoryRange {
    // LWG2756
    #[inline]
    pub unsafe fn op_assign_MemoryRange_0(this: *mut Self, __v: OS_MemoryRange) -> *mut Self {
        if __optional_storage_base_MemoryRange::has_value(&raw const (*this).base.base.base.base.base) {
            *__optional_storage_base_MemoryRange::__get(&raw mut (*this).base.base.base.base.base) = __v;
        } else {
            __optional_storage_base_MemoryRange::__construct_MemoryRange(
                &raw mut (*this).base.base.base.base.base,
                __v,
            );
        }
        this
    }
}

impl optional_Stream {
    #[inline]
    pub unsafe fn emplace_string_ref_0(this: *mut Self, __args: *mut string) -> *mut Stream {
        __optional_destruct_base_Stream_0::reset(this as *mut __optional_destruct_base_Stream_0);
        __optional_storage_base_Stream::__construct_string_ref(this as *mut __optional_storage_base_Stream, __args);
        __optional_storage_base_Stream::__get(this as *mut __optional_storage_base_Stream)
    }
}

impl optional_i32 {
    // [optional.observe]
    #[inline]
    pub unsafe fn __Cr_op_deref_const_d203b(this: *const Self) -> *const i32 {
        rt::check!((*this).base.base.base.base.base.__Cr_has_value_const_aec2f(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:499: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base_i32::__Cr___get_const_a6d01(&raw const (*this).base.base.base.base.base)
    }

    #[inline]
    pub unsafe fn __Cr_op_deref_ddeea(this: *mut Self) -> *mut i32 {
        rt::check!((*this).base.base.base.base.base.__Cr_has_value_const_aec2f(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:504: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base_i32::__Cr___get_d4122(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional_string {
    #[inline]
    pub unsafe fn __Cr_op_deref_925f3(this: *mut Self) -> *mut string {
        rt::check!(__optional_storage_base_string::__Cr_has_value_const_df46b(&raw const (*this).base.base.base.base.base), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:504: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base_string::__Cr___get_c045b(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional_AddressSpaceReservation {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut AddressSpaceReservation {
        rt::check!(__optional_storage_base_AddressSpaceReservation::has_value(&raw const (*this).base.base.base.base.base), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:504: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base_AddressSpaceReservation::__get(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional_MemoryRegion {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut MemoryRegion {
        rt::check!(__optional_storage_base_MemoryRegion::has_value(this as *const __optional_storage_base_MemoryRegion), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:504: libc++ Hardening assertion this->has_value() failed: optional operator* called on a disengaged value\n".as_ptr()));
        __optional_storage_base_MemoryRegion::__get(this as *mut __optional_storage_base_MemoryRegion)
    }
}

impl PlatformSharedMemoryHandle {
    #[inline]
    pub unsafe fn op_arrow(this: *mut Self) -> *mut SharedMemoryHandle {
        rt::check!((*this).base.base.base.base.base.has_value(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:523: libc++ Hardening assertion this->has_value() failed: optional operator-> called on a disengaged value\n".as_ptr()));
        __optional_storage_base_SharedMemoryHandle::__get(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional_MemoryRegion {
    #[inline]
    pub unsafe fn op_arrow(this: *mut Self) -> *mut MemoryRegion {
        rt::check!(__optional_storage_base_MemoryRegion::has_value(this as *const __optional_storage_base_MemoryRegion), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"optional.h:523: libc++ Hardening assertion this->has_value() failed: optional operator-> called on a disengaged value\n".as_ptr()));
        __optional_storage_base_MemoryRegion::__get(this as *mut __optional_storage_base_MemoryRegion)
    }
}

impl optional_usize {
    #[inline]
    pub unsafe fn value(this: *mut Self) -> *mut usize {
        if !(*this).base.base.base.base.base.__Cr_has_value_const_914d6() {
            __Cr___throw_bad_optional_access_57131();
        }
        __optional_storage_base_usize::__Cr___get_147df(&raw mut (*this).base.base.base.base.base)
    }
}

impl optional_i32 {
    #[inline]
    pub unsafe fn __Cr_to_bool_const_7d003(self) -> bool { self.base.base.base.base.base.__Cr_has_value_const_aec2f() }
}

impl optional_MemoryRegion {
    #[inline]
    pub unsafe fn to_bool(this: *const Self) -> bool {
        __optional_storage_base_MemoryRegion::has_value(this as *const __optional_storage_base_MemoryRegion)
    }
}
