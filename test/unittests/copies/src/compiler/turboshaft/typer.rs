// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/typer.h

use crate::lib::tuple::tuple_usize_ref_usize_ref;
use crate::src::compiler::turboshaft::typer::{WordOperationTyper_32, WordOperationTyper_64};
use crate::src::compiler::turboshaft::types::{Word32Type, Word64Type};
use crate::src::copies::lib::tuple::{tie_u32_u32, tie_usize_usize, tuple_u32_ref_u32_ref};
use crate::src::zone::zone::Zone;

impl WordOperationTyper_32 {
    // Performs exponential widening, which means that the number of values
    // described by the resulting type is at least doubled with respect to the
    // {old_type}. If {new_type} is already twice the size of {old_type},
    // {new_type} may be returned directly.
    #[inline]
    pub unsafe fn WidenExponential(old_type: *const Word32Type, new_type: Word32Type, zone: *mut Zone) -> Word32Type {
        if Word32Type::is_any(&raw const new_type) {
            return new_type;
        }
        let mut old_from: u32 = 0;
        let mut old_to: u32 = 0;
        let mut new_from: u32 = 0;
        let mut new_to: u32 = 0;
        if Word32Type::is_set(old_type) {
            let old_size = Word32Type::set_size(old_type) as u32;
            if Word32Type::is_set(&raw const new_type) {
                let new_size = Word32Type::set_size(&raw const new_type) as u32;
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
                    &mut Word32Type::range(&raw const new_type),
                );
            }
            if Self::distance_u32(new_from, new_to) >= 2u32.wrapping_mul(old_size) {
                return Word32Type::Range(new_from, new_to, zone);
            }
            tuple_u32_ref_u32_ref::op_assign_u32_u32_0(
                &mut tie_u32_u32(&raw mut old_from, &raw mut old_to),
                &mut Self::MakeRange(old_type),
            );
        } else {
            tuple_u32_ref_u32_ref::op_assign_u32_u32_0(
                &mut tie_u32_u32(&raw mut old_from, &raw mut old_to),
                &mut Word32Type::range(old_type),
            );
            if Word32Type::is_set(&raw const new_type) {
                tuple_u32_ref_u32_ref::op_assign_u32_u32_0(
                    &mut tie_u32_u32(&raw mut new_from, &raw mut new_to),
                    &mut Self::MakeRange(&raw const new_type),
                );
            } else {
                tuple_u32_ref_u32_ref::op_assign_u32_u32_0(
                    &mut tie_u32_u32(&raw mut new_from, &raw mut new_to),
                    &mut Word32Type::range(&raw const new_type),
                );
            }
        }
        // If the old type is already quite large, we go to full range.
        if Self::distance_u32(old_from, old_to) >= u32::MAX / 4 {
            return Word32Type::Any();
        }
        let min_size: u32 = 2u32.wrapping_mul(Self::distance_u32(old_from, old_to).wrapping_add(1));
        if Self::distance_u32(new_from, new_to) >= min_size {
            return Word32Type::Range(new_from, new_to, zone);
        }
        // If old is wrapping (and so is new).
        if Self::is_wrapping_u32(old_from, old_to) {
            if new_from < old_from {
                let result_from: u32 = u32::MAX.wrapping_sub(min_size.wrapping_sub(new_to));
                return Word32Type::Range(result_from, new_to, zone);
            } else {
                let result_to: u32 = min_size.wrapping_sub(u32::MAX.wrapping_sub(new_from));
                return Word32Type::Range(new_from, result_to, zone);
            }
        }
        // If old is not wrapping, but new is.
        if Self::is_wrapping_u32(new_from, new_to) {
            if new_to < old_to {
                let result_to: u32 = min_size.wrapping_sub(u32::MAX.wrapping_sub(new_from));
                return Word32Type::Range(new_from, result_to, zone);
            } else {
                let result_from: u32 = u32::MAX.wrapping_sub(min_size.wrapping_sub(new_to));
                return Word32Type::Range(result_from, new_to, zone);
            }
        }
        // Neither old nor new is wrapping.
        if new_from < old_from {
            // Check if we can widen the `from`.
            if new_to >= min_size {
                // We can decrease `from` without going below 0.
                let result_from: u32 = new_to.wrapping_sub(min_size);
                Word32Type::Range(result_from, new_to, zone)
            } else {
                // We cannot grow `from` enough, so we also have to grow `to`.
                Word32Type::Range(0, min_size, zone)
            }
        } else {
            // Check if we can widen the `to`.
            if new_from <= u32::MAX.wrapping_sub(min_size) {
                // We can increase `to` without going above max.
                let result_to: u32 = new_from.wrapping_add(min_size);
                Word32Type::Range(new_from, result_to, zone)
            } else {
                // We cannot grow `to` enough, so we also have to grow `from`.
                Word32Type::Range(u32::MAX.wrapping_sub(min_size), u32::MAX, zone)
            }
        }
    }
}

