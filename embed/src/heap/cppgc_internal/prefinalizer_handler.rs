// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/prefinalizer-handler.cc, src/heap/cppgc-internal/prefinalizer-handler.h
// What libv8.so has in another form than src/heap/cppgc_internal/prefinalizer_handler.rs, or alone.

use super::*;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PreFinalizer {
    pub object: Ptr<rt::c_void>,
    pub callback: Option<unsafe extern "C" fn(*const LivenessBroker, *mut rt::c_void) -> bool>,
}

impl PrefinalizerRegistration {
    pub unsafe fn construct(
        &self,
        object: Ptr<rt::c_void>,
        callback: Option<unsafe extern "C" fn(*const LivenessBroker, *mut rt::c_void) -> bool>,
    ) {
        let page = BasePage::from_payload_mut(object);
        page.heap().prefinalizer_handler().register_prefinalizer(PreFinalizer { object, callback });
    }
}

pub unsafe fn prefinalizer_registration_construct_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    PrefinalizerRegistration::construct(
        rt::this(Ptr::new(i0 as *mut PrefinalizerRegistration)),
        Ptr::new(i1 as *mut rt::c_void),
        rt::fn_from_word::<Option<unsafe extern "C" fn(*const LivenessBroker, *mut rt::c_void) -> bool>>(i2),
    );
    0
}
