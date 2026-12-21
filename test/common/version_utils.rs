// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/common/version-utils.h

use crate::src::utils::version::VERSION_EMBEDDER;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopedVersionEmbedderString {
    pub previous: Ptr<i8>,
}

impl ScopedVersionEmbedderString {
    #[inline]
    pub unsafe fn new(embedder: Ptr<i8>) -> Self {
        let this = Self { previous: *VERSION_EMBEDDER.p() };
        *VERSION_EMBEDDER.p().m() = embedder;
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { *VERSION_EMBEDDER.p().m() = self.previous; }
}

impl rt::Destroy for ScopedVersionEmbedderString {
    #[inline(always)]
    unsafe fn destroy(this: *mut ScopedVersionEmbedderString) { ScopedVersionEmbedderString::destroy(&*this) }
}