impl WordOperationTyper_64 {
    #[inline]
    pub unsafe fn WidenExponential(old_type: *const Word64Type, new_type: Word64Type, zone: *mut Zone) -> Word64Type {
        if Word64Type::is_any(&raw const new_type) {
            return new_type;
        }
        let mut old_from: usize = 0;
        let mut old_to: usize = 0;
        let mut new_from: usize = 0;
        let mut new_to: usize = 0;
        if Word64Type::is_set(old_type) {
            let old_size = Word64Type::set_size(old_type) as usize;
            if Word64Type::is_set(&raw const new_type) {
                let new_size = Word64Type::set_size(&raw const new_type) as usize;
                if new_size >= 2usize.wrapping_mul(old_size) {
                    return new_type;
                }
                tuple_usize_ref_usize_ref::__Cr_op_assign_usize_usize_0_pair_usize_usize_ref_924_64494(
                    &mut tie_usize_usize(&raw mut new_from, &raw mut new_to),
                    &mut Self::MakeRange(&raw const new_type),
                );
            } else {
                tuple_usize_ref_usize_ref::__Cr_op_assign_usize_usize_0_pair_usize_usize_ref_924_64494(
                    &mut tie_usize_usize(&raw mut new_from, &raw mut new_to),
                    &mut Word64Type::range(&raw const new_type),
                );
            }
            if Self::distance_usize(new_from, new_to) >= 2usize.wrapping_mul(old_size) {
                return Word64Type::Range(new_from, new_to, zone);
            }
            tuple_usize_ref_usize_ref::__Cr_op_assign_usize_usize_0_pair_usize_usize_ref_924_64494(
                &mut tie_usize_usize(&raw mut old_from, &raw mut old_to),
                &mut Self::MakeRange(old_type),
            );
        } else {
            tuple_usize_ref_usize_ref::__Cr_op_assign_usize_usize_0_pair_usize_usize_ref_924_64494(
                &mut tie_usize_usize(&raw mut old_from, &raw mut old_to),
                &mut Word64Type::range(old_type),
            );
            if Word64Type::is_set(&raw const new_type) {
                tuple_usize_ref_usize_ref::__Cr_op_assign_usize_usize_0_pair_usize_usize_ref_924_64494(
                    &mut tie_usize_usize(&raw mut new_from, &raw mut new_to),
                    &mut Self::MakeRange(&raw const new_type),
                );
            } else {
                tuple_usize_ref_usize_ref::__Cr_op_assign_usize_usize_0_pair_usize_usize_ref_924_64494(
                    &mut tie_usize_usize(&raw mut new_from, &raw mut new_to),
                    &mut Word64Type::range(&raw const new_type),
                );
            }
        }
        // If the old type is already quite large, we go to full range.
        if Self::distance_usize(old_from, old_to) >= usize::MAX / 4 {
            return Word64Type::Any();
        }
        let min_size: usize = 2usize.wrapping_mul(Self::distance_usize(old_from, old_to).wrapping_add(1));
        if Self::distance_usize(new_from, new_to) >= min_size {
            return Word64Type::Range(new_from, new_to, zone);
        }
        // If old is wrapping (and so is new).
        if Self::is_wrapping_usize(old_from, old_to) {
            if new_from < old_from {
                let result_from: usize = usize::MAX.wrapping_sub(min_size.wrapping_sub(new_to));
                return Word64Type::Range(result_from, new_to, zone);
            } else {
                let result_to: usize = min_size.wrapping_sub(usize::MAX.wrapping_sub(new_from));
                return Word64Type::Range(new_from, result_to, zone);
            }
        }
        // If old is not wrapping, but new is.
        if Self::is_wrapping_usize(new_from, new_to) {
            if new_to < old_to {
                let result_to: usize = min_size.wrapping_sub(usize::MAX.wrapping_sub(new_from));
                return Word64Type::Range(new_from, result_to, zone);
            } else {
                let result_from: usize = usize::MAX.wrapping_sub(min_size.wrapping_sub(new_to));
                return Word64Type::Range(result_from, new_to, zone);
            }
        }
        // Neither old nor new is wrapping.
        if new_from < old_from {
            // Check if we can widen the `from`.
            if new_to >= min_size {
                // We can decrease `from` without going below 0.
                let result_from: usize = new_to.wrapping_sub(min_size);
                Word64Type::Range(result_from, new_to, zone)
            } else {
                // We cannot grow `from` enough, so we also have to grow `to`.
                Word64Type::Range(0, min_size, zone)
            }
        } else {
            // Check if we can widen the `to`.
            if new_from <= usize::MAX.wrapping_sub(min_size) {
                // We can increase `to` without going above max.
                let result_to: usize = new_from.wrapping_add(min_size);
                Word64Type::Range(new_from, result_to, zone)
            } else {
                // We cannot grow `to` enough, so we also have to grow `from`.
                Word64Type::Range(usize::MAX.wrapping_sub(min_size), usize::MAX, zone)
            }
        }
    }
}
