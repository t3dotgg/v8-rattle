// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/instance-type-checker.h

use crate::src::gen_::intl_wasm::static_roots::StaticReadOnlyRoot;

// Maps for primitive objects and a select few JS objects are allocated in r/o
// space. All JS_RECEIVER maps must come after primitive object maps, i.e. they
// have a compressed address above the last primitive object map root. If we
// have a receiver and need to distinguish whether it is either a primitive
// object or a JS receiver, it suffices to check if its map is allocated above
// the following limit address.
pub const kNonJsReceiverMapLimit: u32 = 1769472;

// If we have a receiver and need to distinguish whether it is a string or not,
// it suffices to check whether it is less-than-equal to the following value.
pub const kStringMapUpperBound: u32 = StaticReadOnlyRoot::kThinOneByteStringMap;
