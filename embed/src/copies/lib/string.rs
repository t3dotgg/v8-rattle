//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__string/char_traits.h, third_party/libc++/src/include/string
// What libv8.so has in another form than src/copies/lib/string.rs, or alone.

use super::*;
use crate::lib::memory::__allocation_result;

impl u16string {
    /// Allocate a buffer of __capacity size with __alloc and return it
    #[inline]
    pub unsafe fn __allocate_long_buffer_with_min_capacity(
        __alloc: *mut allocator<u16>,
        __size: usize,
        __min_capacity: usize,
    ) -> basic_string_long<u16, CharTraitsU16> {
        let buffer = __allocate_at_least_mut::<_, __allocation_result<*mut u16>, _>(
            __alloc,
            Self::__align_allocation_size_u16(__min_capacity),
        );
        basic_string_long::new(buffer, __size)
    }
}
