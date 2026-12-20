// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/typer.h

use crate::lib::tuple::{tie_usize_ref_usize_ref_1142, tuple_u32_ref_u32_ref, tuple_usize_ref_usize_ref};
use crate::src::compiler::turboshaft::typer::WordOperationTyper;
use crate::src::compiler::turboshaft::types::WordType;
use crate::src::copies::lib::tuple::tie_u32_u32;
use crate::src::zone::zone::Zone;

impl WordOperationTyper<32> {
    /// Performs exponential widening, which means that the number of values
    /// described by the resulting type is at least doubled with respect to the
    /// {old_type}. If {new_type} is already twice the size of {old_type},
    /// {new_type} may be returned directly.
    #[inline]
    pub unsafe fn WidenExponential(
        old_type: *const WordType<32>,
        new_type: WordType<32>,
        zone: *mut Zone,
    ) -> WordType<32> {
        if WordType::<32>::turboshaft_is_any_const_cd05c(&raw const new_type) {
            return new_type;
        }
        let mut old_from: u32 = 0;
        let mut old_to: u32 = 0;
        let mut new_from: u32 = 0;
        let mut new_to: u32 = 0;
        if WordType::<32>::is_set(old_type) {
            let old_size = WordType::<32>::set_size(old_type) as u32;
            if WordType::<32>::is_set(&raw const new_type) {
                let new_size = WordType::<32>::set_size(&raw const new_type) as u32;
                if new_size >= 2u32.wrapping_mul(old_size) {
                    return new_type;
                }
                tuple_u32_ref_u32_ref::op_assign_u32_u32_0(
                    &mut tie_u32_u32(&raw mut new_from, &raw mut new_to),
                    &mut Self::MakeRange(&raw const new_type),
                );
            } else {
                tuple_u32_ref_u32_ref::op_assign_u32_u32_0(
                    &mut tie_u32_u32(&raw mut new_from, &raw mut new_to),
                    &mut WordType::<32>::range::<u32>(&raw const new_type),
                );
            }
            if Self::distance_u32(new_from, new_to) >= 2u32.wrapping_mul(old_size) {
                return WordType::<32>::Range(new_from, new_to, zone);
            }
            tuple_u32_ref_u32_ref::op_assign_u32_u32_0(
                &mut tie_u32_u32(&raw mut old_from, &raw mut old_to),
                &mut Self::MakeRange(old_type),
            );
        } else {
            tuple_u32_ref_u32_ref::op_assign_u32_u32_0(
                &mut tie_u32_u32(&raw mut old_from, &raw mut old_to),
                &mut WordType::<32>::range::<u32>(old_type),
            );
            if WordType::<32>::is_set(&raw const new_type) {
                tuple_u32_ref_u32_ref::op_assign_u32_u32_0(
                    &mut tie_u32_u32(&raw mut new_from, &raw mut new_to),
                    &mut Self::MakeRange(&raw const new_type),
                );
            } else {
                tuple_u32_ref_u32_ref::op_assign_u32_u32_0(
                    &mut tie_u32_u32(&raw mut new_from, &raw mut new_to),
                    &mut WordType::<32>::range::<u32>(&raw const new_type),
                );
            }
        }
        // If the old type is already quite large, we go to full range.
        if Self::distance_u32(old_from, old_to) >= u32::MAX / 4 {
            return WordType::<32>::turboshaft_Any_a89b2();
        }
        let min_size: u32 = 2u32.wrapping_mul(Self::distance_u32(old_from, old_to).wrapping_add(1));
        if Self::distance_u32(new_from, new_to) >= min_size {
            return WordType::<32>::Range(new_from, new_to, zone);
        }
        // If old is wrapping (and so is new).
        if Self::is_wrapping_u32(old_from, old_to) {
            if new_from < old_from {
                // We widen the `from` (although `to` might have grown, too).
                let result_from: u32 = u32::MAX.wrapping_sub(min_size.wrapping_sub(new_to));
                return WordType::<32>::Range(result_from, new_to, zone);
            } else {
                // We widen the `to`.
                let result_to = min_size.wrapping_sub(u32::MAX.wrapping_sub(new_from));
                return WordType::<32>::Range(new_from, result_to, zone);
            }
        }
        // If old is not wrapping, but new is.
        if Self::is_wrapping_u32(new_from, new_to) {
            if new_to < old_to {
                // If wrapping was caused by to growing over max, grow `to` further
                // (although `from` might have grown, too).
                let result_to = min_size.wrapping_sub(u32::MAX.wrapping_sub(new_from));
                return WordType::<32>::Range(new_from, result_to, zone);
            } else {
                // If wrapping was caused by `from` growing below 0, grow `from`
                // further.
                let result_from: u32 = u32::MAX.wrapping_sub(min_size.wrapping_sub(new_to));
                return WordType::<32>::Range(result_from, new_to, zone);
            }
        }
        // Neither old nor new is wrapping.
        if new_from < old_from {
            // Check if we can widen the `from`.
            if new_to >= min_size {
                // We can decrease `from` without going below 0.
                let result_from = new_to.wrapping_sub(min_size);
                WordType::<32>::Range(result_from, new_to, zone)
            } else {
                // We cannot grow `from` enough, so we also have to grow `to`.
                WordType::<32>::Range(0, min_size, zone)
            }
        } else {
            // Check if we can widen the `to`.
            if new_from <= u32::MAX.wrapping_sub(min_size) {
                // We can increase `to` without going above max.
                let result_to = new_from.wrapping_add(min_size);
                WordType::<32>::Range(new_from, result_to, zone)
            } else {
                // We cannot grow `to` enough, so we also have to grow `from`.
                WordType::<32>::Range(u32::MAX.wrapping_sub(min_size), u32::MAX, zone)
            }
        }
    }
}

