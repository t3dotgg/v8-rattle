// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/common/collector.h

use crate::src::base::unique_array::UniqueArray_i8;
use crate::src::base::vector::Vector_i8;
use crate::test_::common::collector::Collector_i8;
use crate::test_::shared::copies::lib::__vector::vector::vector_Chunk;

impl Collector_i8 {
    // Add a block of contiguous elements and return a Vector backed by the
    // memory area.
    // A basic Collector will keep this vector valid as long as the Collector
    // is alive.
    #[inline]
    pub unsafe fn AddBlock_i32(this: *mut Self, size: i32, initial_value: i8) -> Vector_i8 {
        if size > (UniqueArray_i8::size(&raw const (*this).current_chunk_) as i32).wrapping_sub((*this).index_) {
            Self::Grow(this, size);
        }
        let position: *mut i8 =
            UniqueArray_i8::begin(&raw const (*this).current_chunk_).offset((*this).index_ as isize);
        (*this).index_ = (*this).index_.wrapping_add(size);
        (*this).size_ = (*this).size_.wrapping_add(size);
        for i in 0..size {
            *position.offset(i as isize) = initial_value;
        }
        Vector_i8::new_i8_ptr(position, size as usize)
    }

    // Write the contents of the collector into the provided vector.
    #[inline]
    pub unsafe fn WriteTo(this: *mut Self, destination: Vector_i8) {
        let mut position: i32 = 0;
        for chunk in rt::each(
            vector_Chunk::begin(&raw mut (*this).chunks_).__i_,
            vector_Chunk::end(&raw mut (*this).chunks_).__i_,
        ) {
            let mut j: i32 = 0;
            while j < (*chunk).length {
                *destination.op_index(position as usize) =
                    *UniqueArray_i8::op_index(&raw const (*chunk).data, j as usize);
                position = position.wrapping_add(1);
                j = j.wrapping_add(1);
            }
        }
        let mut i: i32 = 0;
        while i < (*this).index_ {
            *destination.op_index(position as usize) =
                *UniqueArray_i8::op_index(&raw const (*this).current_chunk_, i as usize);
            position = position.wrapping_add(1);
            i = i.wrapping_add(1);
        }
    }

    // Total number of elements added to collector so far.
    #[inline]
    pub unsafe fn size(this: *mut Self) -> i32 { (*this).size_ }
}
