// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/bigint/fromstring.cc

use crate::src::bigint::bigint::{
    DIGIT_BITS, Digits, FROM_STRING_LARGE_THRESHOLD, FromStringAccumulator, GrowableDigitsVector, Processor, RWDigits,
    Status, WritableDigitReference, add, bit_length, compare, digit_add2, digit_mul, multiply_single,
};
use crate::src::bigint::bigint_internal::{ProcessorImpl, Storage};
use crate::src::bigint::util::is_power_of_two;
use crate::src::bigint::vector_arithmetic::add_and_return_overflow;

impl ProcessorImpl {
    /// The classic algorithm: for every part, multiply the accumulator with
    /// the appropriate multiplier, and add the part. O(n²) overall.
    pub unsafe fn from_string_classic(this: *mut Self, mut z: RWDigits, accumulator: *mut FromStringAccumulator) {
        // We always have at least one part to process.
        WritableDigitReference::assign(&mut RWDigits::index(&raw mut z, 0), (*accumulator).stack_parts[0]);
        let mut already_set = RWDigits::with_src(z, 0, 1);
        let mut i: u32 = 1;
        while i < Digits::len(&raw mut z.base) {
            WritableDigitReference::assign(&mut RWDigits::index(&raw mut z, i), 0);
            i += 1;
        }
        // The {FromStringAccumulator} uses stack-allocated storage for the first
        // few parts; if heap storage is used at all then all parts are copied there.
        let num_stack_parts = (*accumulator).stack_parts_used;
        if num_stack_parts == 1 {
            return;
        }
        let heap_parts = &raw const (*accumulator).heap_parts;
        let num_heap_parts = GrowableDigitsVector::size(heap_parts) as u32;
        // All multipliers are the same, except possibly for the last.
        let max_multiplier = (*accumulator).max_multiplier;
        if num_heap_parts == 0 {
            for i in 1..num_stack_parts.wrapping_sub(1) {
                multiply_single(z, already_set.base, max_multiplier);
                add(z, *(&raw mut (*accumulator).stack_parts as *mut usize).offset(i as isize));
                RWDigits::set_len(&raw mut already_set, Digits::len(&raw mut already_set.base).wrapping_add(1));
            }
            multiply_single(z, already_set.base, (*accumulator).last_multiplier);
            add(
                z,
                *(&raw mut (*accumulator).stack_parts as *mut usize).offset(num_stack_parts.wrapping_sub(1) as isize),
            );
            return;
        }
        // Parts are stored on the heap.
        for i in 1..num_heap_parts - 1 {
            multiply_single(z, already_set.base, max_multiplier);
            add(z, GrowableDigitsVector::index(&raw const (*accumulator).heap_parts, i as usize));
            RWDigits::set_len(&raw mut already_set, Digits::len(&raw mut already_set.base).wrapping_add(1));
        }
        multiply_single(z, already_set.base, (*accumulator).last_multiplier);
        add(z, GrowableDigitsVector::back(&raw const (*accumulator).heap_parts));
    }

