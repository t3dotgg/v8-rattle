// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/instance-type-checker.h

use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

/// Maps for strings allocated as the first maps in r/o space, so their lower
/// bound is zero.
pub const STRING_MAP_LOWER_BOUND: u32 = 0;

/// If we have a receiver and need to distinguish whether it is a string or not,
/// it suffices to check whether it is less-than-equal to the following value.
pub const STRING_MAP_UPPER_BOUND: u32 = crate::static_roots::ThinOneByteStringMap;

const _: () = assert!(crate::static_roots::SharedUncachedExternalOneByteStringMap <= STRING_MAP_UPPER_BOUND);

const _: () = assert!(crate::static_roots::InternalizedOneByteStringMap <= STRING_MAP_UPPER_BOUND);

const _: () = assert!(crate::static_roots::SeqOneByteStringMap <= STRING_MAP_UPPER_BOUND);

const _: () = assert!(crate::static_roots::ThinTwoByteStringMap <= STRING_MAP_UPPER_BOUND);

const _: () = assert!(crate::static_roots::SharedSeqOneByteStringMap <= STRING_MAP_UPPER_BOUND);

const _: () = assert!(crate::static_roots::UncachedExternalInternalizedOneByteStringMap <= STRING_MAP_UPPER_BOUND);

const _: () = assert!(crate::static_roots::SlicedOneByteStringMap <= STRING_MAP_UPPER_BOUND);

const _: () = assert!(crate::static_roots::UncachedExternalInternalizedTwoByteStringMap <= STRING_MAP_UPPER_BOUND);

const _: () = assert!(crate::static_roots::ExternalOneByteStringMap <= STRING_MAP_UPPER_BOUND);

const _: () = assert!(crate::static_roots::ConsOneByteStringMap <= STRING_MAP_UPPER_BOUND);

const _: () = assert!(crate::static_roots::ConsTwoByteStringMap <= STRING_MAP_UPPER_BOUND);

const _: () = assert!(crate::static_roots::SeqTwoByteStringMap <= STRING_MAP_UPPER_BOUND);

const _: () = assert!(crate::static_roots::ThinOneByteStringMap <= STRING_MAP_UPPER_BOUND);

const _: () = assert!(crate::static_roots::InternalizedTwoByteStringMap <= STRING_MAP_UPPER_BOUND);

const _: () = assert!(crate::static_roots::SharedUncachedExternalTwoByteStringMap <= STRING_MAP_UPPER_BOUND);

const _: () = assert!(crate::static_roots::ExternalInternalizedTwoByteStringMap <= STRING_MAP_UPPER_BOUND);

const _: () = assert!(crate::static_roots::SlicedTwoByteStringMap <= STRING_MAP_UPPER_BOUND);

const _: () = assert!(crate::static_roots::SharedExternalOneByteStringMap <= STRING_MAP_UPPER_BOUND);
