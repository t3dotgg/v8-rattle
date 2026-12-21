// Copyright 2012 the V8 project authors. All rights reserved.
// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/snapshot/snapshot-source-sink.cc, src/snapshot/snapshot-source-sink.h

use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::allocator;
use crate::lib::vector::vector;
use crate::src::base::atomic_utils::RelaxedStore;
use crate::src::base::logging::{check_le, v8_fatal};
use crate::src::base::vector::Vector;
use rt::{Place as _, Ptr, Text as _};

/// Source to read snapshot and builtins files from.
///
/// Note: Memory ownership remains with callee.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotByteSource {
    pub data: Ptr<u8>,
    pub length: usize,
    pub position: usize,
}

impl SnapshotByteSource {
    #[inline]
    pub unsafe fn new(payload: Vector<u8>) -> Self {
        Self { data: payload.begin(), length: payload.length() as usize, position: 0 }
    }

    #[inline]
    pub unsafe fn reset(&self, payload: Vector<u8>) {
        self.m().data = payload.begin();
        self.m().length = payload.length() as usize;
        self.m().position = 0;
    }

    #[inline]
    pub unsafe fn has_more(&self) -> bool { self.position < self.length }

    #[inline]
    pub unsafe fn get(&self) -> u8 {
        rt::dcheck!(self.position < self.length);
        *self.data.add({
            let v = self.position;
            self.m().position = v.wrapping_add(1);
            v
        })
    }

    #[inline]
    // DCHECK(position < length);
    pub unsafe fn peek(&self) -> u8 { *self.data.add(self.position) }

    #[inline]
    pub unsafe fn advance(&self, by: i32) { self.m().position = self.position.wrapping_add(by as usize); }

    #[inline]
    pub unsafe fn copy_raw(&self, to: Ptr<rt::c_void>, number_of_bytes: usize) {
        rt::dcheck!(self.position.wrapping_add(number_of_bytes) <= self.length);
        rt::memcpy(to, self.data.add(self.position).cast::<rt::c_void>(), number_of_bytes);
        self.m().position = self.position.wrapping_add(number_of_bytes);
    }

    #[inline]
    pub unsafe fn copy_slots(&self, dest: Ptr<usize>, number_of_slots: u32) {
        self.copy_atomic_slots::<isize>(dest.cast(), number_of_slots);
    }

    #[inline]
    pub unsafe fn copy_slots_u32(&self, dest: Ptr<u32>, number_of_slots: u32) {
        self.copy_atomic_slots::<i32>(dest.cast(), number_of_slots);
    }

    /// Decode a uint30 with run-length encoding. Must have been encoded with
    /// put_uint30.
    #[inline]
    pub unsafe fn get_uint30(&self) -> u32 {
        // This way of decoding variable-length encoded integers does not
        // suffer from branch mispredictions.
        rt::dcheck!(self.position.wrapping_add(3) < self.length);
        let mut answer = *self.data.add(self.position) as u32;
        answer |= (*self.data.add(self.position.wrapping_add(1)) as u32) << 8;
        answer |= (*self.data.add(self.position.wrapping_add(2)) as u32) << 16;
        answer |= (*self.data.add(self.position.wrapping_add(3)) as u32) << 24;
        let bytes = ((answer & 3) + 1) as i32;
        self.advance(bytes);
        let mut mask: u32 = 0xffffffff;
        mask = mask.wrapping_shr((32 - (bytes << 3)) as u32);
        answer &= mask;
        answer >>= 2;
        answer
    }

    #[inline]
    pub unsafe fn get_uint32(&self) -> u32 {
        let mut integer: u32 = 0;
        self.copy_raw(integer.p().cast(), size_of::<u32>());
        integer
    }

    #[inline]
    pub unsafe fn position(&self) -> usize { self.position }

    #[inline]
    pub unsafe fn data(&self) -> Ptr<u8> { self.data }

    #[inline]
    pub unsafe fn length(&self) -> usize { self.length }