    /// The fast algorithm: combine parts in a balanced-binary-tree like order:
    /// Multiply-and-add neighboring pairs of parts, then loop, until only one
    /// part is left. The benefit is that the multiplications will have inputs of
    /// similar sizes, which makes them amenable to fast multiplication algorithms.
    /// We have to do more multiplications than the classic algorithm though,
    /// because we also have to multiply the multipliers.
    /// Optimizations:
    /// - We can skip the multiplier for the first part, because we never need it.
    /// - Most multipliers are the same; we can avoid repeated multiplications and
    ///   just copy the previous result. (In theory we could even de-dupe them, but
    ///   as the parts/multipliers grow, we'll need most of the memory anyway.)
    ///   Copied results are marked with a * below.
    /// - We can reuse memory using a system of three buffers whose usage rotates:
    ///   - one is considered empty, and is overwritten with the new parts,
    ///   - one holds the multipliers (and will be "empty" in the next round), and
    ///   - one initially holds the parts and is overwritten with the new multipliers
    ///   Parts and multipliers both grow in each iteration, and get fewer, so we
    ///   use the space of two adjacent old chunks for one new chunk.
    ///   Since the {heap_parts} vector has the right size, we can use that memory.
    ///   {Z} is also big enough, but it's convenient to let only the last round
    ///   write into it, so the result always ends up in the right place without
    ///   needing another copy. So we need to allocate two scratch vectors.
    /// - We don't have to keep track of the positions and sizes of the chunks,
    ///   because we can deduce their precise placement from the iteration index.
    ///
    /// Example, assuming digit_t is 4 bits, fitting one decimal digit:
    /// Initial state:
    /// parts:        1  2  3  4  5  6  7  8  9  0  1  2  3  4  5
    /// multipliers: 10 10 10 10 10 10 10 10 10 10 10 10 10 10 10
    /// After the first iteration of the outer loop:
    /// parts:         12    34    56    78    90    12    34    5
    /// multipliers:        100  *100  *100  *100  *100  *100   10
    /// After the second iteration:
    /// parts:         1234        5678        9012        345
    /// multipliers:              10000      *10000       1000
    /// After the third iteration:
    /// parts:         12345678                9012345
    /// multipliers:                          10000000
    /// And then there's an obvious last iteration.
    pub unsafe fn from_string_large(this: *mut Self, mut z: RWDigits, accumulator: *mut FromStringAccumulator) {
        let mut num_parts = GrowableDigitsVector::size(&raw const (*accumulator).heap_parts) as u32;
        let mut parts = RWDigits::new(GrowableDigitsVector::data(&raw mut (*accumulator).heap_parts), num_parts);
        rt::scoped!(
            Storage,
            temp_storage = Storage::new(num_parts.wrapping_mul(2), Processor::platform(this as *mut Processor))
        );
        let mut multipliers = RWDigits::new(Storage::get(&raw mut temp_storage), num_parts);
        let mut temp = RWDigits::new(Storage::get(&raw mut temp_storage).offset(num_parts as isize), num_parts);
        // Unrolled and specialized first iteration: part_len == 1, so instead of
        // Digits sub-vectors we have individual digit_t values, and the multipliers
        // are known up front.
        let max_multiplier = (*accumulator).max_multiplier;
        let last_multiplier = (*accumulator).last_multiplier;
        let mut new_parts = temp;
        let mut new_multipliers = parts;
        let mut i: u32 = 0;
        while i.wrapping_add(1) < num_parts {
            let mut p_in = WritableDigitReference::to_usize(&mut RWDigits::index(&raw mut parts, i));
            let p_in2 = WritableDigitReference::to_usize(&mut RWDigits::index(&raw mut parts, i.wrapping_add(1)));
            let mut m_in = max_multiplier;
            let m_in2: usize = if i == num_parts.wrapping_sub(2) { last_multiplier } else { max_multiplier };
            // p[j] = p[i] * m[i+1] + p[i+1]
            let mut p_high: usize = 0;
            let p_low = digit_mul(p_in, m_in2, &raw mut p_high);
            let mut carry: usize = 0;
            let a = digit_add2(p_low, p_in2, &raw mut carry);
            WritableDigitReference::assign(&mut RWDigits::index(&raw mut new_parts, i), a);
            WritableDigitReference::assign(
                &mut RWDigits::index(&raw mut new_parts, i.wrapping_add(1)),
                p_high.wrapping_add(carry),
            );
            // m[j] = m[i] * m[i+1]
            if i > 0 {
                if i > 2 && m_in2 != last_multiplier {
                    WritableDigitReference::assign_writable_digit_reference(
                        &mut RWDigits::index(&raw mut new_multipliers, i),
                        RWDigits::index(&raw mut new_multipliers, i - 2),
                    );
                    WritableDigitReference::assign_writable_digit_reference(
                        &mut RWDigits::index(&raw mut new_multipliers, i.wrapping_add(1)),
                        RWDigits::index(&raw mut new_multipliers, i - 1),
                    );
                } else {
                    let mut m_high: usize = 0;
                    let a_2 = digit_mul(m_in, m_in2, &raw mut m_high);
                    WritableDigitReference::assign(&mut RWDigits::index(&raw mut new_multipliers, i), a_2);
                    WritableDigitReference::assign(
                        &mut RWDigits::index(&raw mut new_multipliers, i.wrapping_add(1)),
                        m_high,
                    );
                }
            }
            i = i.wrapping_add(2);
        }
        // Trailing last part (if {num_parts} was odd).
        if i < num_parts {
            WritableDigitReference::assign_writable_digit_reference(
                &mut RWDigits::index(&raw mut new_parts, i),
                RWDigits::index(&raw mut parts, i),
            );
            WritableDigitReference::assign(&mut RWDigits::index(&raw mut new_multipliers, i), last_multiplier);
            i = i.wrapping_add(2);
        }
        num_parts = i >> 1;
        let new_temp = multipliers;
        parts = new_parts;
        multipliers = new_multipliers;
        temp = new_temp;
        Self::add_work_estimate(this, num_parts as usize);
        let mut part_len: u32 = 2;
        // Remaining iterations.
        while num_parts > 1 {
            // In the very last iteration, write into {Z}.
            let mut new_parts = *if num_parts == 2 { &raw mut z } else { &raw mut temp };
            let mut new_multipliers = parts;
            let new_part_len = part_len.wrapping_mul(2);
            let mut i: u32 = 0;
            while i.wrapping_add(1) < num_parts {
                let start = i.wrapping_mul(part_len);
                let mut p_in = Digits::with_src(parts.base, start, part_len);
                let p_in2 = Digits::with_src(parts.base, start.wrapping_add(part_len), part_len);
                let mut m_in = Digits::with_src(multipliers.base, start, part_len);
                let m_in2 = Digits::with_src(multipliers.base, start.wrapping_add(part_len), part_len);
                let mut p_out = RWDigits::with_src(new_parts, start, new_part_len);
                let mut m_out = RWDigits::with_src(new_multipliers, start, new_part_len);
                // p[j] = p[i] * m[i+1] + p[i+1]
                Self::multiply(this, p_out, p_in, m_in2);
                if Self::should_terminate(this) {
                    return;
                }
                add_and_return_overflow(p_out, p_in2);
                // m[j] = m[i] * m[i+1]
                if i > 0 {
                    let mut copied = false;
                    if i > 2 {
                        let prev_start = (i - 2).wrapping_mul(part_len);
                        let m_in_prev = Digits::with_src(multipliers.base, prev_start, part_len);
                        let m_in2_prev =
                            Digits::with_src(multipliers.base, prev_start.wrapping_add(part_len), part_len);
                        if compare(m_in, m_in_prev) == 0 && compare(m_in2, m_in2_prev) == 0 {
                            copied = true;
                            let mut m_out_prev = Digits::with_src(new_multipliers.base, prev_start, new_part_len);
                            for k in 0..new_part_len {
                                WritableDigitReference::assign(
                                    &mut RWDigits::index(&raw mut m_out, k),
                                    Digits::index(&raw mut m_out_prev, k),
                                );
                            }
                        }
                    }
                    if !copied {
                        Self::multiply(this, m_out, m_in, m_in2);
                        if Self::should_terminate(this) {
                            return;
                        }
                    }
                }
                i = i.wrapping_add(2);
            }
            // Trailing last part (if {num_parts} was odd).
            if i < num_parts {
                let mut p_in = Digits::with_src(parts.base, i.wrapping_mul(part_len), part_len);
                let mut m_in = Digits::with_src(multipliers.base, i.wrapping_mul(part_len), part_len);
                let mut p_out = RWDigits::with_src(new_parts, i.wrapping_mul(part_len), new_part_len);
                let mut m_out = RWDigits::with_src(new_multipliers, i.wrapping_mul(part_len), new_part_len);
                let mut k: u32 = 0;
                while k < Digits::len(&raw mut p_in) {
                    WritableDigitReference::assign(
                        &mut RWDigits::index(&raw mut p_out, k),
                        Digits::index(&raw mut p_in, k),
                    );
                    k += 1;
                }
                while k < Digits::len(&raw mut p_out.base) {
                    WritableDigitReference::assign(&mut RWDigits::index(&raw mut p_out, k), 0);
                    k += 1;
                }
                k = 0;
                while k < Digits::len(&raw mut m_in) {
                    WritableDigitReference::assign(
                        &mut RWDigits::index(&raw mut m_out, k),
                        Digits::index(&raw mut m_in, k),
                    );
                    k += 1;
                }
                while k < Digits::len(&raw mut m_out.base) {
                    WritableDigitReference::assign(&mut RWDigits::index(&raw mut m_out, k), 0);
                    k += 1;
                }
                i = i.wrapping_add(2);
            }
            num_parts = i >> 1;
            part_len = new_part_len;
            let new_temp = multipliers;
            parts = new_parts;
            multipliers = new_multipliers;
            temp = new_temp;
        }
        // Z might be bigger than we requested; be robust towards that.
        let mut i = part_len;
        while i < Digits::len(&raw mut z.base) {
            WritableDigitReference::assign(&mut RWDigits::index(&raw mut z, i), 0);
            i += 1;
        }
    }

