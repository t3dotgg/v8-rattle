// Copyright 2017 The Abseil Authors.
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//      https://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// From third_party/abseil-cpp/absl/random/internal/traits.h

use crate::test_::unittests::copies::lib::bit;
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn bit_width_u8(v: u8) -> i32 {
    // Workaround for bit_width not supporting int128.
    // Don't hardcode `64` to make sure this code does not trigger compiler
    // warnings in smaller types.
    let half_bits = (size_of::<u8>() * 8 / 2) as i32;
    if size_of::<u8>() == 16 && (v as i32).wrapping_shr(half_bits as u32) != 0 {
        bit::bit_width_usize((v as i32).wrapping_shr(half_bits as u32) as usize).wrapping_add(half_bits)
    } else {
        bit::bit_width_usize(v as usize)
    }
}

pub unsafe fn bit_width_u32(v: u32) -> i32 {
    // Workaround for bit_width not supporting int128.
    // Don't hardcode `64` to make sure this code does not trigger compiler
    // warnings in smaller types.
    let half_bits = (size_of::<u32>() * 8 / 2) as i32;
    if size_of::<u32>() == 16 && v.wrapping_shr(half_bits as u32) != 0 {
        bit::bit_width_usize(v.wrapping_shr(half_bits as u32) as usize).wrapping_add(half_bits)
    } else {
        bit::bit_width_usize(v as usize)
    }
}

pub unsafe fn bit_width_usize(v: usize) -> i32 {
    // Workaround for bit_width not supporting int128.
    // Don't hardcode `64` to make sure this code does not trigger compiler
    // warnings in smaller types.
    let half_bits = (size_of::<usize>() * 8 / 2) as i32;
    if size_of::<usize>() == 16 && v.wrapping_shr(half_bits as u32) != 0 {
        bit::bit_width_usize(v.wrapping_shr(half_bits as u32)).wrapping_add(half_bits)
    } else {
        bit::bit_width_usize(v)
    }
}

pub unsafe fn bit_width_u16(v: u16) -> i32 {
    // Workaround for bit_width not supporting int128.
    // Don't hardcode `64` to make sure this code does not trigger compiler
    // warnings in smaller types.
    let half_bits = (size_of::<u16>() * 8 / 2) as i32;
    if size_of::<u16>() == 16 && (v as i32).wrapping_shr(half_bits as u32) != 0 {
        bit::bit_width_usize((v as i32).wrapping_shr(half_bits as u32) as usize).wrapping_add(half_bits)
    } else {
        bit::bit_width_usize(v as usize)
    }
}