    #[inline]
    pub unsafe fn copy_atomic_slots<AtomicSlot: Copy>(&self, mut dest: Ptr<AtomicSlot>, number_of_slots: u32)
    where
        *mut AtomicSlot: RelaxedStore<AtomicSlot>,
    {
        // The compiler can't tell that the stores leave this object alone, so the
        // loop doesn't use its fields.
        let mut from = self.data.add(self.position);
        let end = dest.offset(number_of_slots as isize);
        while dest < end {
            let val: AtomicSlot = from.cast::<AtomicSlot>().read_unaligned();
            <*mut AtomicSlot as RelaxedStore<AtomicSlot>>::relaxed_store(dest.raw(), val);
            dest = dest.add(1);
            from = from.add(size_of::<AtomicSlot>());
        }
        self.m().position =
            self.position.wrapping_add((number_of_slots as usize).wrapping_mul(size_of::<AtomicSlot>()));
    }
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
    pub unsafe fn new() -> Self { Self { data: vector::new() } }

    #[inline]
    pub unsafe fn destroy(&self) { self.data.destroy(); }

    #[inline]
    pub unsafe fn put(&self, b: u8, description: Ptr<i8>) { self.data.push_back_copy(b); }

    #[inline]
    pub unsafe fn put_uint32(&self, mut integer: u32, description: Ptr<i8>) {
        self.put_raw(integer.p().cast(), size_of::<u32>(), description);
    }

    #[inline]
    pub unsafe fn position(&self) -> usize { self.data.size() }

    #[inline]
    pub unsafe fn data(&self) -> Ptr<vector<u8, allocator<u8>>> { self.data.p() }

    #[inline]
    pub unsafe fn mutable_data(&self) -> Ptr<u8> { self.data.data_mut() }

    #[inline]
    pub unsafe fn resize(&self, size: usize) { self.data.resize(size); }
}

impl rt::Destroy for SnapshotByteSink {
    #[inline(always)]
    unsafe fn destroy(this: *mut SnapshotByteSink) { SnapshotByteSink::destroy(&*this) }
}

impl SnapshotByteSink {
    pub unsafe fn put_n(&self, number_of_bytes: usize, v: u8, description: Ptr<i8>) {
        self.data.insert_str_usize(__wrap_iter::from_ptr(self.data.end_mut()), number_of_bytes, v.p());
    }

    /// Append a uint30 with run-length encoding. Must be decoded with get_uint30.
    pub unsafe fn put_uint30(&self, mut integer: u32, description: Ptr<i8>) {
        let _cmp = (integer as usize) < 1 << 30;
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
        self.put((integer & 0xFF) as u8, c"IntPart1".p());
        if bytes > 1 {
            self.put(((integer >> 8) & 0xFF) as u8, c"IntPart2".p());
        }
        if bytes > 2 {
            self.put(((integer >> 16) & 0xFF) as u8, c"IntPart3".p());
        }
        if bytes > 3 {
            self.put(((integer >> 24) & 0xFF) as u8, c"IntPart4".p());
        }
    }

    pub unsafe fn put_raw(&self, data: Ptr<u8>, number_of_bytes: usize, description: Ptr<i8>) {
        self.data.insert_copy_with_last_str(
            __wrap_iter::from_ptr(self.data.end_mut()),
            data,
            data.add(number_of_bytes),
        );
    }

    pub unsafe fn append(&self, other: Ptr<Self>) {
        self.data.insert_copy_with_last_wrap_iter_wrap_iter_wrap_iter(
            __wrap_iter::from_ptr(self.data.end_mut()),
            other.data.begin(),
            other.data.end(),
        );
    }
}

impl SnapshotByteSource {
    /// Returns length.
    pub unsafe fn get_blob(&self, data: Ptr<Ptr<u8>>) -> i32 {
        let size = self.get_uint30() as i32;
        check_le!(self.position.wrapping_add(size as usize), self.length, c"position_ + size <= length_");
        *data.m() = self.data.add(self.position);
        self.advance(size);
        size
    }
}