    /// Specialized algorithms for power-of-two radixes. Designed to work with
    /// {parse_power_two}: {max_multiplier} isn't saved, but {radix} is, and
    /// {last_multiplier} has special meaning, namely the number of unpopulated bits
    /// in the last part.
    /// For these radixes, {parts} already is a list of correct bit sequences, we
    /// just have to put them together in the right way:
    /// - The parts are currently in reversed order. The highest-index parts[i]
    ///   will go into Z[0].
    /// - All parts, possibly except for the last, are maximally populated.
    /// - A maximally populated part stores a non-fractional number of characters,
    ///   i.e. the largest fitting multiple of {char_bits} of it is populated.
    /// - The populated bits in a part are at the low end.
    /// - The number of unused bits in the last part is stored in
    ///   {accumulator->last_multiplier}.
    ///
    /// Example: Given the following parts vector, where letters are used to
    /// label bits, bit order is big endian (i.e. [00000101] encodes "5"),
    /// 'x' means "unpopulated", DIGIT_BITS == 8, radix == 8, and char_bits == 3:
    ///
    ///     parts[0] -> [xxABCDEF][xxGHIJKL][xxMNOPQR][xxxxxSTU] <- parts[3]
    ///
    /// We have to assemble the following result:
    ///
    ///         Z[0] -> [NOPQRSTU][FGHIJKLM][xxxABCDE] <- Z[2]
    ///
    pub unsafe fn from_string_base_power_of_two(
        this: *mut Self,
        mut z: RWDigits,
        accumulator: *mut FromStringAccumulator,
    ) {
        let num_parts = FromStringAccumulator::result_length(accumulator);
        let parts = if GrowableDigitsVector::empty(&raw const (*accumulator).heap_parts) {
            &raw mut (*accumulator).stack_parts as *mut usize
        } else {
            GrowableDigitsVector::data(&raw mut (*accumulator).heap_parts)
        } as *const usize;
        let radix = (*accumulator).radix;
        let char_bits = bit_length(radix as i32 - 1);
        let unused_last_part_bits = (*accumulator).last_multiplier as i32;
        let unused_part_bits: i32 = rt::rem(DIGIT_BITS, char_bits);
        let max_part_bits = DIGIT_BITS.wrapping_sub(unused_part_bits);
        let mut z_index: u32 = 0;
        let mut part_index = num_parts.wrapping_sub(1) as i32;
        // If the last part is fully populated, then all parts must be, and we can
        // simply copy them (in reversed order).
        if unused_last_part_bits == 0 {
            while part_index >= 0 {
                let a = *parts.offset(part_index as isize);
                WritableDigitReference::assign(&mut RWDigits::index(&raw mut z, z_index), a);
                part_index -= 1;
                z_index = z_index.wrapping_add(1);
            }
            while z_index < Digits::len(&raw mut z.base) {
                WritableDigitReference::assign(&mut RWDigits::index(&raw mut z, z_index), 0);
                z_index += 1;
            }
            return;
        }
        // Otherwise we have to shift parts contents around as needed.
        // Holds the next Z digit that we want to store...
        let mut digit = *parts.offset(part_index as isize);
        part_index = part_index.wrapping_sub(1);
        // ...and the number of bits (at the right end) we already know.
        let mut digit_bits = DIGIT_BITS.wrapping_sub(unused_last_part_bits);
        while part_index >= 0 {
            // Holds the last part that we read from {parts}...
            let mut part: usize = 0;
            // ...and the number of bits (at the right end) that we haven't used yet.
            let mut part_bits: i32 = 0;
            while digit_bits < DIGIT_BITS {
                part = *parts.offset(part_index as isize);
                part_index = part_index.wrapping_sub(1);
                part_bits = max_part_bits;
                digit |= part.wrapping_shl(digit_bits as u32);
                let part_shift = DIGIT_BITS.wrapping_sub(digit_bits);
                if part_shift > part_bits {
                    digit_bits = digit_bits.wrapping_add(part_bits);
                    part = 0;
                    part_bits = 0;
                    if part_index < 0 {
                        break;
                    }
                } else {
                    digit_bits = DIGIT_BITS;
                    part = part.wrapping_shr(part_shift as u32);
                    part_bits = part_bits.wrapping_sub(part_shift);
                }
            }
            WritableDigitReference::assign(&mut RWDigits::index(&raw mut z, z_index), digit);
            z_index = z_index.wrapping_add(1);
            digit = part;
            digit_bits = part_bits;
        }
        if digit_bits > 0 {
            WritableDigitReference::assign(&mut RWDigits::index(&raw mut z, z_index), digit);
            z_index = z_index.wrapping_add(1);
        }
        while z_index < Digits::len(&raw mut z.base) {
            WritableDigitReference::assign(&mut RWDigits::index(&raw mut z, z_index), 0);
            z_index += 1;
        }
    }

