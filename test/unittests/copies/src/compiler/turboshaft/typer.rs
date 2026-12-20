// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/typer.h

use crate::lib::utility::pair;
use crate::src::compiler::turboshaft::typer::WordOperationTyper;
use crate::src::compiler::turboshaft::types::{Word32Type, Word64Type};
use crate::src::zone::zone::Zone;

impl WordOperationTyper<32> {
    /// Performs exponential widening, which means that the number of values
    /// described by the resulting type is at least doubled with respect to the
    /// {old_type}. If {new_type} is already twice the size of {old_type},
    /// {new_type} may be returned directly.
    #[inline]
    pub unsafe fn widen_exponential(old_type: *const Word32Type, new_type: Word32Type, zone: *mut Zone) -> Word32Type {
        if Word32Type::is_any(&raw const new_type) {
            return new_type;
        }
        let old_from: u32;
        let old_to: u32;
        let new_from: u32;
        let new_to: u32;
        if Word32Type::is_set(old_type) {
            let old_size = Word32Type::set_size(old_type) as u32;
            if Word32Type::is_set(&raw const new_type) {
                let new_size = Word32Type::set_size(&raw const new_type) as u32;
                if new_size >= 2u32.wrapping_mul(old_size) {
                    return new_type;
                }
                pair { first: new_from, second: new_to } = Self::make_range::<u32>(&raw const new_type);
            } else {
                // DCHECK(new_type.is_range());
                pair { first: new_from, second: new_to } = Word32Type::range::<u32>(&raw const new_type);
            }
            if Self::distance_from(new_from, new_to) >= 2u32.wrapping_mul(old_size) {
                return Word32Type::range_with_from(new_from, new_to, zone);
            }
            pair { first: old_from, second: old_to } = Self::make_range::<u32>(old_type);
        } else {
            // DCHECK(old_type.is_range());
            pair { first: old_from, second: old_to } = Word32Type::range::<u32>(old_type);
            if Word32Type::is_set(&raw const new_type) {
                pair { first: new_from, second: new_to } = Self::make_range::<u32>(&raw const new_type);
            } else {
                // DCHECK(new_type.is_range());
                pair { first: new_from, second: new_to } = Word32Type::range::<u32>(&raw const new_type);
            }
        }
        // If the old type is already quite large, we go to full range.
        if Self::distance_from(old_from, old_to) >= u32::MAX / 4 {
            return Word32Type::any();
        }
        let min_size: u32 = 2u32.wrapping_mul(Self::distance_from(old_from, old_to).wrapping_add(1));
        if Self::distance_from(new_from, new_to) >= min_size {
            return Word32Type::range_with_from(new_from, new_to, zone);
        }
        // If old is wrapping (and so is new).
        if Self::is_wrapping_from(old_from, old_to) {
            // DCHECK(is_wrapping(new_from, new_to));
            if new_from < old_from {
                // DCHECK_LE(old_to, new_to);
                // We widen the `from` (although `to` might have grown, too).
                // DCHECK_LT(new_to, min_size);
                let result_from: u32 = u32::MAX.wrapping_sub(min_size.wrapping_sub(new_to));
                // DCHECK_LT(result_from, new_from);
                // DCHECK_LE(min_size, distance(result_from, new_to));
                return Word32Type::range_with_from(result_from, new_to, zone);
            } else {
                // DCHECK_EQ(old_from, new_from);
                // We widen the `to`.
                // DCHECK_LT(std::numeric_limits<word_t>::max() - new_from, min_size);
                let result_to = min_size.wrapping_sub(u32::MAX.wrapping_sub(new_from));
                // DCHECK_GT(result_to, new_to);
                // DCHECK_LE(min_size, distance(new_from, result_to));
                return Word32Type::range_with_from(new_from, result_to, zone);
            }
        }
        // If old is not wrapping, but new is.
        if Self::is_wrapping_from(new_from, new_to) {
            if new_to < old_to {
                // If wrapping was caused by to growing over max, grow `to` further
                // (although `from` might have grown, too).
                // DCHECK_LT(std::numeric_limits<word_t>::max() - new_from, min_size);
                let result_to = min_size.wrapping_sub(u32::MAX.wrapping_sub(new_from));
                // DCHECK_LT(new_to, result_to);
                return Word32Type::range_with_from(new_from, result_to, zone);
            } else {
                // DCHECK_LT(old_from, new_from);
                // If wrapping was caused by `from` growing below 0, grow `from`
                // further.
                // DCHECK_LT(new_to, min_size);
                let result_from: u32 = u32::MAX.wrapping_sub(min_size.wrapping_sub(new_to));
                // DCHECK_LT(result_from, new_from);
                return Word32Type::range_with_from(result_from, new_to, zone);
            }
        }
        // Neither old nor new is wrapping.
        if new_from < old_from {
            // DCHECK_LE(old_to, new_to);
            // Check if we can widen the `from`.
            if new_to >= min_size {
                // We can decrease `from` without going below 0.
                let result_from = new_to.wrapping_sub(min_size);
                // DCHECK_LT(result_from, new_from);
                Word32Type::range_with_from(result_from, new_to, zone)
            } else {
                // We cannot grow `from` enough, so we also have to grow `to`.
                Word32Type::range_with_from(0, min_size, zone)
            }
        } else {
            // DCHECK_EQ(old_from, new_from);
            // Check if we can widen the `to`.
            if new_from <= u32::MAX.wrapping_sub(min_size) {
                // We can increase `to` without going above max.
                let result_to = new_from.wrapping_add(min_size);
                // DCHECK_GT(result_to, new_to);
                Word32Type::range_with_from(new_from, result_to, zone)
            } else {
                // We cannot grow `to` enough, so we also have to grow `from`.
                Word32Type::range_with_from(u32::MAX.wrapping_sub(min_size), u32::MAX, zone)
            }
        }
    }
}

