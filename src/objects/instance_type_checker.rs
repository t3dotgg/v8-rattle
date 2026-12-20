// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/instance-type-checker.h

/// Maps for strings allocated as the first maps in r/o space, so their lower
/// bound is zero.
pub const kStringMapLowerBound: u32 = 0;

/// If we have a receiver and need to distinguish whether it is a string or not,
/// it suffices to check whether it is less-than-equal to the following value.
pub const kStringMapUpperBound: u32 = crate::static_roots::ThinOneByteStringMap;

const _: () = assert!(crate::static_roots::SharedUncachedExternalOneByteStringMap <= kStringMapUpperBound);

const _: () = assert!(crate::static_roots::InternalizedOneByteStringMap <= kStringMapUpperBound);

const _: () = assert!(crate::static_roots::SeqOneByteStringMap <= kStringMapUpperBound);

const _: () = assert!(crate::static_roots::ThinTwoByteStringMap <= kStringMapUpperBound);

const _: () = assert!(crate::static_roots::SharedSeqOneByteStringMap <= kStringMapUpperBound);

const _: () = assert!(crate::static_roots::UncachedExternalInternalizedOneByteStringMap <= kStringMapUpperBound);

const _: () = assert!(crate::static_roots::SlicedOneByteStringMap <= kStringMapUpperBound);

const _: () = assert!(crate::static_roots::UncachedExternalInternalizedTwoByteStringMap <= kStringMapUpperBound);

const _: () = assert!(crate::static_roots::ExternalOneByteStringMap <= kStringMapUpperBound);

const _: () = assert!(crate::static_roots::ConsOneByteStringMap <= kStringMapUpperBound);

const _: () = assert!(crate::static_roots::ConsTwoByteStringMap <= kStringMapUpperBound);

const _: () = assert!(crate::static_roots::SeqTwoByteStringMap <= kStringMapUpperBound);

const _: () = assert!(crate::static_roots::ThinOneByteStringMap <= kStringMapUpperBound);

const _: () = assert!(crate::static_roots::InternalizedTwoByteStringMap <= kStringMapUpperBound);

const _: () = assert!(crate::static_roots::SharedUncachedExternalTwoByteStringMap <= kStringMapUpperBound);

const _: () = assert!(crate::static_roots::ExternalInternalizedTwoByteStringMap <= kStringMapUpperBound);

const _: () = assert!(crate::static_roots::SlicedTwoByteStringMap <= kStringMapUpperBound);

const _: () = assert!(crate::static_roots::SharedExternalOneByteStringMap <= kStringMapUpperBound);
