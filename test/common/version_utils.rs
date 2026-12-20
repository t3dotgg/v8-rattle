// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/common/version-utils.h

use crate::src::utils::version::VERSION_EMBEDDER;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopedVersionEmbedderString {
    pub previous: *const i8,
}

impl ScopedVersionEmbedderString {
    #[inline]
    pub unsafe fn new(embedder: *const i8) -> Self {
        let this = Self { previous: *VERSION_EMBEDDER.p() };
        *VERSION_EMBEDDER.p() = embedder;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { *VERSION_EMBEDDER.p() = (*this).previous; }
}

impl rt::Destroy for ScopedVersionEmbedderString {
    #[inline(always)]
    unsafe fn destroy(this: *mut ScopedVersionEmbedderString) { ScopedVersionEmbedderString::destroy(this) }
}