impl WordOperationTyper<64> {
    #[inline]
    pub unsafe fn WidenExponential_Word64Type_ref(
        old_type: *const WordType<64>,
        new_type: WordType<64>,
        zone: *mut Zone,
    ) -> WordType<64> {
        if WordType::<64>::turboshaft_is_any_const_28c95(&raw const new_type) {
            return new_type;
        }
        let mut old_from: usize = 0;
        let mut old_to: usize = 0;
        let mut new_from: usize = 0;
        let mut new_to: usize = 0;
        if WordType::<64>::is_set(old_type) {
            let old_size = WordType::<64>::set_size(old_type) as usize;
            if WordType::<64>::is_set(&raw const new_type) {
                let new_size = WordType::<64>::set_size(&raw const new_type) as usize;
                if new_size >= 2usize.wrapping_mul(old_size) {
                    return new_type;
                }
                tuple_usize_ref_usize_ref::op_assign_pair_usize_usize_ref(
                    &mut tie_usize_ref_usize_ref_1142(&raw mut new_from, &raw mut new_to),
                    &mut Self::MakeRange_Word64Type_ref(&raw const new_type),
                );
            } else {
                tuple_usize_ref_usize_ref::op_assign_pair_usize_usize_ref(
                    &mut tie_usize_ref_usize_ref_1142(&raw mut new_from, &raw mut new_to),
                    &mut WordType::<64>::range::<usize>(&raw const new_type),
                );
            }
            if Self::distance_usize(new_from, new_to) >= 2usize.wrapping_mul(old_size) {
                return WordType::<64>::Range_usize(new_from, new_to, zone);
            }
            tuple_usize_ref_usize_ref::op_assign_pair_usize_usize_ref(
                &mut tie_usize_ref_usize_ref_1142(&raw mut old_from, &raw mut old_to),
                &mut Self::MakeRange_Word64Type_ref(old_type),
            );
        } else {
            tuple_usize_ref_usize_ref::op_assign_pair_usize_usize_ref(
                &mut tie_usize_ref_usize_ref_1142(&raw mut old_from, &raw mut old_to),
                &mut WordType::<64>::range::<usize>(old_type),
            );
            if WordType::<64>::is_set(&raw const new_type) {
                tuple_usize_ref_usize_ref::op_assign_pair_usize_usize_ref(
                    &mut tie_usize_ref_usize_ref_1142(&raw mut new_from, &raw mut new_to),
                    &mut Self::MakeRange_Word64Type_ref(&raw const new_type),
                );
            } else {
                tuple_usize_ref_usize_ref::op_assign_pair_usize_usize_ref(
                    &mut tie_usize_ref_usize_ref_1142(&raw mut new_from, &raw mut new_to),
                    &mut WordType::<64>::range::<usize>(&raw const new_type),
                );
            }
        }
        // If the old type is already quite large, we go to full range.
        if Self::distance_usize(old_from, old_to) >= usize::MAX / 4 {
            return WordType::<64>::turboshaft_Any_2fdb6();
        }
        let min_size: usize = 2usize.wrapping_mul(Self::distance_usize(old_from, old_to).wrapping_add(1));
        if Self::distance_usize(new_from, new_to) >= min_size {
            return WordType::<64>::Range_usize(new_from, new_to, zone);
        }
        // If old is wrapping (and so is new).
        if Self::is_wrapping_usize(old_from, old_to) {
            if new_from < old_from {
                // We widen the `from` (although `to` might have grown, too).
                let result_from: usize = usize::MAX.wrapping_sub(min_size.wrapping_sub(new_to));
                return WordType::<64>::Range_usize(result_from, new_to, zone);
            } else {
                // We widen the `to`.
                let result_to = min_size.wrapping_sub(usize::MAX.wrapping_sub(new_from));
                return WordType::<64>::Range_usize(new_from, result_to, zone);
            }
        }
        // If old is not wrapping, but new is.
        if Self::is_wrapping_usize(new_from, new_to) {
            if new_to < old_to {
                // If wrapping was caused by to growing over max, grow `to` further
                // (although `from` might have grown, too).
                let result_to = min_size.wrapping_sub(usize::MAX.wrapping_sub(new_from));
                return WordType::<64>::Range_usize(new_from, result_to, zone);
            } else {
                // If wrapping was caused by `from` growing below 0, grow `from`
                // further.
                let result_from: usize = usize::MAX.wrapping_sub(min_size.wrapping_sub(new_to));
                return WordType::<64>::Range_usize(result_from, new_to, zone);
            }
        }
        // Neither old nor new is wrapping.
        if new_from < old_from {
            // Check if we can widen the `from`.
            if new_to >= min_size {
                // We can decrease `from` without going below 0.
                let result_from = new_to.wrapping_sub(min_size);
                WordType::<64>::Range_usize(result_from, new_to, zone)
            } else {
                // We cannot grow `from` enough, so we also have to grow `to`.
                WordType::<64>::Range_usize(0, min_size, zone)
            }
        } else {
            // Check if we can widen the `to`.
            if new_from <= usize::MAX.wrapping_sub(min_size) {
                // We can increase `to` without going above max.
                let result_to = new_from.wrapping_add(min_size);
                WordType::<64>::Range_usize(new_from, result_to, zone)
            } else {
                // We cannot grow `to` enough, so we also have to grow `from`.
                WordType::<64>::Range_usize(usize::MAX.wrapping_sub(min_size), usize::MAX, zone)
            }
        }
    }
}
