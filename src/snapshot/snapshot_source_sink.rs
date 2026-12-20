// Copyright 2012 the V8 project authors. All rights reserved.
// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/snapshot/snapshot-source-sink.cc, src/snapshot/snapshot-source-sink.h

use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::allocator;
use crate::lib::vector::vector;
use crate::src::base::atomicops::{relaxed_store_i32, relaxed_store_isize};
use crate::src::base::logging::{check_le, v8_fatal};
use crate::src::base::vector::ConstVector;
use crate::src::copies::base::logging::cmp_lt_impl_lhs_usize;

/// Source to read snapshot and builtins files from.
///
/// Note: Memory ownership remains with callee.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotByteSource {
    pub data: *const u8,
    pub length: usize,
    pub position: usize,
}

impl SnapshotByteSource {
    #[inline]
    pub unsafe fn new(payload: ConstVector<u8>) -> Self {
        Self { data: payload.begin(), length: payload.length() as usize, position: 0 }
    }

    #[inline]
    pub unsafe fn reset(this: *mut Self, payload: ConstVector<u8>) {
        (*this).data = payload.begin();
        (*this).length = payload.length() as usize;
        (*this).position = 0;
    }

    #[inline]
    pub unsafe fn has_more(this: *mut Self) -> bool { (*this).position < (*this).length }

    #[inline]
    pub unsafe fn get(this: *mut Self) -> u8 {
        *(*this).data.add({
            let v = (*this).position;
            (*this).position = v.wrapping_add(1);
            v
        })
    }

    #[inline]
    pub unsafe fn peek(this: *const Self) -> u8 { *(*this).data.add((*this).position) }

    #[inline]
    pub unsafe fn advance(this: *mut Self, by: i32) { (*this).position = (*this).position.wrapping_add(by as usize); }

    #[inline]
    pub unsafe fn copy_raw(this: *mut Self, to: *mut rt::c_void, number_of_bytes: usize) {
        rt::memcpy(to, (*this).data.add((*this).position) as *const rt::c_void, number_of_bytes);
        (*this).position = (*this).position.wrapping_add(number_of_bytes);
    }

    #[inline]
    pub unsafe fn copy_slots(this: *mut Self, dest: *mut usize, number_of_slots: u32) {
        let start = dest as *mut isize;
        let end = start.offset(number_of_slots as isize);
        let mut p = start;
        while p < end {
            let val: isize = ((*this).data.add((*this).position) as *const isize).read_unaligned();
            relaxed_store_isize(p, val);
            p = p.add(1);
            (*this).position = (*this).position.wrapping_add(size_of::<isize>());
        }
    }

    #[inline]
    pub unsafe fn copy_slots_u32(this: *mut Self, dest: *mut u32, number_of_slots: u32) {
        let start = dest as *mut i32;
        let end = start.offset(number_of_slots as isize);
        let mut p = start;
        while p < end {
            let val: i32 = ((*this).data.add((*this).position) as *const i32).read_unaligned();
            relaxed_store_i32(p, val);
            p = p.add(1);
            (*this).position = (*this).position.wrapping_add(size_of::<i32>());
        }
    }

    /// Decode a uint30 with run-length encoding. Must have been encoded with
    /// put_uint30.
    #[inline]
    pub unsafe fn get_uint30(this: *mut Self) -> u32 {
        // This way of decoding variable-length encoded integers does not
        // suffer from branch mispredictions.
        let mut answer = *(*this).data.add((*this).position) as u32;
        answer |= (*(*this).data.add((*this).position.wrapping_add(1)) as u32) << 8;
        answer |= (*(*this).data.add((*this).position.wrapping_add(2)) as u32) << 16;
        answer |= (*(*this).data.add((*this).position.wrapping_add(3)) as u32) << 24;
        let bytes = ((answer & 3) + 1) as i32;
        Self::advance(this, bytes);
        let mut mask: u32 = 0xffffffff;
        mask = mask.wrapping_shr((32 - (bytes << 3)) as u32);
        answer &= mask;
        answer >>= 2;
        answer
    }

    #[inline]
    pub unsafe fn get_uint32(this: *mut Self) -> u32 {
        let mut integer: u32 = 0;
        Self::copy_raw(this, &raw mut integer as *mut rt::c_void, size_of::<u32>());
        integer
    }

    #[inline]
    pub unsafe fn position(this: *const Self) -> usize { (*this).position }

    #[inline]
    pub unsafe fn data(this: *const Self) -> *const u8 { (*this).data }

