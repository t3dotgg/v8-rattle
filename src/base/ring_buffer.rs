// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/ring-buffer.h

use crate::src::heap::base::bytes::BytesAndDuration;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RingBuffer<T> {
    pub elements: [T; 10],
    pub pos: u8,
    pub is_full: bool,
}

pub type BytesAndDurationBuffer = RingBuffer<BytesAndDuration>;

pub const RING_BUFFER_SIZE: u8 = 10;

impl RingBuffer<f64> {
    #[inline]
    pub unsafe fn new() -> Self { Self { elements: [0.0; 10], pos: 0, is_full: false } }

    #[inline]
    pub unsafe fn push(&self, value: f64) {
        let v = self.pos;
        self.m().pos = v.wrapping_add(1);
        *self.elements.p().cast::<f64>().offset(v as isize).m() = value;
        if self.pos == RING_BUFFER_SIZE {
            self.m().pos = 0;
            self.m().is_full = true;
        }
    }

    #[inline]
    pub unsafe fn size(&self) -> u8 { if self.is_full { RING_BUFFER_SIZE } else { self.pos } }

    #[inline]
    pub unsafe fn empty(&self) -> bool { self.size() == 0 }

    #[inline]
    pub unsafe fn reduce(&self, callback: impl Fn(f64, f64) -> f64 + Copy, initial: f64) -> f64 {
        let mut result = initial;
        let mut i = self.pos;
        while i > 0 {
            result = callback(result, *self.elements.p().cast::<f64>().offset((i as i32 - 1) as isize));
            i -= 1;
        }
        if !self.is_full {
            return result;
        }
        let mut i = RING_BUFFER_SIZE;
        while i > self.pos {
            result = callback(result, *self.elements.p().cast::<f64>().offset((i as i32 - 1) as isize));
            i -= 1;
        }
        result
    }
}

impl BytesAndDurationBuffer {
    #[inline]
    pub unsafe fn construct(&self) {
        rt::construct_array(self.elements.p().cast::<BytesAndDuration>(), rt::len(self.elements.p()), |e_1| {
            *e_1.m() = BytesAndDuration::new()
        });
        self.m().pos = 0;
        self.m().is_full = false;
    }

    #[inline]
    pub unsafe fn push(&self, value: Ptr<BytesAndDuration>) {
        let v = self.pos;
        self.m().pos = v.wrapping_add(1);
        let to = self.elements.p().cast::<BytesAndDuration>().offset(v as isize);
        *to.m() = *value;
        if self.pos == RING_BUFFER_SIZE {
            self.m().pos = 0;
            self.m().is_full = true;
        }
    }

    #[inline]
    pub unsafe fn reduce(
        &self,
        callback: impl Fn(Ptr<BytesAndDuration>, Ptr<BytesAndDuration>) -> BytesAndDuration + Copy,
        initial: BytesAndDuration,
    ) -> BytesAndDuration {
        let mut result = initial;
        let mut i = self.pos;
        while i > 0 {
            result = callback(result.p(), self.elements.p().cast::<BytesAndDuration>().offset((i as i32 - 1) as isize));
            i -= 1;
        }
        if !self.is_full {
            return result;
        }
        let mut i = RING_BUFFER_SIZE;
        while i > self.pos {
            result = callback(result.p(), self.elements.p().cast::<BytesAndDuration>().offset((i as i32 - 1) as isize));
            i -= 1;
        }
        result
    }
}

impl<T: Copy> RingBuffer<T> {
    #[inline]
    pub unsafe fn clear(&self) {
        self.m().pos = 0;
        self.m().is_full = false;
    }
}