    pub unsafe fn from_string(this: *mut Self, mut z: RWDigits, accumulator: *mut FromStringAccumulator) {
        if (*accumulator).inline_everything {
            let mut i: u32 = 0;
            while i < (*accumulator).stack_parts_used {
                WritableDigitReference::assign(
                    &mut RWDigits::index(&raw mut z, i),
                    *(&raw mut (*accumulator).stack_parts as *mut usize).offset(i as isize),
                );
                i += 1;
            }
            while i < Digits::len(&raw mut z.base) {
                WritableDigitReference::assign(&mut RWDigits::index(&raw mut z, i), 0);
                i += 1;
            }
        } else if (*accumulator).stack_parts_used == 0 {
            let mut i: u32 = 0;
            while i < Digits::len(&raw mut z.base) {
                WritableDigitReference::assign(&mut RWDigits::index(&raw mut z, i), 0);
                i += 1;
            }
        } else if is_power_of_two((*accumulator).radix as i32) {
            Self::from_string_base_power_of_two(this, z, accumulator);
        } else if FromStringAccumulator::result_length(accumulator) < FROM_STRING_LARGE_THRESHOLD {
            Self::from_string_classic(this, z, accumulator);
        } else {
            Self::from_string_large(this, z, accumulator);
        }
    }
}

impl Processor {
    /// Z := the contents of {accumulator}.
    /// Assume that this leaves {accumulator} in unusable state.
    pub unsafe fn from_string(this: *mut Self, z: RWDigits, accumulator: *mut FromStringAccumulator) -> Status {
        let impl_ = this as *mut ProcessorImpl;
        ProcessorImpl::from_string(impl_, z, accumulator);
        ProcessorImpl::get_and_clear_status(impl_)
    }
}
