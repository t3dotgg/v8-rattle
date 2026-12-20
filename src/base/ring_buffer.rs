// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/ring-buffer.h

use crate::src::heap::base::bytes::{AverageSpeedClosure, BytesAndDuration};
use crate::src::heap::gc_tracer::AverageSurvivalRatioClosure;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RingBuffer<T> {
    pub elements: [T; 10],
    pub pos: u8,
    pub is_full: bool,
}

pub const RING_BUFFER_SIZE: u8 = 10;

impl RingBuffer<f64> {
    #[inline]
    pub unsafe fn new() -> Self { Self { elements: [0.0; 10], pos: 0, is_full: false } }

    #[inline]
    pub unsafe fn push(this: *mut Self, value: f64) {
        let v = (*this).pos;
        (*this).pos = v.wrapping_add(1);
        *(&raw mut (*this).elements as *mut f64).offset(v as isize) = value;
        if (*this).pos == RING_BUFFER_SIZE {
            (*this).pos = 0;
            (*this).is_full = true;
        }
    }

    #[inline]
    pub unsafe fn size(this: *const Self) -> u8 { if (*this).is_full { RING_BUFFER_SIZE } else { (*this).pos } }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { Self::size(this) == 0 }

    #[inline]
    pub unsafe fn reduce(this: *const Self, callback: AverageSurvivalRatioClosure, initial: f64) -> f64 {
        let mut result = initial;
        let mut i = (*this).pos;
        while i > 0 {
            result = AverageSurvivalRatioClosure::call(
                &raw const callback,
                result,
                *(&raw const (*this).elements as *const f64).offset((i as i32 - 1) as isize),
            );
            i -= 1;
        }
        if !(*this).is_full {
            return result;
        }
        let mut i = RING_BUFFER_SIZE;
        while i > (*this).pos {
            result = AverageSurvivalRatioClosure::call(
                &raw const callback,
                result,
                *(&raw const (*this).elements as *const f64).offset((i as i32 - 1) as isize),
            );
            i -= 1;
        }
        result
    }
}

impl RingBuffer<BytesAndDuration> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        rt::construct_array(
            &raw mut (*this).elements as *mut BytesAndDuration,
            rt::len(&raw const (*this).elements),
            |e_1| *e_1 = BytesAndDuration::new(),
        );
        (*this).pos = 0;
        (*this).is_full = false;
    }

    #[inline]
    pub unsafe fn push(this: *mut Self, value: *const BytesAndDuration) {
        let v = (*this).pos;
        (*this).pos = v.wrapping_add(1);
        let to = (&raw mut (*this).elements as *mut BytesAndDuration).offset(v as isize);
        *to = *value;
        if (*this).pos == RING_BUFFER_SIZE {
            (*this).pos = 0;
            (*this).is_full = true;
        }
    }

    #[inline]
    pub unsafe fn reduce(
        this: *const Self,
        callback: AverageSpeedClosure,
        initial: BytesAndDuration,
    ) -> BytesAndDuration {
        let mut result = initial;
        let mut i = (*this).pos;
        while i > 0 {
            result = AverageSpeedClosure::call(
                &raw const callback,
                &raw const result,
                (&raw const (*this).elements as *const BytesAndDuration).offset((i as i32 - 1) as isize),
            );
            i -= 1;
        }
        if !(*this).is_full {
            return result;
        }
        let mut i = RING_BUFFER_SIZE;
        while i > (*this).pos {
            result = AverageSpeedClosure::call(
                &raw const callback,
                &raw const result,
                (&raw const (*this).elements as *const BytesAndDuration).offset((i as i32 - 1) as isize),
            );
            i -= 1;
        }
        result
    }
}

impl<T: Copy> RingBuffer<T> {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        (*this).pos = 0;
        (*this).is_full = false;
    }
}
