// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/zone/zone-containers.h

use crate::src::compiler::code_assembler::CodeAssemblerVariable;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::CodeAssemblerVariableList;

impl CodeAssemblerVariableList {
    /// Constructs a new vector and fills it with the contents of the range
    /// [first, last).
    #[inline]
    pub unsafe fn with_first_code_assembler_variable(
        mut first: *const *mut CodeAssemblerVariable,
        last: *const *mut CodeAssemblerVariable,
        zone: *mut Zone,
    ) -> Self {
        let mut this = Self {
            zone,
            data: std::ptr::null_mut::<*mut CodeAssemblerVariable>(),
            end: std::ptr::null_mut::<*mut CodeAssemblerVariable>(),
            capacity: std::ptr::null_mut::<*mut CodeAssemblerVariable>(),
        };
        let size = rt::ptr_diff(last, first) as usize;
        this.data = if size > 0 {
            Zone::allocate_array::<*mut CodeAssemblerVariable>(zone, size)
        } else {
            std::ptr::null_mut::<*mut CodeAssemblerVariable>()
        };
        this.capacity = this.data.add(size);
        this.end = this.capacity;
        let mut p = this.data;
        while p < this.end {
            Self::emplace_at(&raw mut this, p, *first);
            first = first.add(1);
            p = p.add(1);
        }
        this
    }
}
