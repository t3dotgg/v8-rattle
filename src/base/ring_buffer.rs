// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/ring-buffer.h

use crate::src::heap::base::bytes::{AverageSpeed_Lambda, BytesAndDuration};
use crate::src::heap::gc_tracer::GCTracer_AverageSurvivalRatio_Lambda;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RingBuffer<T> {
    pub elements_: [T; 10],
    pub pos_: u8,
    pub is_full_: bool,
}

pub const kSize: u8 = 10;

impl RingBuffer<f64> {
    #[inline]
    pub unsafe fn new() -> Self { Self { elements_: [0.0; 10], pos_: 0, is_full_: false } }

    #[inline]
    pub unsafe fn Push(this: *mut Self, value: f64) {
        let v_1 = (*this).pos_;
        (*this).pos_ = v_1.wrapping_add(1);
        *(&raw mut (*this).elements_ as *mut f64).offset(v_1 as isize) = value;
        if (*this).pos_ == kSize {
            (*this).pos_ = 0;
            (*this).is_full_ = true;
        }
    }

    #[inline]
    pub unsafe fn Size(this: *const Self) -> u8 { if (*this).is_full_ { kSize } else { (*this).pos_ } }

    #[inline]
    pub unsafe fn Empty(this: *const Self) -> bool { Self::Size(this) == 0 }

    #[inline]
    pub unsafe fn Reduce_Lambda(
        this: *const Self,
        callback: GCTracer_AverageSurvivalRatio_Lambda,
        initial: f64,
    ) -> f64 {
        let mut result = initial;
        let mut i = (*this).pos_;
        while i > 0 {
            result = GCTracer_AverageSurvivalRatio_Lambda::call(
                &raw const callback,
                result,
                *(&raw const (*this).elements_ as *const f64).offset((i as i32).wrapping_sub(1) as isize),
            );
            i = i.wrapping_sub(1);
        }
        if !(*this).is_full_ {
            return result;
        }
        let mut i = kSize;
        while i > (*this).pos_ {
            result = GCTracer_AverageSurvivalRatio_Lambda::call(
                &raw const callback,
                result,
                *(&raw const (*this).elements_ as *const f64).offset((i as i32).wrapping_sub(1) as isize),
            );
            i = i.wrapping_sub(1);
        }
        result
    }
}

impl RingBuffer<BytesAndDuration> {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        rt::construct_array(
            &raw mut (*this).elements_ as *mut BytesAndDuration,
            rt::len(&raw const (*this).elements_),
            |e_1| *e_1 = BytesAndDuration::new(),
        );
        (*this).pos_ = 0;
        (*this).is_full_ = false;
    }

    #[inline]
    pub unsafe fn Push_BytesAndDuration_ref(this: *mut Self, value: *const BytesAndDuration) {
        let v_1 = (*this).pos_;
        (*this).pos_ = v_1.wrapping_add(1);
        let to_2 = (&raw mut (*this).elements_ as *mut BytesAndDuration).offset(v_1 as isize);
        *to_2 = *value;
        if (*this).pos_ == kSize {
            (*this).pos_ = 0;
            (*this).is_full_ = true;
        }
    }

    #[inline]
    pub unsafe fn Reduce_Lambda_BytesAndDuration_ref(
        this: *const Self,
        callback: AverageSpeed_Lambda,
        initial: BytesAndDuration,
    ) -> BytesAndDuration {
        let mut result = initial;
        let mut i = (*this).pos_;
        while i > 0 {
            result = AverageSpeed_Lambda::call(
                &raw const callback,
                &raw const result,
                (&raw const (*this).elements_ as *const BytesAndDuration).offset((i as i32).wrapping_sub(1) as isize),
            );
            i = i.wrapping_sub(1);
        }
        if !(*this).is_full_ {
            return result;
        }
        let mut i = kSize;
        while i > (*this).pos_ {
            result = AverageSpeed_Lambda::call(
                &raw const callback,
                &raw const result,
                (&raw const (*this).elements_ as *const BytesAndDuration).offset((i as i32).wrapping_sub(1) as isize),
            );
            i = i.wrapping_sub(1);
        }
        result
    }
}

impl<T: Copy> RingBuffer<T> {
    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
        (*this).pos_ = 0;
        (*this).is_full_ = false;
    }
}
