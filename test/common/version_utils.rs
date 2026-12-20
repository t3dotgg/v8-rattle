// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/common/version-utils.h

use crate::src::utils::version::Version_embedder_;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopedVersionEmbedderString {
    pub previous_: *const i8,
}

impl rt::Destroy for ScopedVersionEmbedderString {
    #[inline(always)]
    unsafe fn destroy(this: *mut ScopedVersionEmbedderString) { ScopedVersionEmbedderString::dtor(this) }
}

impl ScopedVersionEmbedderString {
    #[inline]
    pub unsafe fn new(embedder: *const i8) -> Self {
        let this = Self { previous_: *Version_embedder_.p() };
        *Version_embedder_.p() = embedder;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { *Version_embedder_.p() = (*this).previous_; }
}