    #[inline]
    pub unsafe fn length(this: *const Self) -> usize { (*this).length }
}

/// Sink to write snapshot files to.
///
/// Users must implement actual storage or i/o.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotByteSink {
    pub data: vector<u8, allocator<u8>>,
}

impl SnapshotByteSink {
    #[inline]
    pub unsafe fn new() -> Self { Self { data: vector::<u8, allocator<u8>>::new() } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { vector::<u8, allocator<u8>>::destroy(&raw mut (*this).data); }

    #[inline]
    pub unsafe fn put(this: *mut Self, b: u8, description: *const i8) {
        vector::<u8, allocator<u8>>::push_back_copy_4(&raw mut (*this).data, b);
    }

    #[inline]
    pub unsafe fn put_uint32(this: *mut Self, mut integer: u32, description: *const i8) {
        Self::put_raw(this, &raw mut integer as *const u8, size_of::<u32>(), description);
    }

    #[inline]
    pub unsafe fn position(this: *const Self) -> usize { vector::<u8, allocator<u8>>::size(&raw const (*this).data) }

    #[inline]
    pub unsafe fn data(this: *const Self) -> *const vector<u8, allocator<u8>> { &raw const (*this).data }

    #[inline]
    pub unsafe fn mutable_data(this: *mut Self) -> *mut u8 {
        vector::<u8, allocator<u8>>::data_mut(&raw mut (*this).data)
    }

    #[inline]
    pub unsafe fn resize(this: *mut Self, size: usize) {
        vector::<u8, allocator<u8>>::resize_usize(&raw mut (*this).data, size);
    }
}

impl rt::Destroy for SnapshotByteSink {
    #[inline(always)]
    unsafe fn destroy(this: *mut SnapshotByteSink) { SnapshotByteSink::destroy(this) }
}

impl SnapshotByteSink {
    pub unsafe fn put_n(this: *mut Self, number_of_bytes: usize, v: u8, description: *const i8) {
        vector::<u8, allocator<u8>>::insert_str_usize(
            &raw mut (*this).data,
            __wrap_iter::<*const u8>::from_ptr(vector::<u8, allocator<u8>>::end_mut(&raw mut (*this).data)),
            number_of_bytes,
            &raw const v,
        );
    }

    /// Append a uint30 with run-length encoding. Must be decoded with get_uint30.
    pub unsafe fn put_uint30(this: *mut Self, mut integer: u32, description: *const i8) {
        let _cmp = cmp_lt_impl_lhs_usize(integer, 1 << 30);
        rt::check!(_cmp, v8_fatal, c"integer < 1UL << 30");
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
        Self::put(this, (integer & 0xFF) as u8, c"IntPart1".as_ptr());
        if bytes > 1 {
            Self::put(this, ((integer >> 8) & 0xFF) as u8, c"IntPart2".as_ptr());
        }
        if bytes > 2 {
            Self::put(this, ((integer >> 16) & 0xFF) as u8, c"IntPart3".as_ptr());
        }
        if bytes > 3 {
            Self::put(this, ((integer >> 24) & 0xFF) as u8, c"IntPart4".as_ptr());
        }
    }

    pub unsafe fn put_raw(this: *mut Self, data: *const u8, number_of_bytes: usize, description: *const i8) {
        vector::<u8, allocator<u8>>::insert_copy_with_last_str_u8_2(
            &raw mut (*this).data,
            __wrap_iter::<*const u8>::from_ptr(vector::<u8, allocator<u8>>::end_mut(&raw mut (*this).data)),
            data,
            data.add(number_of_bytes),
        );
    }

    pub unsafe fn append(this: *mut Self, other: *const Self) {
        vector::<u8, allocator<u8>>::insert_copy_with_last_str_wrap_iter_2(
            &raw mut (*this).data,
            __wrap_iter::<*const u8>::from_ptr(vector::<u8, allocator<u8>>::end_mut(&raw mut (*this).data)),
            vector::<u8, allocator<u8>>::begin(&raw const (*other).data),
            vector::<u8, allocator<u8>>::end(&raw const (*other).data),
        );
    }
}

impl SnapshotByteSource {
    /// Returns length.
    pub unsafe fn get_blob(this: *mut Self, data: *mut *const u8) -> i32 {
        let size = Self::get_uint30(this) as i32;
        check_le!((*this).position.wrapping_add(size as usize), (*this).length, c"position_ + size <= length_");
        *data = (*this).data.add((*this).position);
        Self::advance(this, size);
        size
    }
}
