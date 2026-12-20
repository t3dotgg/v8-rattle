// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/address-region.h

use crate::src::base::address_region::AddressRegion;
use crate::src::base::vector::base_Vector_02473;

/// Construct an AddressRegion from a start pointer and a size.
#[inline]
pub unsafe fn AddressRegionOf_u8(ptr: *mut u8, size: usize) -> AddressRegion {
    AddressRegion::new_usize(ptr as usize, size_of::<u8>().wrapping_mul(size))
}

/// Construct an AddressRegion from anything providing a {data()} and {size()}
/// accessor.
#[inline]
pub unsafe fn AddressRegionOf_Vector_u8_ref(c: base_Vector_02473<u8>) -> AddressRegion {
    AddressRegionOf_u8(c.data(), c.size())
}
