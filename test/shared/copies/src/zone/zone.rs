// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/zone/zone.h

use crate::src::base::strong_alias::SharedFlag;
use crate::src::wasm::struct_types::ArrayType;
use crate::src::wasm::value_type::ValueType;
use crate::src::zone::zone::{Zone, ZoneObject};

impl Zone {
    // Allocates memory for T instance and constructs object by calling respective
    // Args... constructor.
    //
    // When V8_ENABLE_PRECISE_ZONE_STATS is defined, the allocated bytes are
    // associated with the T type.
    #[inline]
    pub unsafe fn New_ArrayType_10ac(
        this: *mut Self,
        args: *mut ValueType,
        args_2: *mut bool,
        args_3: *mut SharedFlag,
    ) -> *mut ArrayType {
        let memory = Self::Allocate_ArrayType(this, size_of::<ArrayType>());
        rt::new_at(
            ZoneObject::op_new(size_of::<ArrayType>(), memory) as *mut ArrayType,
            ArrayType::new(*args, *args_2, *args_3),
        )
    }
}
