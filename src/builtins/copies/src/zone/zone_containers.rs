// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/zone/zone-containers.h

use crate::src::compiler::code_assembler::CodeAssemblerVariable;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;

impl ZoneVector<*mut CodeAssemblerVariable> {
    /// Constructs a new vector and fills it with the contents of the range
    /// [first, last).
    #[inline]
    pub unsafe fn new_4a5d(
        mut first: *const *mut CodeAssemblerVariable,
        last: *const *mut CodeAssemblerVariable,
        zone: *mut Zone,
    ) -> Self {
        let mut this = Self {
            zone_: zone,
            data_: std::ptr::null_mut::<*mut CodeAssemblerVariable>(),
            end_: std::ptr::null_mut::<*mut CodeAssemblerVariable>(),
            capacity_: std::ptr::null_mut::<*mut CodeAssemblerVariable>(),
        };
        let size = rt::ptr_diff(last, first) as usize;
        this.data_ = if size > 0 {
            Zone::internal_AllocateArray_usize_115_76b27::<*mut CodeAssemblerVariable>(zone, size)
        } else {
            std::ptr::null_mut::<*mut CodeAssemblerVariable>()
        };
        this.capacity_ = this.data_.add(size);
        this.end_ = this.capacity_;
        let mut p = this.data_;
        while p < this.end_ {
            Self::internal_emplace_at_T_T_594_72c1d(&raw mut this, p, *first);
            first = first.add(1);
            p = p.add(1);
        }
        this
    }
}
