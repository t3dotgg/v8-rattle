// Copyright 2018 The RE2 Authors.  All Rights Reserved.
// Use of this source code is governed by a BSD-style
// license that can be found in the LICENSE file.
//
// From third_party/re2/src/re2/pod_array.h

use crate::lib::__memory::allocator::allocator_usize;
use crate::src::copies::lib::__memory::allocator::{
    __Cr_allocator_u16_52d2b, allocator_const_i8_ptr, allocator_i32, allocator_u8,
};
use crate::test_::unittests::copies::lib::__memory::allocator::{
    __Cr_allocator_IndexValue_31d6c, __Cr_allocator_IndexValue_47070, allocator_AddState, allocator_Inst,
    allocator_Job, allocator_Regexp_ptr,
};
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_IndexValue_array_Deleter_00f84, __Cr_unique_ptr_IndexValue_array_Deleter_3b579,
    unique_ptr_AddState_array_Deleter, unique_ptr_Inst_array_Deleter, unique_ptr_Job_array_Deleter,
    unique_ptr_Regexp_ptr_array_Deleter, unique_ptr_i32_array_Deleter, unique_ptr_i8_ptr_array_Deleter,
    unique_ptr_u16_array_Deleter, unique_ptr_u8_array_Deleter, unique_ptr_usize_array_Deleter,
};
use crate::third_party::re2::src::re2::bitstate::Job;
use crate::third_party::re2::src::re2::nfa::NFA_AddState;
use crate::third_party::re2::src::re2::prog::Prog_Inst;
use crate::third_party::re2::src::re2::regexp::Regexp;
use crate::third_party::re2::src::re2::sparse_array::{SparseArray_Thread_ptr_IndexValue, SparseArray_i32_IndexValue};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PODArray_const_i8_ptr {
    pub ptr_: unique_ptr_i8_ptr_array_Deleter,
}

impl rt::Destroy for PODArray_const_i8_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut PODArray_const_i8_ptr) { PODArray_const_i8_ptr::dtor(this) }
}

impl PODArray_const_i8_ptr {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        unique_ptr_i8_ptr_array_Deleter::op_assign(&raw mut (*this).ptr_, &raw mut (*p1).ptr_);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_i8_ptr_array_Deleter::dtor(&raw mut (*this).ptr_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PODArray_i32 {
    pub ptr_: unique_ptr_i32_array_Deleter,
}

impl rt::Destroy for PODArray_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut PODArray_i32) { PODArray_i32::dtor(this) }
}

