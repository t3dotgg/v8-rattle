// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/vector.h

use crate::src::base::logging::V8_Fatal;
use crate::src::base::vector::Vector_const_OpIndex;
use crate::src::builtins::copies::lib::span::span_DescriptorIndexNameValue;
use crate::src::codegen::code_stub_assembler::PrototypeCheckAssembler_DescriptorIndexNameValue;
use crate::src::copies::base::logging::CmpGEImpl_i32_usize;
use crate::src::copies::lib::initializer_list::initializer_list_const_OpIndex;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector_DescriptorIndexNameValue {
    pub span_: span_DescriptorIndexNameValue,
}

impl Vector_DescriptorIndexNameValue {
    #[inline]
    pub unsafe fn new(data: *mut PrototypeCheckAssembler_DescriptorIndexNameValue, length: usize) -> Self {
        Self { span_: span_DescriptorIndexNameValue::new_DescriptorIndexNameValue_ptr(data, length) }
    }

    // Returns the length of the vector. Only use this if you really need an
    // integer return value. Use {size()} otherwise.
    #[inline]
    pub unsafe fn length(self) -> i32 {
        let _cmp = CmpGEImpl_i32_usize(i32::MAX, self.size());
        rt::check!(_cmp, V8_Fatal, c"std::numeric_limits<int>::max() >= size()");
        self.size() as i32
    }

    // Returns the length of the vector as a size_t.
    #[inline]
    pub unsafe fn size(self) -> usize { self.span_.size() }

    // Access individual vector elements - checks bounds in debug mode.
    #[inline]
    pub unsafe fn op_index(self, index: usize) -> *mut PrototypeCheckAssembler_DescriptorIndexNameValue {
        self.span_.op_index(index)
    }
}

// Construct a Vector from an initializer list. The vector can obviously only be
// used as long as the initializer list is live. Valid uses include direct use
// in parameter lists: F(VectorOf({1, 2, 3}));
#[inline]
pub unsafe fn VectorOf_const_OpIndex(list: initializer_list_const_OpIndex) -> Vector_const_OpIndex {
    crate::src::base::vector::VectorOf_const_OpIndex(list.begin(), list.size())
}
