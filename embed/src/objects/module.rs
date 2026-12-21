// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/module-inl.h, src/objects/module.cc, src/objects/module.h
// What libv8.so has in another form than src/objects/module.rs, or alone.

use super::*;

impl UserResolveCallbacks {
    #[inline(always)]
    pub unsafe fn module_callback(&self) -> Ptr<Option<unsafe extern "C" fn(u64, u64, u64, u64) -> u64>> {
        Ptr::new(&raw const self.module_callback_bytes as *mut Option<unsafe extern "C" fn(u64, u64, u64, u64) -> u64>)
    }

    #[inline(always)]
    pub unsafe fn source_callback(&self) -> Ptr<Option<unsafe extern "C" fn(u64, u64, u64, u64) -> u64>> {
        Ptr::new(&raw const self.source_callback_bytes as *mut Option<unsafe extern "C" fn(u64, u64, u64, u64) -> u64>)
    }

    #[inline(always)]
    pub unsafe fn module_callback_by_index(&self) -> Ptr<Option<unsafe extern "C" fn(u64, usize, u64) -> u64>> {
        Ptr::new(
            &raw const self.module_callback_by_index_bytes as *mut Option<unsafe extern "C" fn(u64, usize, u64) -> u64>,
        )
    }

    #[inline(always)]
    pub unsafe fn source_callback_by_index(&self) -> Ptr<Option<unsafe extern "C" fn(u64, usize, u64) -> u64>> {
        Ptr::new(
            &raw const self.source_callback_by_index_bytes as *mut Option<unsafe extern "C" fn(u64, usize, u64) -> u64>,
        )
    }
}
