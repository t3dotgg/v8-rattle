// Copyright 2012 the V8 project authors. All rights reserved.
// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/snapshot/snapshot-source-sink.cc, src/snapshot/snapshot-source-sink.h

use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__vector::vector::vector_JsType;
use crate::src::base::atomicops::{Relaxed_Store_i32, Relaxed_Store_isize};
use crate::src::base::logging::{CmpLEImpl_usize_usize, V8_Fatal};
use crate::src::base::vector::base_Vector_d161b;
use crate::src::copies::base::logging::CmpLTImpl_u32_usize;

impl SnapshotByteSink {
    pub unsafe fn PutN(this: *mut Self, number_of_bytes: usize, v: u8, description: *const i8) {
        vector_JsType::insert___wrap_iter_const_u8_ptr_usize_u8_ref(
            &raw mut (*this).data_,
            __wrap_iter::<*const u8>::new_T_56(vector_JsType::end(&raw mut (*this).data_)),
            number_of_bytes,
            &raw const v,
        );
    }

    /// Append a uint30 with run-length encoding. Must be decoded with GetUint30.
    pub unsafe fn PutUint30(this: *mut Self, mut integer: u32, description: *const i8) {
        let _cmp = CmpLTImpl_u32_usize(integer, 1 << 30);
        rt::check!(_cmp, V8_Fatal, c"integer < 1UL << 30");
        integer <<= 2;
        let mut bytes: i32 = 1;
        if integer > 0xFF {
            bytes = 2;
        }
        if integer > 0xFFFF {
            bytes = 3;
        }
        if integer > 0xFFFFFF {
            bytes = 4;
        }
        integer |= bytes.wrapping_sub(1) as u32;
        Self::Put(this, (integer & 0xFF) as u8, c"IntPart1".as_ptr());
        if bytes > 1 {
            Self::Put(this, ((integer >> 8) & 0xFF) as u8, c"IntPart2".as_ptr());
        }
        if bytes > 2 {
            Self::Put(this, ((integer >> 16) & 0xFF) as u8, c"IntPart3".as_ptr());
        }
        if bytes > 3 {
            Self::Put(this, ((integer >> 24) & 0xFF) as u8, c"IntPart4".as_ptr());
        }
    }

    pub unsafe fn PutRaw(this: *mut Self, data: *const u8, number_of_bytes: usize, description: *const i8) {
        vector_JsType::__Cr_insert_T_T_T_542_8ec91(
            &raw mut (*this).data_,
            __wrap_iter::<*const u8>::new_T_56(vector_JsType::end(&raw mut (*this).data_)),
            data,
            data.add(number_of_bytes),
        );
    }

    pub unsafe fn Append(this: *mut Self, other: *const Self) {
        vector_JsType::__Cr_insert_T_T_T_542_3e311(
            &raw mut (*this).data_,
            __wrap_iter::<*const u8>::new_T_56(vector_JsType::end(&raw mut (*this).data_)),
            vector_JsType::begin_const(&raw const (*other).data_),
            vector_JsType::end_const(&raw const (*other).data_),
        );
    }
}

impl SnapshotByteSource {
    /// Returns length.
    pub unsafe fn GetBlob(this: *mut Self, data: *mut *const u8) -> i32 {
        let size = Self::GetUint30(this) as i32;
        let _cmp = CmpLEImpl_usize_usize((*this).position_.wrapping_add(size as usize), (*this).length_);
        rt::check!(_cmp, V8_Fatal, c"position_ + size <= length_");
        *data = (*this).data_.add((*this).position_);
        Self::Advance(this, size);
        size
    }
}

/// *
/// Source to read snapshot and builtins files from.
///
/// Note: Memory ownership remains with callee.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotByteSource {
    pub data_: *const u8,
    pub length_: usize,
    pub position_: usize,
}

impl SnapshotByteSource {
    #[inline]
    pub unsafe fn new(payload: base_Vector_d161b<u8>) -> Self {
        Self { data_: payload.begin(), length_: payload.length() as usize, position_: 0 }
    }

    #[inline]
    pub unsafe fn Reset(this: *mut Self, payload: base_Vector_d161b<u8>) {
        (*this).data_ = payload.begin();
        (*this).length_ = payload.length() as usize;
        (*this).position_ = 0;
    }

    #[inline]
    pub unsafe fn HasMore(this: *mut Self) -> bool { (*this).position_ < (*this).length_ }

    #[inline]
    pub unsafe fn Get(this: *mut Self) -> u8 {
        *(*this).data_.add({
            let v_1 = (*this).position_;
            (*this).position_ = v_1.wrapping_add(1);
            v_1
        })
    }

    #[inline]
    pub unsafe fn Peek(this: *const Self) -> u8 { *(*this).data_.add((*this).position_) }

