// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/tagged-index.h

use crate::include::v8_internal::{SMI_TAG, SMI_TAG_SIZE};
use crate::src::objects::tagged::TaggedTaggedIndex;
use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

// Has to be the last include (doesn't have include guards):

/// TaggedIndex represents integer values that can be stored in 31 bits.
/// The on 32-bit architectures ptr value has the following format:
///   [31 bit signed int] 0
/// The on 64-bit architectures ptr value has the following format:
///   [32 bits of sign-extended lower part][31 bit signed int] 0
/// Thus, on 32-bit architectures TaggedIndex is exactly the same as Smi but
/// on 64-bit architectures TaggedIndex differs from Smi in the following
/// aspects:
/// 1) TaggedIndex payload is always 31 bit independent of the Smi payload size
/// 2) TaggedIndex is always properly sign-extended independent of whether
///    pointer compression is enabled or not. In the former case, upper 32 bits
///    of a Smi value may contain 0 or sign or isolate root value.
///
/// Given the above constraints TaggedIndex has the following properties:
/// 1) it still looks like a Smi from GC point of view and therefore it's safe
///   to pass TaggedIndex values to runtime functions or builtins on the stack
/// 2) since the TaggedIndex values are already properly sign-extended it's
///   safe to use them as indices in offset-computation functions.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedIndex {
    pub _empty: u8,
}
const _: () = assert!(SMI_TAG_SIZE == 1);

impl TaggedIndex {
    /// Convert a value to a TaggedIndex object.
    #[inline]
    // DCHECK(TaggedIndex::is_valid(value));
    pub unsafe fn from_intptr(value: isize) -> TaggedTaggedIndex {
        TaggedTaggedIndex::new(((value as usize) << SMI_TAG_SIZE) | SMI_TAG as usize)
    }
}
