// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/prefinalizer-handler.cc, src/heap/cppgc-internal/prefinalizer-handler.h
// What libv8.so has in another form than src/heap/cppgc_internal/prefinalizer_handler.rs, or alone.

use super::*;
use crate::lib::memory::ConstructWithHeap_2;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PreFinalizer {
    pub object: *mut rt::c_void,
    pub callback: Option<unsafe extern "C" fn(*const LivenessBroker, *mut rt::c_void) -> bool>,
}

pub unsafe fn prefinalizer_registration_construct_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    PrefinalizerRegistration::construct(
        i0 as *mut PrefinalizerRegistration,
        i1 as *mut rt::c_void,
        rt::fn_from_word::<Option<unsafe extern "C" fn(*const LivenessBroker, *mut rt::c_void) -> bool>>(i2),
    );
    0
}

impl PrefinalizerRegistration {
    pub unsafe fn construct(
        this: *mut Self,
        object: *mut rt::c_void,
        callback: Option<unsafe extern "C" fn(*const LivenessBroker, *mut rt::c_void) -> bool>,
    ) {
        let page = BasePage::from_payload_mut(object);
        PreFinalizerHandler::register_prefinalizer(
            HeapBase::prefinalizer_handler(BasePage::heap(page)),
            PreFinalizer { object, callback },
        );
    }
}

rt::forward!(PreFinalizerHandler as ConstructWithHeap_2<HeapBase>: construct(this: *mut Self, heap: *mut HeapBase) = Self::construct);