impl WordOperationTyper<64> {
    #[inline]
    pub unsafe fn widen_exponential(old_type: *const Word64Type, new_type: Word64Type, zone: *mut Zone) -> Word64Type {
        if Word64Type::is_any(&raw const new_type) {
            return new_type;
        }
        let old_from: usize;
        let old_to: usize;
        let new_from: usize;
        let new_to: usize;
        if Word64Type::is_set(old_type) {
            let old_size = Word64Type::set_size(old_type) as usize;
            if Word64Type::is_set(&raw const new_type) {
                let new_size = Word64Type::set_size(&raw const new_type) as usize;
                if new_size >= 2usize.wrapping_mul(old_size) {
                    return new_type;
                }
                pair { first: new_from, second: new_to } = Self::make_range::<usize>(&raw const new_type);
            } else {
                // DCHECK(new_type.is_range());
                pair { first: new_from, second: new_to } = Word64Type::range::<usize>(&raw const new_type);
            }
            if Self::distance_from(new_from, new_to) >= 2usize.wrapping_mul(old_size) {
                return Word64Type::range_with_from(new_from, new_to, zone);
            }
            pair { first: old_from, second: old_to } = Self::make_range::<usize>(old_type);
        } else {
            // DCHECK(old_type.is_range());
            pair { first: old_from, second: old_to } = Word64Type::range::<usize>(old_type);
            if Word64Type::is_set(&raw const new_type) {
                pair { first: new_from, second: new_to } = Self::make_range::<usize>(&raw const new_type);
            } else {
                // DCHECK(new_type.is_range());
                pair { first: new_from, second: new_to } = Word64Type::range::<usize>(&raw const new_type);
            }
        }
        // If the old type is already quite large, we go to full range.
        if Self::distance_from(old_from, old_to) >= usize::MAX / 4 {
            return Word64Type::any();
        }
        let min_size: usize = 2usize.wrapping_mul(Self::distance_from(old_from, old_to).wrapping_add(1));
        if Self::distance_from(new_from, new_to) >= min_size {
            return Word64Type::range_with_from(new_from, new_to, zone);
        }
        // If old is wrapping (and so is new).
        if Self::is_wrapping_from(old_from, old_to) {
            // DCHECK(is_wrapping(new_from, new_to));
            if new_from < old_from {
                // DCHECK_LE(old_to, new_to);
                // We widen the `from` (although `to` might have grown, too).
                // DCHECK_LT(new_to, min_size);
                let result_from: usize = usize::MAX.wrapping_sub(min_size.wrapping_sub(new_to));
                // DCHECK_LT(result_from, new_from);
                // DCHECK_LE(min_size, distance(result_from, new_to));
                return Word64Type::range_with_from(result_from, new_to, zone);
            } else {
                // DCHECK_EQ(old_from, new_from);
                // We widen the `to`.
                // DCHECK_LT(std::numeric_limits<word_t>::max() - new_from, min_size);
                let result_to = min_size.wrapping_sub(usize::MAX.wrapping_sub(new_from));
                // DCHECK_GT(result_to, new_to);
                // DCHECK_LE(min_size, distance(new_from, result_to));
                return Word64Type::range_with_from(new_from, result_to, zone);
            }
        }
        // If old is not wrapping, but new is.
        if Self::is_wrapping_from(new_from, new_to) {
            if new_to < old_to {
                // If wrapping was caused by to growing over max, grow `to` further
                // (although `from` might have grown, too).
                // DCHECK_LT(std::numeric_limits<word_t>::max() - new_from, min_size);
                let result_to = min_size.wrapping_sub(usize::MAX.wrapping_sub(new_from));
                // DCHECK_LT(new_to, result_to);
                return Word64Type::range_with_from(new_from, result_to, zone);
            } else {
                // DCHECK_LT(old_from, new_from);
                // If wrapping was caused by `from` growing below 0, grow `from`
                // further.
                // DCHECK_LT(new_to, min_size);
                let result_from: usize = usize::MAX.wrapping_sub(min_size.wrapping_sub(new_to));
                // DCHECK_LT(result_from, new_from);
                return Word64Type::range_with_from(result_from, new_to, zone);
            }
        }
        // Neither old nor new is wrapping.
        if new_from < old_from {
            // DCHECK_LE(old_to, new_to);
            // Check if we can widen the `from`.
            if new_to >= min_size {
                // We can decrease `from` without going below 0.
                let result_from = new_to.wrapping_sub(min_size);
                // DCHECK_LT(result_from, new_from);
                Word64Type::range_with_from(result_from, new_to, zone)
            } else {
                // We cannot grow `from` enough, so we also have to grow `to`.
                Word64Type::range_with_from(0, min_size, zone)
            }
        } else {
            // DCHECK_EQ(old_from, new_from);
            // Check if we can widen the `to`.
            if new_from <= usize::MAX.wrapping_sub(min_size) {
                // We can increase `to` without going above max.
                let result_to = new_from.wrapping_add(min_size);
                // DCHECK_GT(result_to, new_to);
                Word64Type::range_with_from(new_from, result_to, zone)
            } else {
                // We cannot grow `to` enough, so we also have to grow `from`.
                Word64Type::range_with_from(usize::MAX.wrapping_sub(min_size), usize::MAX, zone)
            }
        }
    }
}
