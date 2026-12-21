// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/address-region.h

use crate::src::base::address_region::AddressRegion;
use crate::src::base::vector::Vector;
use rt::{Place as _, Ptr, Text as _};

/// Construct an AddressRegion from a start pointer and a size.
#[inline]
pub unsafe fn address_region_of_ptr(ptr: Ptr<u8>, size: usize) -> AddressRegion {
    AddressRegion::with_address(ptr.raw() as usize, size_of::<u8>().wrapping_mul(size))
}

/// Construct an AddressRegion from anything providing a {data()} and {size()}
/// accessor.
#[inline]
pub unsafe fn address_region_of(c: Vector<u8>) -> AddressRegion { address_region_of_ptr(c.data(), c.size()) }