    #[inline]
    pub unsafe fn Advance(this: *mut Self, by: i32) { (*this).position_ = (*this).position_.wrapping_add(by as usize); }

    #[inline]
    pub unsafe fn CopyRaw(this: *mut Self, to: *mut rt::c_void, number_of_bytes: usize) {
        rt::memcpy(to, (*this).data_.add((*this).position_) as *const rt::c_void, number_of_bytes);
        (*this).position_ = (*this).position_.wrapping_add(number_of_bytes);
    }

    #[inline]
    pub unsafe fn CopySlots_usize_ptr(this: *mut Self, dest: *mut usize, number_of_slots: u32) {
        let start = dest as *mut isize;
        let end = start.offset(number_of_slots as isize);
        let mut p = start;
        while p < end {
            let val: isize = ((*this).data_.add((*this).position_) as *const isize).read_unaligned();
            Relaxed_Store_isize(p, val);
            p = p.add(1);
            (*this).position_ = (*this).position_.wrapping_add(size_of::<isize>());
        }
    }

    #[inline]
    pub unsafe fn CopySlots(this: *mut Self, dest: *mut u32, number_of_slots: u32) {
        let start = dest as *mut i32;
        let end = start.offset(number_of_slots as isize);
        let mut p = start;
        while p < end {
            let val: i32 = ((*this).data_.add((*this).position_) as *const i32).read_unaligned();
            Relaxed_Store_i32(p, val);
            p = p.add(1);
            (*this).position_ = (*this).position_.wrapping_add(size_of::<i32>());
        }
    }

    /// Decode a uint30 with run-length encoding. Must have been encoded with
    /// PutUint30.
    #[inline]
    pub unsafe fn GetUint30(this: *mut Self) -> u32 {
        // This way of decoding variable-length encoded integers does not
        // suffer from branch mispredictions.
        let mut answer = *(*this).data_.add((*this).position_) as u32;
        answer |= (*(*this).data_.add((*this).position_.wrapping_add(1)) as u32) << 8;
        answer |= (*(*this).data_.add((*this).position_.wrapping_add(2)) as u32) << 16;
        answer |= (*(*this).data_.add((*this).position_.wrapping_add(3)) as u32) << 24;
        let bytes = (answer & 3).wrapping_add(1) as i32;
        Self::Advance(this, bytes);
        let mut mask: u32 = 0xffffffff;
        mask = mask.wrapping_shr(32i32.wrapping_sub(bytes << 3) as u32);
        answer &= mask;
        answer >>= 2;
        answer
    }

    #[inline]
    pub unsafe fn GetUint32(this: *mut Self) -> u32 {
        let mut integer: u32 = 0;
        Self::CopyRaw(this, &raw mut integer as *mut rt::c_void, size_of::<u32>());
        integer
    }

    #[inline]
    pub unsafe fn position(this: *const Self) -> usize { (*this).position_ }

    #[inline]
    pub unsafe fn data(this: *const Self) -> *const u8 { (*this).data_ }

    #[inline]
    pub unsafe fn length(this: *const Self) -> usize { (*this).length_ }
}

/// *
/// Sink to write snapshot files to.
///
/// Users must implement actual storage or i/o.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotByteSink {
    pub data_: vector_JsType,
}

impl rt::Destroy for SnapshotByteSink {
    #[inline(always)]
    unsafe fn destroy(this: *mut SnapshotByteSink) { SnapshotByteSink::dtor(this) }
}

impl SnapshotByteSink {
    #[inline]
    pub unsafe fn new() -> Self { Self { data_: vector_JsType::new() } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_JsType::__Cr_dtor_6810b(&raw mut (*this).data_); }

    #[inline]
    pub unsafe fn Put(this: *mut Self, b: u8, description: *const i8) {
        vector_JsType::__Cr_push_back_T_7444b(&raw mut (*this).data_, b);
    }

    #[inline]
    pub unsafe fn PutUint32(this: *mut Self, mut integer: u32, description: *const i8) {
        Self::PutRaw(this, &raw mut integer as *const u8, size_of::<u32>(), description);
    }

    #[inline]
    pub unsafe fn Position(this: *const Self) -> usize { vector_JsType::size(&raw const (*this).data_) }

    #[inline]
    pub unsafe fn data(this: *const Self) -> *const vector_JsType { &raw const (*this).data_ }

    #[inline]
    pub unsafe fn MutableData(this: *mut Self) -> *mut u8 { vector_JsType::data(&raw mut (*this).data_) }

    #[inline]
    pub unsafe fn Resize(this: *mut Self, size: usize) {
        vector_JsType::__Cr_resize_usize_cfbe3(&raw mut (*this).data_, size);
    }
}