impl PODArray_i32 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        unique_ptr_i32_array_Deleter::op_assign(&raw mut (*this).ptr_, &raw mut (*p1).ptr_);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_i32_array_Deleter::dtor(&raw mut (*this).ptr_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PODArray_Job {
    pub ptr_: unique_ptr_Job_array_Deleter,
}

impl rt::Destroy for PODArray_Job {
    #[inline(always)]
    unsafe fn destroy(this: *mut PODArray_Job) { PODArray_Job::dtor(this) }
}

impl PODArray_Job {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        unique_ptr_Job_array_Deleter::op_assign(&raw mut (*this).ptr_, &raw mut (*p1).ptr_);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_Job_array_Deleter::dtor(&raw mut (*this).ptr_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PODArray_AddState {
    pub ptr_: unique_ptr_AddState_array_Deleter,
}

impl rt::Destroy for PODArray_AddState {
    #[inline(always)]
    unsafe fn destroy(this: *mut PODArray_AddState) { PODArray_AddState::dtor(this) }
}

impl PODArray_AddState {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        unique_ptr_AddState_array_Deleter::op_assign(&raw mut (*this).ptr_, &raw mut (*p1).ptr_);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_AddState_array_Deleter::dtor(&raw mut (*this).ptr_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PODArray_Inst {
    pub ptr_: unique_ptr_Inst_array_Deleter,
}

impl rt::Destroy for PODArray_Inst {
    #[inline(always)]
    unsafe fn destroy(this: *mut PODArray_Inst) { PODArray_Inst::dtor(this) }
}

impl PODArray_Inst {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        unique_ptr_Inst_array_Deleter::op_assign(&raw mut (*this).ptr_, &raw mut (*p1).ptr_);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_Inst_array_Deleter::dtor(&raw mut (*this).ptr_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PODArray_Regexp_ptr {
    pub ptr_: unique_ptr_Regexp_ptr_array_Deleter,
}

impl rt::Destroy for PODArray_Regexp_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut PODArray_Regexp_ptr) { PODArray_Regexp_ptr::dtor(this) }
}

impl PODArray_Regexp_ptr {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        unique_ptr_Regexp_ptr_array_Deleter::op_assign(&raw mut (*this).ptr_, &raw mut (*p1).ptr_);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_Regexp_ptr_array_Deleter::dtor(&raw mut (*this).ptr_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct re2_PODArray_IndexValue_e1ce3 {
    pub ptr_: __Cr_unique_ptr_IndexValue_array_Deleter_00f84,
}

impl re2_PODArray_IndexValue_e1ce3 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_unique_ptr_IndexValue_array_Deleter_00f84::dtor(&raw mut (*this).ptr_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct re2_PODArray_IndexValue_60bcf {
    pub ptr_: __Cr_unique_ptr_IndexValue_array_Deleter_3b579,
}

impl rt::Destroy for re2_PODArray_IndexValue_60bcf {
    #[inline(always)]
    unsafe fn destroy(this: *mut re2_PODArray_IndexValue_60bcf) { re2_PODArray_IndexValue_60bcf::dtor(this) }
}

impl re2_PODArray_IndexValue_60bcf {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        __Cr_unique_ptr_IndexValue_array_Deleter_3b579::op_assign(&raw mut (*this).ptr_, &raw mut (*p1).ptr_);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_unique_ptr_IndexValue_array_Deleter_3b579::dtor(&raw mut (*this).ptr_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PODArray_u8 {
    pub ptr_: unique_ptr_u8_array_Deleter,
}

impl rt::Destroy for PODArray_u8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut PODArray_u8) { PODArray_u8::dtor(this) }
}

impl PODArray_u8 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        unique_ptr_u8_array_Deleter::op_assign(&raw mut (*this).ptr_, &raw mut (*p1).ptr_);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_u8_array_Deleter::dtor(&raw mut (*this).ptr_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PODArray_usize {
    pub ptr_: unique_ptr_usize_array_Deleter,
}

impl rt::Destroy for PODArray_usize {
    #[inline(always)]
    unsafe fn destroy(this: *mut PODArray_usize) { PODArray_usize::dtor(this) }
}

impl PODArray_usize {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        unique_ptr_usize_array_Deleter::op_assign(&raw mut (*this).ptr_, &raw mut (*p1).ptr_);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_usize_array_Deleter::dtor(&raw mut (*this).ptr_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PODArray_u16 {
    pub ptr_: unique_ptr_u16_array_Deleter,
}

impl rt::Destroy for PODArray_u16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut PODArray_u16) { PODArray_u16::dtor(this) }
}

impl PODArray_u16 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        unique_ptr_u16_array_Deleter::op_assign(&raw mut (*this).ptr_, &raw mut (*p1).ptr_);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_u16_array_Deleter::dtor(&raw mut (*this).ptr_); }
}

impl PODArray_const_i8_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { ptr_: unique_ptr_i8_ptr_array_Deleter::new_Deleter_0() } }
}

impl PODArray_i32 {
    #[inline]
    pub unsafe fn new() -> Self { Self { ptr_: unique_ptr_i32_array_Deleter::new_Deleter_0() } }
}

impl PODArray_Job {
    #[inline]
    pub unsafe fn new() -> Self { Self { ptr_: unique_ptr_Job_array_Deleter::new_Deleter_0() } }
}

impl PODArray_AddState {
    #[inline]
    pub unsafe fn new() -> Self { Self { ptr_: unique_ptr_AddState_array_Deleter::new_Deleter_0() } }
}

impl PODArray_Inst {
    #[inline]
    pub unsafe fn new() -> Self { Self { ptr_: unique_ptr_Inst_array_Deleter::new_Deleter_0() } }
}

impl PODArray_Regexp_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { ptr_: unique_ptr_Regexp_ptr_array_Deleter::new_Deleter_0() } }
}

impl re2_PODArray_IndexValue_60bcf {
    #[inline]
    pub unsafe fn new() -> Self { Self { ptr_: __Cr_unique_ptr_IndexValue_array_Deleter_3b579::new_Deleter_0() } }
}

impl PODArray_u8 {
    #[inline]
    pub unsafe fn new() -> Self { Self { ptr_: unique_ptr_u8_array_Deleter::new_Deleter_0() } }
}

impl PODArray_usize {
    #[inline]
    pub unsafe fn new() -> Self { Self { ptr_: unique_ptr_usize_array_Deleter::new_Deleter_0() } }
}

impl PODArray_u16 {
    #[inline]
    pub unsafe fn new() -> Self { Self { ptr_: unique_ptr_u16_array_Deleter::new_Deleter_0() } }
}

impl PODArray_const_i8_ptr {
    #[inline]
    pub unsafe fn new_i32(len: i32) -> Self {
        Self {
            ptr_: unique_ptr_i8_ptr_array_Deleter::new_i8_ptr_ptr_Deleter_0_0(
                allocator_const_i8_ptr::allocate(&mut rt::zeroed!(allocator_const_i8_ptr), len as usize),
                PODArray_const_i8_ptr_Deleter::new_i32(len),
            ),
        }
    }
}

impl PODArray_i32 {
    #[inline]
    pub unsafe fn new_i32(len: i32) -> Self {
        Self {
            ptr_: unique_ptr_i32_array_Deleter::new_i32_ptr_Deleter_0_0(
                allocator_i32::allocate(&mut rt::zeroed!(allocator_i32), len as usize),
                PODArray_i32_Deleter::new_i32(len),
            ),
        }
    }
}

impl PODArray_Job {
    #[inline]
    pub unsafe fn new_i32(len: i32) -> Self {
        Self {
            ptr_: unique_ptr_Job_array_Deleter::new_Job_ptr_Deleter_0_0(
                allocator_Job::allocate(&mut rt::zeroed!(allocator_Job), len as usize),
                PODArray_Job_Deleter::new_i32(len),
            ),
        }
    }
}

impl PODArray_AddState {
    #[inline]
    pub unsafe fn new_i32(len: i32) -> Self {
        Self {
            ptr_: unique_ptr_AddState_array_Deleter::new_AddState_ptr_Deleter_0_0(
                allocator_AddState::allocate(&mut rt::zeroed!(allocator_AddState), len as usize),
                PODArray_AddState_Deleter::new_i32(len),
            ),
        }
    }
}

impl PODArray_Inst {
    #[inline]
    pub unsafe fn new_i32(len: i32) -> Self {
        Self {
            ptr_: unique_ptr_Inst_array_Deleter::new_Inst_ptr_Deleter_0_0(
                allocator_Inst::allocate(&mut rt::zeroed!(allocator_Inst), len as usize),
                PODArray_Inst_Deleter::new_i32(len),
            ),
        }
    }
}

impl PODArray_Regexp_ptr {
    #[inline]
    pub unsafe fn new_i32(len: i32) -> Self {
        Self {
            ptr_: unique_ptr_Regexp_ptr_array_Deleter::new_Regexp_ptr_ptr_Deleter_0_0(
                allocator_Regexp_ptr::allocate(&mut rt::zeroed!(allocator_Regexp_ptr), len as usize),
                PODArray_Regexp_ptr_Deleter::new_i32(len),
            ),
        }
    }
}

impl re2_PODArray_IndexValue_e1ce3 {
    #[inline]
    pub unsafe fn new(len: i32) -> Self {
        Self {
            ptr_: __Cr_unique_ptr_IndexValue_array_Deleter_00f84::new_IndexValue_ptr_Deleter_0_0(
                __Cr_allocator_IndexValue_31d6c::allocate(
                    &mut rt::zeroed!(__Cr_allocator_IndexValue_31d6c),
                    len as usize,
                ),
                re2_PODArray_IndexValue_Deleter_af114::new(len),
            ),
        }
    }
}

impl re2_PODArray_IndexValue_60bcf {
    #[inline]
    pub unsafe fn new_i32(len: i32) -> Self {
        Self {
            ptr_: __Cr_unique_ptr_IndexValue_array_Deleter_3b579::new_IndexValue_ptr_Deleter_0_0(
                __Cr_allocator_IndexValue_47070::allocate(
                    &mut rt::zeroed!(__Cr_allocator_IndexValue_47070),
                    len as usize,
                ),
                re2_PODArray_IndexValue_Deleter_0693f::new_i32(len),
            ),
        }
    }
}

impl PODArray_u8 {
    #[inline]
    pub unsafe fn new_i32(len: i32) -> Self {
        Self {
            ptr_: unique_ptr_u8_array_Deleter::new_u8_ptr_Deleter_0_0(
                allocator_u8::allocate(&mut rt::zeroed!(allocator_u8), len as usize),
                PODArray_u8_Deleter::new_i32(len),
            ),
        }
    }
}

impl PODArray_usize {
    #[inline]
    pub unsafe fn new_i32(len: i32) -> Self {
        Self {
            ptr_: unique_ptr_usize_array_Deleter::new_usize_ptr_Deleter_0_0(
                allocator_usize::__Cr_allocate_usize_2e870(&mut rt::zeroed!(allocator_usize), len as usize),
                PODArray_usize_Deleter::new_i32(len),
            ),
        }
    }
}

impl PODArray_u16 {
    #[inline]
    pub unsafe fn new_i32(len: i32) -> Self {
        Self {
            ptr_: unique_ptr_u16_array_Deleter::new_u16_ptr_Deleter_0_0(
                __Cr_allocator_u16_52d2b::allocate(&mut rt::zeroed!(__Cr_allocator_u16_52d2b), len as usize),
                PODArray_u16_Deleter::new_i32(len),
            ),
        }
    }
}

impl PODArray_const_i8_ptr {
    #[inline]
    pub unsafe fn data(self) -> *mut *const i8 { self.ptr_.get() }
}

impl PODArray_i32 {
    #[inline]
    pub unsafe fn data(self) -> *mut i32 { self.ptr_.get() }
}

impl PODArray_Job {
    #[inline]
    pub unsafe fn data(self) -> *mut Job { self.ptr_.get() }
}

impl PODArray_AddState {
    #[inline]
    pub unsafe fn data(self) -> *mut NFA_AddState { self.ptr_.get() }
}

impl PODArray_Inst {
    #[inline]
    pub unsafe fn data(self) -> *mut Prog_Inst { self.ptr_.get() }
}

impl PODArray_Regexp_ptr {
    #[inline]
    pub unsafe fn data(self) -> *mut *mut Regexp { self.ptr_.get() }
}

impl re2_PODArray_IndexValue_e1ce3 {
    #[inline]
    pub unsafe fn data(self) -> *mut SparseArray_i32_IndexValue { self.ptr_.get() }
}

impl re2_PODArray_IndexValue_60bcf {
    #[inline]
    pub unsafe fn data(self) -> *mut SparseArray_Thread_ptr_IndexValue { self.ptr_.get() }
}

impl PODArray_u8 {
    #[inline]
    pub unsafe fn data(self) -> *mut u8 { self.ptr_.get() }
}

impl PODArray_usize {
    #[inline]
    pub unsafe fn data(self) -> *mut usize { self.ptr_.get() }
}

impl PODArray_u16 {
    #[inline]
    pub unsafe fn data(self) -> *mut u16 { self.ptr_.get() }
}

impl PODArray_const_i8_ptr {
    #[inline]
    pub unsafe fn size(this: *const Self) -> i32 {
        (*unique_ptr_i8_ptr_array_Deleter::get_deleter_const(&raw const (*this).ptr_)).len_
    }
}

impl PODArray_i32 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> i32 {
        (*unique_ptr_i32_array_Deleter::get_deleter_const(&raw const (*this).ptr_)).len_
    }
}

impl PODArray_Job {
    #[inline]
    pub unsafe fn size(this: *const Self) -> i32 {
        (*unique_ptr_Job_array_Deleter::get_deleter_const(&raw const (*this).ptr_)).len_
    }
}

impl PODArray_Inst {
    #[inline]
    pub unsafe fn size(this: *const Self) -> i32 {
        (*unique_ptr_Inst_array_Deleter::get_deleter_const(&raw const (*this).ptr_)).len_
    }
}

impl re2_PODArray_IndexValue_e1ce3 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> i32 {
        (*__Cr_unique_ptr_IndexValue_array_Deleter_00f84::get_deleter(&raw const (*this).ptr_)).len_
    }
}

impl re2_PODArray_IndexValue_60bcf {
    #[inline]
    pub unsafe fn size(this: *const Self) -> i32 {
        (*__Cr_unique_ptr_IndexValue_array_Deleter_3b579::get_deleter_const(&raw const (*this).ptr_)).len_
    }
}

impl PODArray_const_i8_ptr {
    #[inline]
    pub unsafe fn op_index(self, pos: i32) -> *mut *const i8 { self.ptr_.op_index(pos as usize) }
}

impl PODArray_i32 {
    #[inline]
    pub unsafe fn op_index(self, pos: i32) -> *mut i32 { self.ptr_.op_index(pos as usize) }
}

impl PODArray_Job {
    #[inline]
    pub unsafe fn op_index(self, pos: i32) -> *mut Job { self.ptr_.op_index(pos as usize) }
}

impl PODArray_Inst {
    #[inline]
    pub unsafe fn op_index(self, pos: i32) -> *mut Prog_Inst { self.ptr_.op_index(pos as usize) }
}

impl PODArray_Regexp_ptr {
    #[inline]
    pub unsafe fn op_index(self, pos: i32) -> *mut *mut Regexp { self.ptr_.op_index(pos as usize) }
}

impl re2_PODArray_IndexValue_e1ce3 {
    #[inline]
    pub unsafe fn op_index(self, pos: i32) -> *mut SparseArray_i32_IndexValue { self.ptr_.op_index(pos as usize) }
}

impl re2_PODArray_IndexValue_60bcf {
    #[inline]
    pub unsafe fn op_index(self, pos: i32) -> *mut SparseArray_Thread_ptr_IndexValue {
        self.ptr_.op_index(pos as usize)
    }
}

impl PODArray_u16 {
    #[inline]
    pub unsafe fn op_index(self, pos: i32) -> *mut u16 { self.ptr_.op_index(pos as usize) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PODArray_const_i8_ptr_Deleter {
    pub len_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PODArray_i32_Deleter {
    pub len_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PODArray_Job_Deleter {
    pub len_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PODArray_AddState_Deleter {
    pub len_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PODArray_Inst_Deleter {
    pub len_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PODArray_Regexp_ptr_Deleter {
    pub len_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct re2_PODArray_IndexValue_Deleter_af114 {
    pub len_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct re2_PODArray_IndexValue_Deleter_0693f {
    pub len_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PODArray_u8_Deleter {
    pub len_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PODArray_usize_Deleter {
    pub len_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PODArray_u16_Deleter {
    pub len_: i32,
}

impl PODArray_const_i8_ptr_Deleter {
    #[inline]
    pub unsafe fn new() -> Self { Self { len_: 0 } }
}

impl PODArray_i32_Deleter {
    #[inline]
    pub unsafe fn new() -> Self { Self { len_: 0 } }
}

impl PODArray_Job_Deleter {
    #[inline]
    pub unsafe fn new() -> Self { Self { len_: 0 } }
}

impl PODArray_AddState_Deleter {
    #[inline]
    pub unsafe fn new() -> Self { Self { len_: 0 } }
}

impl PODArray_Inst_Deleter {
    #[inline]
    pub unsafe fn new() -> Self { Self { len_: 0 } }
}

impl PODArray_Regexp_ptr_Deleter {
    #[inline]
    pub unsafe fn new() -> Self { Self { len_: 0 } }
}

impl re2_PODArray_IndexValue_Deleter_0693f {
    #[inline]
    pub unsafe fn new() -> Self { Self { len_: 0 } }
}

impl PODArray_u8_Deleter {
    #[inline]
    pub unsafe fn new() -> Self { Self { len_: 0 } }
}

impl PODArray_usize_Deleter {
    #[inline]
    pub unsafe fn new() -> Self { Self { len_: 0 } }
}

impl PODArray_u16_Deleter {
    #[inline]
    pub unsafe fn new() -> Self { Self { len_: 0 } }
}

impl PODArray_const_i8_ptr_Deleter {
    #[inline]
    pub unsafe fn new_i32(len: i32) -> Self { Self { len_: len } }
}

impl PODArray_i32_Deleter {
    #[inline]
    pub unsafe fn new_i32(len: i32) -> Self { Self { len_: len } }
}

impl PODArray_Job_Deleter {
    #[inline]
    pub unsafe fn new_i32(len: i32) -> Self { Self { len_: len } }
}

impl PODArray_AddState_Deleter {
    #[inline]
    pub unsafe fn new_i32(len: i32) -> Self { Self { len_: len } }
}

impl PODArray_Inst_Deleter {
    #[inline]
    pub unsafe fn new_i32(len: i32) -> Self { Self { len_: len } }
}

impl PODArray_Regexp_ptr_Deleter {
    #[inline]
    pub unsafe fn new_i32(len: i32) -> Self { Self { len_: len } }
}

impl re2_PODArray_IndexValue_Deleter_af114 {
    #[inline]
    pub unsafe fn new(len: i32) -> Self { Self { len_: len } }
}

impl re2_PODArray_IndexValue_Deleter_0693f {
    #[inline]
    pub unsafe fn new_i32(len: i32) -> Self { Self { len_: len } }
}

impl PODArray_u8_Deleter {
    #[inline]
    pub unsafe fn new_i32(len: i32) -> Self { Self { len_: len } }
}

impl PODArray_usize_Deleter {
    #[inline]
    pub unsafe fn new_i32(len: i32) -> Self { Self { len_: len } }
}

impl PODArray_u16_Deleter {
    #[inline]
    pub unsafe fn new_i32(len: i32) -> Self { Self { len_: len } }
}

impl PODArray_const_i8_ptr_Deleter {
    #[inline]
    pub unsafe fn call(self, ptr: *mut *const i8) {
        allocator_const_i8_ptr::deallocate(&mut rt::zeroed!(allocator_const_i8_ptr), ptr, self.len_ as usize);
    }
}

impl PODArray_i32_Deleter {
    #[inline]
    pub unsafe fn call(self, ptr: *mut i32) {
        allocator_i32::deallocate(&mut rt::zeroed!(allocator_i32), ptr, self.len_ as usize);
    }
}

impl PODArray_Job_Deleter {
    #[inline]
    pub unsafe fn call(self, ptr: *mut Job) {
        allocator_Job::deallocate(&mut rt::zeroed!(allocator_Job), ptr, self.len_ as usize);
    }
}

impl PODArray_AddState_Deleter {
    #[inline]
    pub unsafe fn call(self, ptr: *mut NFA_AddState) {
        allocator_AddState::deallocate(&mut rt::zeroed!(allocator_AddState), ptr, self.len_ as usize);
    }
}

impl PODArray_Inst_Deleter {
    #[inline]
    pub unsafe fn call(self, ptr: *mut Prog_Inst) {
        allocator_Inst::deallocate(&mut rt::zeroed!(allocator_Inst), ptr, self.len_ as usize);
    }
}

impl PODArray_Regexp_ptr_Deleter {
    #[inline]
    pub unsafe fn call(self, ptr: *mut *mut Regexp) {
        allocator_Regexp_ptr::deallocate(&mut rt::zeroed!(allocator_Regexp_ptr), ptr, self.len_ as usize);
    }
}

impl re2_PODArray_IndexValue_Deleter_af114 {
    #[inline]
    pub unsafe fn call(self, ptr: *mut SparseArray_i32_IndexValue) {
        __Cr_allocator_IndexValue_31d6c::deallocate(
            &mut rt::zeroed!(__Cr_allocator_IndexValue_31d6c),
            ptr,
            self.len_ as usize,
        );
    }
}

impl re2_PODArray_IndexValue_Deleter_0693f {
    #[inline]
    pub unsafe fn call(self, ptr: *mut SparseArray_Thread_ptr_IndexValue) {
        __Cr_allocator_IndexValue_47070::deallocate(
            &mut rt::zeroed!(__Cr_allocator_IndexValue_47070),
            ptr,
            self.len_ as usize,
        );
    }
}

impl PODArray_u8_Deleter {
    #[inline]
    pub unsafe fn call(self, ptr: *mut u8) {
        allocator_u8::deallocate(&mut rt::zeroed!(allocator_u8), ptr, self.len_ as usize);
    }
}

impl PODArray_usize_Deleter {
    #[inline]
    pub unsafe fn call(self, ptr: *mut usize) {
        allocator_usize::__Cr_deallocate_usize_ptr_usize_e158a(
            &mut rt::zeroed!(allocator_usize),
            ptr,
            self.len_ as usize,
        );
    }
}

impl PODArray_u16_Deleter {
    #[inline]
    pub unsafe fn call(self, ptr: *mut u16) {
        __Cr_allocator_u16_52d2b::deallocate(&mut rt::zeroed!(__Cr_allocator_u16_52d2b), ptr, self.len_ as usize);
    }
}
