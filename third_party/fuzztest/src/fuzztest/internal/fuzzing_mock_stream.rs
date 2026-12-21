// Copyright 2025 Google LLC
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//      http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// From third_party/fuzztest/src/fuzztest/internal/fuzzing_mock_stream.h

use crate::lib::absl::functional::function_ref::FunctionRef;
use crate::lib::absl::types::span::Span;
use crate::test_::unittests::copies::lib::bit::has_single_bit;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuzzingMockStream {
    pub data_stream_fn: FunctionRef<unsafe fn(usize, *mut rt::c_void, usize)>,
    pub instruction: FuzzingMockStreamInstruction,
}

/// Instruction is used to select an implementation-specific random number
/// variate when invoking the fuzztest mock.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FuzzingMockStreamInstruction {
    /// Use the data stream to generate the random number.
    DataStreamVariate = 0,
    /// Use the LCG algorithm to generate the random number.
    LCGVariate = 1,
    /// Return the minimum value of the distribution.
    Min = 2,
    /// Return the maximum value of the distribution.
    Max = 3,
    /// Return the mean of the distribution.
    Mean = 4,
    /// Return an alternate value of the distribution. This is typically an edge
    /// case value that is unlikely to be returned by the normal distribution.
    AlternateVariate = 5,
}

impl FuzzingMockStreamInstruction {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u8) -> Self {
        if number > Self::AlternateVariate as u8 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl FuzzingMockStream {
    #[inline]
    pub unsafe fn new(
        data_stream_fn: FunctionRef<unsafe fn(usize, *mut rt::c_void, usize)>,
        instruction: FuzzingMockStreamInstruction,
    ) -> Self {
        Self { data_stream_fn, instruction }
    }

    #[inline]
    pub unsafe fn get_next_instruction(control_stream: Ptr<Span<u8>>) -> FuzzingMockStreamInstruction {
        if control_stream.empty() {
            return FuzzingMockStreamInstruction::DataStreamVariate;
        }
        let v = *control_stream.index(0);
        control_stream.remove_prefix(1);
        FuzzingMockStreamInstruction::from_raw((v as i32 % 6) as u8)
    }

    #[inline]
    pub unsafe fn instruction(&self) -> FuzzingMockStreamInstruction { self.instruction }

    #[inline]
    pub unsafe fn get_int_value_u8(&self) -> u8 {
        let mut x: u8 = 0;
        self.data_stream_fn.call_void(x.p().cast(), size_of::<u8>());
        x
    }

    #[inline]
    pub unsafe fn get_int_value_u32(&self) -> u32 {
        let mut x: u32 = 0;
        self.data_stream_fn.call_void(x.p().cast(), size_of::<u32>());
        x
    }

    #[inline]
    pub unsafe fn get_int_value_usize(&self) -> usize {
        let mut x: usize = 0;
        self.data_stream_fn.call_void(x.p().cast(), size_of::<usize>());
        x
    }

    #[inline]
    pub unsafe fn get_int_value_u16(&self) -> u16 {
        let mut x: u16 = 0;
        self.data_stream_fn.call_void(x.p().cast(), size_of::<u16>());
        x
    }

    /// Consumes bytes from the data stream to generate a random integer in the
    /// range [0, range].
    #[inline]
    pub unsafe fn get_int_value_in_range(&self, range: usize) -> i8 {
        if range == 0 {
            return 0;
        }
        let x: usize = if range <= u8::MAX as usize {
            self.get_int_value_u8() as usize
        } else if range <= u16::MAX as usize {
            self.get_int_value_u16() as usize
        } else if range <= u32::MAX as usize {
            self.get_int_value_u32() as usize
        } else {
            self.get_int_value_usize()
        };
        if range == usize::MAX || has_single_bit(range.wrapping_add(1)) {
            // range is a mask of 2^N-1
            (x & range) as i8
        } else {
            rt::rem(x, range.wrapping_add(1)) as i8
        }
    }

    #[inline]
    pub unsafe fn get_int_value_in_range_i32(&self, range: usize) -> i32 {
        if range == 0 {
            return 0;
        }
        let x: usize = if range <= u8::MAX as usize {
            self.get_int_value_u8() as usize
        } else if range <= u16::MAX as usize {
            self.get_int_value_u16() as usize
        } else if range <= u32::MAX as usize {
            self.get_int_value_u32() as usize
        } else {
            self.get_int_value_usize()
        };
        if range == usize::MAX || has_single_bit(range.wrapping_add(1)) {
            // range is a mask of 2^N-1
            (x & range) as i32
        } else {
            rt::rem(x, range.wrapping_add(1)) as i32
        }
    }

    #[inline]
    pub unsafe fn get_int_value_in_range_i64(&self, range: usize) -> i64 {
        if range == 0 {
            return 0;
        }
        let x: usize = if range <= u8::MAX as usize {
            self.get_int_value_u8() as usize
        } else if range <= u16::MAX as usize {
            self.get_int_value_u16() as usize
        } else if range <= u32::MAX as usize {
            self.get_int_value_u32() as usize
        } else {
            self.get_int_value_usize()
        };
        if range == usize::MAX || has_single_bit(range.wrapping_add(1)) {
            // range is a mask of 2^N-1
            (x & range) as i64
        } else {
            rt::rem(x, range.wrapping_add(1)) as i64
        }
    }

    #[inline]
    pub unsafe fn get_int_value_in_range_isize(&self, range: usize) -> isize {
        if range == 0 {
            return 0;
        }
        let x: usize = if range <= u8::MAX as usize {
            self.get_int_value_u8() as usize
        } else if range <= u16::MAX as usize {
            self.get_int_value_u16() as usize
        } else if range <= u32::MAX as usize {
            self.get_int_value_u32() as usize
        } else {
            self.get_int_value_usize()
        };
        if range == usize::MAX || has_single_bit(range.wrapping_add(1)) {
            // range is a mask of 2^N-1
            (x & range) as isize
        } else {
            rt::rem(x, range.wrapping_add(1)) as isize
        }
    }

    #[inline]
    pub unsafe fn get_int_value_in_range_i16(&self, range: usize) -> i16 {
        if range == 0 {
            return 0;
        }
        let x: usize = if range <= u8::MAX as usize {
            self.get_int_value_u8() as usize
        } else if range <= u16::MAX as usize {
            self.get_int_value_u16() as usize
        } else if range <= u32::MAX as usize {
            self.get_int_value_u32() as usize
        } else {
            self.get_int_value_usize()
        };
        if range == usize::MAX || has_single_bit(range.wrapping_add(1)) {
            // range is a mask of 2^N-1
            (x & range) as i16
        } else {
            rt::rem(x, range.wrapping_add(1)) as i16
        }
    }

    #[inline]
    pub unsafe fn get_int_value_in_range_u8(&self, range: usize) -> u8 {
        if range == 0 {
            return 0;
        }
        let x: usize = if range <= u8::MAX as usize {
            self.get_int_value_u8() as usize
        } else if range <= u16::MAX as usize {
            self.get_int_value_u16() as usize
        } else if range <= u32::MAX as usize {
            self.get_int_value_u32() as usize
        } else {
            self.get_int_value_usize()
        };
        if range == usize::MAX || has_single_bit(range.wrapping_add(1)) {
            // range is a mask of 2^N-1
            (x & range) as u8
        } else {
            rt::rem(x, range.wrapping_add(1)) as u8
        }
    }

    #[inline]
    pub unsafe fn get_int_value_in_range_u32(&self, range: usize) -> u32 {
        if range == 0 {
            return 0;
        }
        let x: usize = if range <= u8::MAX as usize {
            self.get_int_value_u8() as usize
        } else if range <= u16::MAX as usize {
            self.get_int_value_u16() as usize
        } else if range <= u32::MAX as usize {
            self.get_int_value_u32() as usize
        } else {
            self.get_int_value_usize()
        };
        if range == usize::MAX || has_single_bit(range.wrapping_add(1)) {
            // range is a mask of 2^N-1
            (x & range) as u32
        } else {
            rt::rem(x, range.wrapping_add(1)) as u32
        }
    }

    #[inline]
    pub unsafe fn get_int_value_in_range_u64(&self, range: usize) -> u64 {
        if range == 0 {
            return 0;
        }
        let x: usize = if range <= u8::MAX as usize {
            self.get_int_value_u8() as usize
        } else if range <= u16::MAX as usize {
            self.get_int_value_u16() as usize
        } else if range <= u32::MAX as usize {
            self.get_int_value_u32() as usize
        } else {
            self.get_int_value_usize()
        };
        if range == usize::MAX || has_single_bit(range.wrapping_add(1)) {
            // range is a mask of 2^N-1
            (x & range) as u64
        } else {
            rt::rem(x, range.wrapping_add(1)) as u64
        }
    }

    #[inline]
    pub unsafe fn get_int_value_in_range_usize(&self, range: usize) -> usize {
        if range == 0 {
            return 0;
        }
        let x: usize = if range <= u8::MAX as usize {
            self.get_int_value_u8() as usize
        } else if range <= u16::MAX as usize {
            self.get_int_value_u16() as usize
        } else if range <= u32::MAX as usize {
            self.get_int_value_u32() as usize
        } else {
            self.get_int_value_usize()
        };
        if range == usize::MAX || has_single_bit(range.wrapping_add(1)) {
            // range is a mask of 2^N-1
            x & range
        } else {
            rt::rem(x, range.wrapping_add(1))
        }
    }

    #[inline]
    pub unsafe fn get_int_value_in_range_u16(&self, range: usize) -> u16 {
        if range == 0 {
            return 0;
        }
        let x: usize = if range <= u8::MAX as usize {
            self.get_int_value_u8() as usize
        } else if range <= u16::MAX as usize {
            self.get_int_value_u16() as usize
        } else if range <= u32::MAX as usize {
            self.get_int_value_u32() as usize
        } else {
            self.get_int_value_usize()
        };
        if range == usize::MAX || has_single_bit(range.wrapping_add(1)) {
            // range is a mask of 2^N-1
            (x & range) as u16
        } else {
            rt::rem(x, range.wrapping_add(1)) as u16
        }
    }

    #[inline]
    pub unsafe fn call(&self) -> usize { self.get_int_value_usize() }
}
